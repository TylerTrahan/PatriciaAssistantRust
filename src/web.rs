use std::sync::Arc;

use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use sqlx::{Pool, Sqlite};

use crate::notifier::Notifier;

#[derive(Clone)]
pub struct AppState {
    pub pool: Pool<Sqlite>,
    pub notifier: Option<Arc<Notifier>>,
    pub email_to: Option<String>,
}

impl AppState {
    pub fn new(pool: Pool<Sqlite>, notifier: Option<Arc<Notifier>>, email_to: Option<String>) -> Self {
        Self { pool, notifier, email_to }
    }
}

#[derive(Deserialize)]
struct RunStepPayload {
    step_id: i64,
}

pub fn routes(state: AppState) -> Router {
    Router::new()
        .route("/missions", get(list_missions))
        .route("/steps/run", post(run_step))
        .route("/debug/send-mms", post(debug_send_mms))
        .with_state(Arc::new(state))
}

async fn list_missions() -> Json<&'static str> {
    // TODO: query missions with plans/steps.
    Json("[]")
}

async fn run_step(Json(_payload): Json<RunStepPayload>) -> Json<&'static str> {
    // TODO: enqueue step or run immediately.
    Json("{\"status\":\"queued\"}")
}

async fn debug_send_mms(State(state): State<Arc<AppState>>) -> Json<&'static str> {
    match (&state.notifier, &state.email_to) {
        (Some(notifier), Some(to)) => {
            let subject = "PatriciaAssistantRust test";
            let body = "This is a test message from /debug/send-mms.";
            if let Err(err) = notifier.send_mms(to, subject, body).await {
                tracing::error!(?err, "failed to send test mms");
                return Json("{\"status\":\"error\",\"message\":\"send failed\"}");
            }
            Json("{\"status\":\"ok\"}")
        }
        _ => Json("{\"status\":\"error\",\"message\":\"notifier not configured\"}"),
    }
}
