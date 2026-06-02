use std::{
    collections::HashMap,
    sync::Arc,
    time::Duration,
};

use chrono::{NaiveDateTime, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
};
use serde::Deserialize;
use tokio::sync::{Mutex, RwLock};

use crate::{
    entity::{access_token, account},
    error::{AppError, AppResult},
};

/// Refresh tokens this many seconds before WeChat's stated expiry.
const REFRESH_BUFFER_SECS: i64 = 300;

#[derive(Debug, Clone)]
struct CachedToken {
    access_token: String,
    expires_at: NaiveDateTime,
}

#[derive(Clone, Debug, Deserialize)]
pub struct WechatTokenResponse {
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub expires_in: Option<i64>,
    #[serde(default)]
    pub errcode: Option<i32>,
    #[serde(default)]
    pub errmsg: Option<String>,
}

pub struct TokenManager {
    db: DatabaseConnection,
    http: reqwest::Client,
    api_base: String,
    mem: RwLock<HashMap<i32, CachedToken>>,
    fetch_locks: Mutex<HashMap<i32, Arc<Mutex<()>>>>,
}

impl TokenManager {
    pub fn new(db: DatabaseConnection, api_base: String) -> Arc<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("reqwest client");
        Arc::new(Self {
            db,
            http,
            api_base,
            mem: RwLock::new(HashMap::new()),
            fetch_locks: Mutex::new(HashMap::new()),
        })
    }

    /// Fetch a valid access_token for the given account, using cache if possible.
    pub async fn get(&self, acc: &account::Model) -> AppResult<String> {
        if let Some(t) = self.read_cache(acc.id).await {
            return Ok(t);
        }

        let lock = self.account_lock(acc.id).await;
        let _guard = lock.lock().await;

        // re-check memory after acquiring lock
        if let Some(t) = self.read_cache(acc.id).await {
            return Ok(t);
        }

        // check DB
        if let Some(t) = self.read_db(acc.id).await? {
            return Ok(t);
        }

        // fetch fresh
        self.fetch_and_store(acc).await
    }

    /// Force refresh, bypassing both caches.
    pub async fn refresh(&self, acc: &account::Model) -> AppResult<String> {
        let lock = self.account_lock(acc.id).await;
        let _guard = lock.lock().await;
        self.fetch_and_store(acc).await
    }

    async fn read_cache(&self, account_id: i32) -> Option<String> {
        let cache = self.mem.read().await;
        cache.get(&account_id).and_then(|c| {
            if c.expires_at > Utc::now().naive_utc() {
                Some(c.access_token.clone())
            } else {
                None
            }
        })
    }

    async fn read_db(&self, account_id: i32) -> AppResult<Option<String>> {
        let row = access_token::Entity::find()
            .filter(access_token::Column::AccountId.eq(account_id))
            .one(&self.db)
            .await?;
        let Some(row) = row else { return Ok(None) };
        if row.expires_at <= Utc::now().naive_utc() {
            return Ok(None);
        }
        self.mem.write().await.insert(
            account_id,
            CachedToken {
                access_token: row.access_token.clone(),
                expires_at: row.expires_at,
            },
        );
        Ok(Some(row.access_token))
    }

    async fn account_lock(&self, account_id: i32) -> Arc<Mutex<()>> {
        let mut locks = self.fetch_locks.lock().await;
        locks
            .entry(account_id)
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone()
    }

    async fn fetch_and_store(&self, acc: &account::Model) -> AppResult<String> {
        let resp = self.fetch_from_wechat(&acc.app_id, &acc.app_secret).await?;

        let access_token_val = resp.access_token.ok_or_else(|| {
            AppError::Other(anyhow::anyhow!(
                "wechat returned no access_token: code={:?} msg={:?}",
                resp.errcode,
                resp.errmsg
            ))
        })?;
        let expires_in = resp.expires_in.unwrap_or(7200);
        let now = Utc::now().naive_utc();
        let expires_at = now
            + chrono::Duration::seconds((expires_in - REFRESH_BUFFER_SECS).max(60));

        self.upsert_db(acc.id, &access_token_val, expires_at, now)
            .await?;

        self.mem.write().await.insert(
            acc.id,
            CachedToken {
                access_token: access_token_val.clone(),
                expires_at,
            },
        );

        tracing::info!(
            account_id = acc.id,
            app_id = %acc.app_id,
            expires_at = %expires_at,
            "wechat access_token refreshed"
        );

        Ok(access_token_val)
    }

    async fn fetch_from_wechat(
        &self,
        appid: &str,
        secret: &str,
    ) -> AppResult<WechatTokenResponse> {
        let url = format!("{}/cgi-bin/token", self.api_base);
        let resp = self
            .http
            .get(&url)
            .query(&[
                ("grant_type", "client_credential"),
                ("appid", appid),
                ("secret", secret),
            ])
            .send()
            .await
            .map_err(|e| AppError::Other(anyhow::anyhow!("wechat request failed: {e}")))?;

        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| AppError::Other(anyhow::anyhow!("wechat response read failed: {e}")))?;

        if !status.is_success() {
            return Err(AppError::Other(anyhow::anyhow!(
                "wechat token endpoint returned {status}: {body}"
            )));
        }

        serde_json::from_str::<WechatTokenResponse>(&body).map_err(|e| {
            AppError::Other(anyhow::anyhow!("wechat token json parse failed: {e}; body={body}"))
        })
    }

    async fn upsert_db(
        &self,
        account_id: i32,
        token: &str,
        expires_at: NaiveDateTime,
        now: NaiveDateTime,
    ) -> AppResult<()> {
        let existing = access_token::Entity::find()
            .filter(access_token::Column::AccountId.eq(account_id))
            .one(&self.db)
            .await?;

        if let Some(row) = existing {
            let mut am: access_token::ActiveModel = row.into();
            am.access_token = Set(token.to_owned());
            am.expires_at = Set(expires_at);
            am.updated_at = Set(now);
            am.update(&self.db).await?;
        } else {
            let am = access_token::ActiveModel {
                account_id: Set(account_id),
                access_token: Set(token.to_owned()),
                expires_at: Set(expires_at),
                updated_at: Set(now),
                ..Default::default()
            };
            am.insert(&self.db).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration as ChronoDuration;

    fn fake_cache() -> CachedToken {
        CachedToken {
            access_token: "abc".into(),
            expires_at: Utc::now().naive_utc() + ChronoDuration::seconds(60),
        }
    }

    #[test]
    fn cached_token_expiry_compare() {
        let c = fake_cache();
        assert!(c.expires_at > Utc::now().naive_utc());
    }
}
