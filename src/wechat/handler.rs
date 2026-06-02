use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::Deserialize;

use crate::{
    entity::{account, message},
    error::{AppError, AppResult},
    wechat::{crypto, message as wxmsg},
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
}

pub async fn receive(
    State(state): State<AppState>,
    Path(appid): Path<String>,
    Query(q): Query<ReceiveQuery>,
    body: String,
) -> AppResult<Response> {
    let acc = lookup_account(&state, &appid).await?;

    if !crypto::check_signature(&acc.token, &q.timestamp, &q.nonce, &q.signature) {
        tracing::warn!(appid = %appid, "wechat signature mismatch (receive)");
        return Err(AppError::BadRequest("signature mismatch".into()));
    }

    let incoming = wxmsg::parse(&body)
        .map_err(|e| AppError::BadRequest(format!("xml parse error: {e}")))?;

    tracing::debug!(
        appid = %appid,
        msg_type = %incoming.msg_type,
        from = %incoming.from_user_name,
        "wechat message received"
    );

    store_message(&state, acc.id, "in", &incoming, &body).await?;

    let reply_text = default_reply_text(&incoming);
    let reply_xml = wxmsg::build_text_reply(
        &incoming.from_user_name,
        &incoming.to_user_name,
        &reply_text,
    );

    store_reply(&state, acc.id, &incoming, &reply_text, &reply_xml).await?;

    let mut resp = (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        reply_xml,
    )
        .into_response();

    if matches!(incoming.event.as_deref(), Some("unsubscribe")) {
        resp = (StatusCode::OK, "").into_response();
    }

    Ok(resp)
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
