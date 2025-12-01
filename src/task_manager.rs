use sqlx::{Pool, Sqlite};
use std::time::Duration;
use tokio::time::sleep;

pub fn spawn(pool: Pool<Sqlite>) {
    tokio::spawn(async move {
        loop {
            if let Err(err) = tick(&pool).await {
                tracing::error!(?err, "task manager tick failed");
            }
            sleep(Duration::from_secs(30)).await;
        }
    });
}

async fn tick(_pool: &Pool<Sqlite>) -> anyhow::Result<()> {
    // TODO: fetch next pending step, mark in_progress, call OpenAI, update status, send notifier if needed.
    Ok(())
}
