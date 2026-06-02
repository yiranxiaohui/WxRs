use axum::{
    extract::{Query, State},
    Json,
};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect};
use serde::{Deserialize, Serialize};

use crate::{
    entity::message,
    error::AppResult,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub account_id: Option<i32>,
    pub direction: Option<String>,
    pub limit: Option<u64>,
    pub offset: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct ListResponse {
    pub total: u64,
    pub items: Vec<message::Model>,
}

pub async fn list(
    State(state): State<AppState>,
    Query(q): Query<ListQuery>,
) -> AppResult<Json<ListResponse>> {
    let limit = q.limit.unwrap_or(20).min(200);
    let offset = q.offset.unwrap_or(0);

    let mut sel = message::Entity::find();
    if let Some(id) = q.account_id {
        sel = sel.filter(message::Column::AccountId.eq(id));
    }
    if let Some(dir) = q.direction.as_deref() {
        sel = sel.filter(message::Column::Direction.eq(dir));
    }

    let total = sel.clone().count(&state.db).await?;
    let items = sel
        .order_by_desc(message::Column::Id)
        .limit(limit)
        .offset(offset)
        .all(&state.db)
        .await?;

    Ok(Json(ListResponse { total, items }))
}
