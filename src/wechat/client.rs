use std::{sync::Arc, time::Duration};

use anyhow::anyhow;
use reqwest::Method;
use serde_json::Value;

use crate::{
    entity::account,
    error::{AppError, AppResult},
    wechat::token::TokenManager,
};

/// Thin wrapper around the WeChat Public Account HTTP API.
///
/// All calls fetch the account's access_token via the TokenManager (memory →
/// DB → WeChat) and automatically retry once with a force-refreshed token on
/// errcode 40001 / 42001 (invalid or expired access_token).
pub struct WechatClient {
    http: reqwest::Client,
    api_base: String,
    tokens: Arc<TokenManager>,
    account: account::Model,
}

impl WechatClient {
    pub fn new(
        tokens: Arc<TokenManager>,
        account: account::Model,
        api_base: String,
    ) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .expect("reqwest client");
        Self {
            http,
            api_base,
            tokens,
            account,
        }
    }

    pub fn account(&self) -> &account::Model {
        &self.account
    }

    async fn token(&self) -> AppResult<String> {
        self.tokens.get(&self.account).await
    }

    async fn refresh_token(&self) -> AppResult<String> {
        self.tokens.refresh(&self.account).await
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        extra_query: &[(&str, String)],
        body: Option<&Value>,
    ) -> AppResult<Value> {
        let mut attempt: u8 = 0;
        loop {
            let token = if attempt == 0 {
                self.token().await?
            } else {
                self.refresh_token().await?
            };

            let url = format!("{}{}", self.api_base, path);
            let mut q: Vec<(&str, String)> = extra_query.to_vec();
            q.push(("access_token", token));

            let mut req = self.http.request(method.clone(), &url).query(&q);
            if let Some(b) = body {
                req = req.json(b);
            }

            let resp = req
                .send()
                .await
                .map_err(|e| AppError::Other(anyhow!("wechat request: {e}")))?;
            let status = resp.status();
            let text = resp
                .text()
                .await
                .map_err(|e| AppError::Other(anyhow!("wechat response read: {e}")))?;

            if !status.is_success() {
                return Err(AppError::Other(anyhow!(
                    "wechat HTTP {status}: {text}"
                )));
            }

            // Some endpoints return XML on errors at the gateway level; if
            // parsing fails treat as opaque error.
            let value: Value = serde_json::from_str(&text).map_err(|e| {
                AppError::Other(anyhow!("wechat response not JSON: {e}; body={text}"))
            })?;

            if let Some(code) = value.get("errcode").and_then(|v| v.as_i64()) {
                if code != 0 {
                    let msg = value
                        .get("errmsg")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if (code == 40001 || code == 42001) && attempt == 0 {
                        tracing::warn!(
                            account_id = self.account.id,
                            code,
                            msg,
                            "wechat token error, refreshing and retrying once"
                        );
                        attempt += 1;
                        continue;
                    }
                    return Err(AppError::Other(anyhow!(
                        "wechat errcode {code}: {msg}"
                    )));
                }
            }

            return Ok(value);
        }
    }

    // --- menu ---------------------------------------------------------------

    pub async fn menu_get(&self) -> AppResult<Value> {
        self.call(Method::GET, "/cgi-bin/menu/get", &[], None).await
    }

    pub async fn menu_create(&self, menu: &Value) -> AppResult<Value> {
        self.call(Method::POST, "/cgi-bin/menu/create", &[], Some(menu))
            .await
    }

    pub async fn menu_delete(&self) -> AppResult<Value> {
        self.call(Method::GET, "/cgi-bin/menu/delete", &[], None)
            .await
    }

    // --- material -----------------------------------------------------------

    pub async fn material_count(&self) -> AppResult<Value> {
        self.call(
            Method::GET,
            "/cgi-bin/material/get_materialcount",
            &[],
            None,
        )
        .await
    }

    /// type: image | video | voice | news; offset starts at 0; count ≤ 20.
    pub async fn material_batchget(
        &self,
        kind: &str,
        offset: u32,
        count: u32,
    ) -> AppResult<Value> {
        let body = serde_json::json!({
            "type": kind,
            "offset": offset,
            "count": count.min(20),
        });
        self.call(
            Method::POST,
            "/cgi-bin/material/batchget_material",
            &[],
            Some(&body),
        )
        .await
    }

    // --- customer service (kefu) -------------------------------------------

    /// Send a custom message. Caller provides the full payload, e.g.
    /// `{"touser": "OPENID", "msgtype": "text", "text": {"content": "hi"}}`.
    pub async fn kf_send(&self, payload: &Value) -> AppResult<Value> {
        self.call(
            Method::POST,
            "/cgi-bin/message/custom/send",
            &[],
            Some(payload),
        )
        .await
    }
}
