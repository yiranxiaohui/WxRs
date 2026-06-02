use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use serde::{Deserialize, Serialize};

use crate::{
    entity::account,
    error::{AppError, AppResult},
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreateAccount {
    pub name: String,
    pub app_id: String,
    pub app_secret: String,
    pub token: String,
    pub encoding_aes_key: Option<String>,
}

pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateAccount>,
) -> AppResult<(StatusCode, Json<account::Model>)> {
    let now = chrono::Utc::now().naive_utc();
    let am = account::ActiveModel {
        name: Set(payload.name),
        app_id: Set(payload.app_id),
        app_secret: Set(payload.app_secret),
        token: Set(payload.token),
        encoding_aes_key: Set(payload.encoding_aes_key),
        created_at: Set(now),
        updated_at: Set(now),
        ..Default::default()
    };
    let model = am.insert(&state.db).await?;
    Ok((StatusCode::CREATED, Json(model)))
}

pub async fn list(State(state): State<AppState>) -> AppResult<Json<Vec<account::Model>>> {
    let rows = account::Entity::find().all(&state.db).await?;
    Ok(Json(rows))
}

pub async fn get_by_id(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<account::Model>> {
    let row = account::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(row))
}

#[derive(Debug, Serialize)]
pub struct AccessTokenResponse {
    pub access_token: String,
}

pub async fn access_token(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<AccessTokenResponse>> {
    let acc = account::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    let token = state.tokens.get(&acc).await?;
    Ok(Json(AccessTokenResponse { access_token: token }))
}

pub async fn access_token_refresh(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<AccessTokenResponse>> {
    let acc = account::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    let token = state.tokens.refresh(&acc).await?;
    Ok(Json(AccessTokenResponse { access_token: token }))
}
