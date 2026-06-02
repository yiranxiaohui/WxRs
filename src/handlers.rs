pub mod account;
pub mod message;
pub mod stats;
pub mod wechat_api;

use axum::Json;
use serde_json::{json, Value};

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}
