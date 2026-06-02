use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use rand::Rng;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::Deserialize;

use crate::{
    entity::{account, message},
    error::{AppError, AppResult},
    wechat::{aes as wxaes, crypto, message as wxmsg},
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct VerifyQuery {
    pub signature: String,
    pub timestamp: String,
    pub nonce: String,
    pub echostr: String,
}

pub async fn verify(
    State(state): State<AppState>,
    Path(appid): Path<String>,
    Query(q): Query<VerifyQuery>,
) -> AppResult<String> {
    let acc = lookup_account(&state, &appid).await?;
    if crypto::check_signature(&acc.token, &q.timestamp, &q.nonce, &q.signature) {
        tracing::info!(appid = %appid, "wechat server verified");
        Ok(q.echostr)
    } else {
        tracing::warn!(appid = %appid, "wechat signature mismatch (verify)");
        Err(AppError::BadRequest("signature mismatch".into()))
    }
}

#[derive(Debug, Deserialize)]
pub struct ReceiveQuery {
    pub signature: String,
    pub timestamp: String,
    pub nonce: String,
    #[serde(default)]
    pub encrypt_type: Option<String>,
    #[serde(default)]
    pub msg_signature: Option<String>,
}

impl ReceiveQuery {
    fn is_encrypted(&self) -> bool {
        matches!(self.encrypt_type.as_deref(), Some("aes"))
    }
}

pub async fn receive(
    State(state): State<AppState>,
    Path(appid): Path<String>,
    Query(q): Query<ReceiveQuery>,
    body: String,
) -> AppResult<Response> {
    let acc = lookup_account(&state, &appid).await?;

    // Always verify the basic signature (works in both modes).
    if !crypto::check_signature(&acc.token, &q.timestamp, &q.nonce, &q.signature) {
        tracing::warn!(appid = %appid, "wechat signature mismatch (receive)");
        return Err(AppError::BadRequest("signature mismatch".into()));
    }

    let (incoming, plaintext_raw, aes_ctx) = if q.is_encrypted() {
        let aes_ctx = build_aes_context(&acc)?;
        let envelope = wxmsg::parse_encrypted(&body)
            .map_err(|e| AppError::BadRequest(format!("xml envelope parse error: {e}")))?;
        let msg_sig = q.msg_signature.as_deref().ok_or_else(|| {
            AppError::BadRequest("missing msg_signature for encrypt_type=aes".into())
        })?;
        if !wxaes::check_msg_signature(
            &acc.token,
            &q.timestamp,
            &q.nonce,
            &envelope.encrypt,
            msg_sig,
        ) {
            return Err(AppError::BadRequest("msg_signature mismatch".into()));
        }
        let plain = wxaes::decrypt(&envelope.encrypt, &aes_ctx.key, &acc.app_id)
            .map_err(|e| AppError::BadRequest(format!("decrypt failed: {e}")))?;
        let msg = wxmsg::parse(&plain)
            .map_err(|e| AppError::BadRequest(format!("plaintext xml parse error: {e}")))?;
        (msg, plain, Some(aes_ctx))
    } else {
        let msg = wxmsg::parse(&body)
            .map_err(|e| AppError::BadRequest(format!("xml parse error: {e}")))?;
        (msg, body.clone(), None)
    };

    tracing::debug!(
        appid = %appid,
        msg_type = %incoming.msg_type,
        from = %incoming.from_user_name,
        encrypted = aes_ctx.is_some(),
        "wechat message received"
    );

    store_message(&state, acc.id, "in", &incoming, &plaintext_raw).await?;

    let reply_text = default_reply_text(&incoming);
    let reply_xml = wxmsg::build_text_reply(
        &incoming.from_user_name,
        &incoming.to_user_name,
        &reply_text,
    );

    let body_to_send = match &aes_ctx {
        Some(ctx) => {
            let cipher = wxaes::encrypt(&reply_xml, &ctx.key, &acc.app_id)
                .map_err(|e| AppError::Other(anyhow::anyhow!("encrypt reply failed: {e}")))?;
            let ts = chrono::Utc::now().timestamp().to_string();
            let nonce = random_nonce(16);
            let sig = wxaes::msg_signature(&acc.token, &ts, &nonce, &cipher);
            wxmsg::build_encrypted_envelope(&cipher, &sig, &ts, &nonce)
        }
        None => reply_xml.clone(),
    };

    store_reply(&state, acc.id, &incoming, &reply_text, &body_to_send).await?;

    let mut resp = (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        body_to_send,
    )
        .into_response();

    if matches!(incoming.event.as_deref(), Some("unsubscribe")) {
        resp = (StatusCode::OK, "").into_response();
    }

    Ok(resp)
}

struct AesContext {
    key: wxaes::AesKey,
}

fn build_aes_context(acc: &account::Model) -> AppResult<AesContext> {
    let key_str = acc.encoding_aes_key.as_deref().ok_or_else(|| {
        AppError::BadRequest(
            "account has no EncodingAESKey but request used encrypt_type=aes".into(),
        )
    })?;
    let key = wxaes::decode_aes_key(key_str)
        .map_err(|e| AppError::Other(anyhow::anyhow!("bad EncodingAESKey: {e}")))?;
    Ok(AesContext { key })
}

fn random_nonce(len: usize) -> String {
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::thread_rng();
    (0..len)
        .map(|_| CHARSET[rng.gen_range(0..CHARSET.len())] as char)
        .collect()
}

async fn lookup_account(state: &AppState, appid: &str) -> AppResult<account::Model> {
    account::Entity::find()
        .filter(account::Column::AppId.eq(appid))
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)
}

async fn store_message(
    state: &AppState,
    account_id: i32,
    direction: &str,
    m: &wxmsg::IncomingMessage,
    raw: &str,
) -> AppResult<()> {
    let am = message::ActiveModel {
        account_id: Set(account_id),
        direction: Set(direction.to_owned()),
        msg_type: Set(m.msg_type.clone()),
        from_user: Set(m.from_user_name.clone()),
        to_user: Set(m.to_user_name.clone()),
        msg_id: Set(m.msg_id),
        content: Set(m.content.clone()),
        event: Set(m.event.clone()),
        event_key: Set(m.event_key.clone()),
        media_id: Set(m.media_id.clone()),
        raw: Set(raw.to_owned()),
        ..Default::default()
    };
    am.insert(&state.db).await?;
    Ok(())
}

async fn store_reply(
    state: &AppState,
    account_id: i32,
    incoming: &wxmsg::IncomingMessage,
    content: &str,
    raw: &str,
) -> AppResult<()> {
    let am = message::ActiveModel {
        account_id: Set(account_id),
        direction: Set("out".to_owned()),
        msg_type: Set("text".to_owned()),
        from_user: Set(incoming.to_user_name.clone()),
        to_user: Set(incoming.from_user_name.clone()),
        msg_id: Set(None),
        content: Set(Some(content.to_owned())),
        event: Set(None),
        event_key: Set(None),
        media_id: Set(None),
        raw: Set(raw.to_owned()),
        ..Default::default()
    };
    am.insert(&state.db).await?;
    Ok(())
}

fn default_reply_text(m: &wxmsg::IncomingMessage) -> String {
    match m.msg_type.as_str() {
        "event" => match m.event.as_deref() {
            Some("subscribe") => "欢迎关注 ✓".to_string(),
            Some("unsubscribe") => String::new(),
            _ => "收到 ✓".to_string(),
        },
        _ => "收到 ✓".to_string(),
    }
}
