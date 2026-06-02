use std::path::PathBuf;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{handlers, wechat, AppState};

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route(
            "/accounts",
            post(handlers::account::create).get(handlers::account::list),
        )
        .route(
            "/accounts/:id",
            get(handlers::account::get_by_id)
                .put(handlers::account::update)
                .delete(handlers::account::delete),
        )
        .route(
            "/accounts/:id/access_token",
            get(handlers::account::access_token),
        )
        .route(
            "/accounts/:id/access_token/status",
            get(handlers::account::access_token_status),
        )
        .route(
            "/accounts/:id/access_token/refresh",
            post(handlers::account::access_token_refresh),
        )
        .route("/messages", get(handlers::message::list))
        .route("/stats", get(handlers::stats::overview))
        // WeChat API proxies (per-account)
        .route(
            "/accounts/:id/menu",
            get(handlers::wechat_api::menu_get)
                .put(handlers::wechat_api::menu_create)
                .delete(handlers::wechat_api::menu_delete),
        )
        .route(
            "/accounts/:id/material/count",
            get(handlers::wechat_api::material_count),
        )
        .route(
            "/accounts/:id/material",
            get(handlers::wechat_api::material_list),
        )
        .route(
            "/accounts/:id/kf/send",
            post(handlers::wechat_api::kf_send),
        );

    let wechat_routes = Router::new().route(
        "/:appid",
        get(wechat::handler::verify).post(wechat::handler::receive),
    );

    let mut router = Router::new()
        .route("/health", get(handlers::health))
        .nest("/api", api)
        .nest("/wechat", wechat_routes);

    let dist = PathBuf::from("web/dist");
    if dist.is_dir() {
        let serve =
            ServeDir::new(&dist).fallback(ServeFile::new(dist.join("index.html")));
        router = router.fallback_service(serve);
    }

    router
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
}
