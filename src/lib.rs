use std::sync::Arc;

use sea_orm::DatabaseConnection;

pub mod config;
pub mod db;
pub mod entity;
pub mod error;
pub mod handlers;
pub mod routes;
pub mod wechat;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub tokens: Arc<wechat::token::TokenManager>,
    pub wechat_api_base: String,
}
