use serde::{Deserialize, Serialize};
use rusqlite::Row;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Mistake {
    pub id: i64,
    pub question_id: i64,
    pub subject_id: i64,
    pub subject_name: String,
    pub content: String,
    pub option_a: String,
    pub option_b: String,
    pub option_c: String,
    pub option_d: String,
    pub correct_answer: String,
    pub wrong_answer: String,
    pub time_spent: i32,
    pub note: Option<String>,
    pub is_favorite: bool,
    pub mastery_level: i32,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NewMistake {
    pub question_id: i64,
    pub subject_id: i64,
    pub wrong_answer: String,
    pub time_spent: i32,
    pub note: Option<String>,
}
