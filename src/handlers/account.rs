use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, ModelTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};

use crate::{
    entity::{access_token, account},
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

#[derive(Debug, Deserialize)]
pub struct UpdateAccount {
    pub name: Option<String>,
    pub app_secret: Option<String>,
    pub token: Option<String>,
    pub encoding_aes_key: Option<Option<String>>,
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateAccount>,
) -> AppResult<Json<account::Model>> {
    let row = account::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    let mut am: account::ActiveModel = row.into();
    if let Some(v) = payload.name {
        am.name = Set(v);
    }
    if let Some(v) = payload.app_secret {
        am.app_secret = Set(v);
    }
    if let Some(v) = payload.token {
        am.token = Set(v);
    }
    if let Some(v) = payload.encoding_aes_key {
        am.encoding_aes_key = Set(v);
    }
    am.updated_at = Set(chrono::Utc::now().naive_utc());
    let model = am.update(&state.db).await?;
    Ok(Json(model))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<StatusCode> {
    let row = account::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    row.delete(&state.db).await?;
    Ok(StatusCode::NO_CONTENT)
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

#[derive(Debug, Serialize)]
pub struct AccessTokenStatus {
    pub cached: bool,
    pub access_token: Option<String>,
    pub expires_at: Option<chrono::NaiveDateTime>,
    pub updated_at: Option<chrono::NaiveDateTime>,
    pub seconds_remaining: Option<i64>,
    pub valid: bool,
}

pub async fn access_token_status(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> AppResult<Json<AccessTokenStatus>> {
    account::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;

    let row = access_token::Entity::find()
        .filter(access_token::Column::AccountId.eq(id))
        .one(&state.db)
        .await?;

    let status = match row {
        None => AccessTokenStatus {
            cached: false,
            access_token: None,
            expires_at: None,
            updated_at: None,
            seconds_remaining: None,
            valid: false,
        },
        Some(r) => {
            let now = chrono::Utc::now().naive_utc();
            let remaining = (r.expires_at - now).num_seconds();
            AccessTokenStatus {
                cached: true,
                access_token: Some(r.access_token),
                expires_at: Some(r.expires_at),
                updated_at: Some(r.updated_at),
                seconds_remaining: Some(remaining),
                valid: remaining > 0,
            }
        }
    };

    Ok(Json(status))
}
