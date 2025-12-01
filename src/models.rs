use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, sqlx::Type, Clone, Copy, PartialEq, Eq)]
#[sqlx(type_name = "TEXT")]
pub enum Status {
    Pending,
    InProgress,
    Completed,
    Failed,
    Blocked,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Mission {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub status: Status,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Plan {
    pub id: i64,
    pub mission_id: i64,
    pub status: Status,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Step {
    pub id: i64,
    pub plan_id: i64,
    pub ord: i32,
    pub prompt: String,
    pub status: Status,
    pub result: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
