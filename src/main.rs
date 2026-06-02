use std::net::SocketAddr;

use anyhow::Context;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use wxrs::{config::Config, db, routes, wechat::token::TokenManager, AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "wxrs=debug,tower_http=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env().context("failed to load config")?;
    let db = db::connect(&config.database_url).await?;
    db::run_migrations(&db).await?;

    let tokens = TokenManager::new(db.clone(), config.wechat_api_base.clone());
    let state = AppState {
        db,
        tokens,
        wechat_api_base: config.wechat_api_base.clone(),
    };
    let app = routes::router(state);

    let addr: SocketAddr = config.bind_addr.parse().context("invalid BIND_ADDR")?;
    tracing::info!("listening on {addr}");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
