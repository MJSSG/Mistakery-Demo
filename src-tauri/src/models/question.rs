use serde::{Deserialize, Serialize};
use rusqlite::Row;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Question {
    pub id: i64,
    pub content_hash: String,
    pub content: String,
    pub option_a: String,
    pub option_b: String,
    pub option_c: String,
    pub option_d: String,
    pub answer: String,
    pub analysis: Option<String>,
    pub knowledge_point: String,
    pub difficulty: i32,
    pub correct_rate: Option<f64>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewQuestion {
    pub content_hash: String,
    pub content: String,
    pub option_a: String,
    pub option_b: String,
    pub option_c: String,
    pub option_d: String,
    pub answer: String,
    pub analysis: Option<String>,
    pub knowledge_point: String,
    pub difficulty: i32,
    pub correct_rate: Option<f64>,
}
