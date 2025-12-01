mod db;
mod models;
mod notifier;
mod openai_client;
mod task_manager;
mod web;

use axum::{routing::get, Router};
use sqlx::sqlite::SqlitePoolOptions;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    dotenvy::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://data.db".into());
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;

    db::run_migrations(&pool).await?;

    let notifier = build_notifier();
    let email_to = std::env::var("EMAIL_TO").ok();

    let state = web::AppState::new(pool.clone(), notifier, email_to);
    let app = Router::new()
        .merge(web::routes(state.clone()))
        .route("/health", get(|| async { "ok" }));

    task_manager::spawn(pool.clone());

    let addr: SocketAddr = "0.0.0.0:3000".parse().unwrap();
    tracing::info!("listening on {}", addr);
    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;
    Ok(())
}

fn build_notifier() -> Option<Arc<notifier::Notifier>> {
    let from = std::env::var("GMAIL_ADDRESS").ok()?;
    let app_password = std::env::var("GMAIL_APP_PASSWORD").ok()?;
    match notifier::Notifier::new(&from, &app_password) {
        Ok(n) => Some(Arc::new(n)),
        Err(err) => {
            tracing::warn!(?err, "failed to build notifier; MMS endpoint will be disabled");
            None
        }
    }
}
