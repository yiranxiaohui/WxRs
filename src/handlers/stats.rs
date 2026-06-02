use axum::{extract::State, Json};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};
use serde::Serialize;

use crate::{
    entity::{account, message},
    error::AppResult,
    AppState,
};

#[derive(Debug, Serialize)]
pub struct Stats {
    pub accounts: u64,
    pub messages_total: u64,
    pub messages_in: u64,
    pub messages_out: u64,
}

pub async fn overview(State(state): State<AppState>) -> AppResult<Json<Stats>> {
    let accounts = account::Entity::find().count(&state.db).await?;
    let messages_total = message::Entity::find().count(&state.db).await?;
    let messages_in = message::Entity::find()
        .filter(message::Column::Direction.eq("in"))
        .count(&state.db)
        .await?;
    let messages_out = message::Entity::find()
        .filter(message::Column::Direction.eq("out"))
        .count(&state.db)
        .await?;
    Ok(Json(Stats {
        accounts,
        messages_total,
        messages_in,
        messages_out,
    }))
}
