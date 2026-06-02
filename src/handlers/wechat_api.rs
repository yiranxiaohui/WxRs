use axum::{
    extract::{Path, Query, State},
    Json,
};
use sea_orm::EntityTrait;
use serde::Deserialize;
use serde_json::Value;

use crate::{
    entity::account,
    error::{AppError, AppResult},
    wechat::client::WechatClient,
    AppState,
};

async fn client_for(state: &AppState, id: i32) -> AppResult<WechatClient> {
    let acc = account::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(WechatClient::new(
        state.tokens.clone(),
        acc,
        state.wechat_api_base.clone(),
    ))
}

// ----------------------- menu ---------------------------------------------

pub async fn menu_get(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<Value>> {
    let client = client_for(&state, id).await?;
    Ok(Json(client.menu_get().await?))
}

pub async fn menu_create(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(menu): Json<Value>,
) -> AppResult<Json<Value>> {
    let client = client_for(&state, id).await?;
    Ok(Json(client.menu_create(&menu).await?))
}

pub async fn menu_delete(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<Value>> {
    let client = client_for(&state, id).await?;
    Ok(Json(client.menu_delete().await?))
}

// ----------------------- material -----------------------------------------

pub async fn material_count(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<Value>> {
    let client = client_for(&state, id).await?;
    Ok(Json(client.material_count().await?))
}

#[derive(Debug, Deserialize)]
pub struct MaterialListQuery {
    #[serde(default = "default_type")]
    pub r#type: String,
    #[serde(default)]
    pub offset: u32,
    #[serde(default = "default_count")]
    pub count: u32,
}

fn default_type() -> String {
    "image".into()
}

fn default_count() -> u32 {
    20
}

pub async fn material_list(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Query(q): Query<MaterialListQuery>,
) -> AppResult<Json<Value>> {
    let client = client_for(&state, id).await?;
    Ok(Json(
        client
            .material_batchget(&q.r#type, q.offset, q.count)
            .await?,
    ))
}

// ----------------------- customer service (kefu) --------------------------

pub async fn kf_send(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<Value>,
) -> AppResult<Json<Value>> {
    let client = client_for(&state, id).await?;
    Ok(Json(client.kf_send(&payload).await?))
}
