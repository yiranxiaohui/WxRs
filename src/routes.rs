use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{handlers, wechat, AppState};

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/accounts", post(handlers::account::create).get(handlers::account::list))
        .route("/accounts/:id", get(handlers::account::get_by_id))
        .route("/accounts/:id/access_token", get(handlers::account::access_token))
        .route(
            "/accounts/:id/access_token/refresh",
            post(handlers::account::access_token_refresh),
        );

    let wechat_routes = Router::new().route(
        "/:appid",
        get(wechat::handler::verify).post(wechat::handler::receive),
    );

    Router::new()
        .route("/health", get(handlers::health))
        .nest("/api", api)
        .nest("/wechat", wechat_routes)
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}
