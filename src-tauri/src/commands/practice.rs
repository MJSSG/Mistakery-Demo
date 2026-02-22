use crate::database::Database;
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct ExamConfig {
    pub subject_ids: Vec<i64>,
    pub mastery_levels: Vec<i32>,
    pub count: i32,
}

#[derive(Serialize)]
pub struct PracticeQuestions {
    pub questions: Vec<QuestionInExam>,
}

#[derive(Serialize)]
pub struct QuestionInExam {
    pub mistake_id: i64,
    pub content: String,
    pub option_a: String,
    pub option_b: String,
    pub option_c: String,
    pub option_d: String,
    pub correct_answer: String,
    pub analysis: String,
}

pub fn get_available_count(db: &Database, config: ExamConfig) -> Result<i64, String> {
    let conn = db.conn().lock().unwrap();

    let mut query = String::from("SELECT COUNT(DISTINCT m.question_id) FROM mistakes m");
    let mut conditions = vec![];
    let mut params: Vec<i64> = vec![];

    if !config.subject_ids.is_empty() {
        let placeholders: String = config.subject_ids.iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");
        conditions.push(format!("m.subject_id IN ({})", placeholders));
        for &id in &config.subject_ids {
            params.push(id);
        }
    }

    if !config.mastery_levels.is_empty() {
        let placeholders: String = config.mastery_levels.iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");
        conditions.push(format!("m.mastery_level IN ({})", placeholders));
        for &level in &config.mastery_levels {
            params.push(level as i64);
        }
    }

    if !conditions.is_empty() {
        query.push_str(" WHERE ");
        query.push_str(&conditions.join(" AND "));
    }

    let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;

    let count: i64 = if params.is_empty() {
        stmt.query_row([], |row| row.get(0)).map_err(|e| e.to_string())?
    } else {
        stmt.query_row(rusqlite::params_from_iter(params), |row| row.get(0))
            .map_err(|e| e.to_string())?
    };

    Ok(count)
}

pub fn create_exam(db: &Database, config: ExamConfig) -> Result<i64, String> {
    let conn = db.conn().lock().unwrap();

    // 创建练习记录
    let exam_id = conn.execute(
        "INSERT INTO practice_sessions (created_at) VALUES (datetime('now'))",
        [],
    ).map_err(|e| e.to_string())?;

    Ok(exam_id as i64)
}

pub fn get_practice_questions(db: &Database, exam_id: i64) -> Result<PracticeQuestions, String> {
    let conn = db.conn().lock().unwrap();

    // 简化实现：返回所有错题
    let mut query = String::from(
        "SELECT m.id as mistake_id, q.content, q.option_a, q.option_b, q.option_c, q.option_d, q.answer as correct_answer, q.analysis
         FROM mistakes m
         JOIN questions q ON m.question_id = q.id
         ORDER BY RANDOM()
         LIMIT 10"
    );

    let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;

    let mut questions = Vec::new();
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        questions.push(QuestionInExam {
            mistake_id: row.get(0).map_err(|e| e.to_string())?,
            content: row.get(1).map_err(|e| e.to_string())?,
            option_a: row.get(2).map_err(|e| e.to_string())?,
            option_b: row.get(3).map_err(|e| e.to_string())?,
            option_c: row.get(4).map_err(|e| e.to_string())?,
            option_d: row.get(5).map_err(|e| e.to_string())?,
            correct_answer: row.get(6).map_err(|e| e.to_string())?,
            analysis: row.get(7).map_err(|e| e.to_string())?,
        });
    }

    Ok(PracticeQuestions { questions })
}

pub fn submit_practice(db: &Database, data: serde_json::Value) -> Result<i64, String> {
    let conn = db.conn().lock().unwrap();

    // 创建练习记录
    let record_id = conn.execute(
        "INSERT INTO practice_records (session_id, time_spent, created_at) VALUES (?1, ?2, datetime('now'))",
        params![data.get("exam_id").and_then(|v| v.as_i64()).unwrap_or(0),
               data.get("time_spent").and_then(|v| v.as_i64()).unwrap_or(0)],
    ).map_err(|e| e.to_string())?;

    // 更新掌握程度（简化实现）
    if let Some(answers) = data.get("answers").and_then(|v| v.as_object()) {
        for (mistake_id_str, user_answer) in answers {
            if let (Ok(mistake_id), Some(user_answer)) = (
                mistake_id_str.parse::<i64>(),
                user_answer.as_str()
            ) {
                // 获取正确答案
                let correct_answer: String = conn.query_row(
                    "SELECT q.answer FROM mistakes m JOIN questions q ON m.question_id = q.id WHERE m.id = ?",
                    params![mistake_id],
                    |row| row.get(0),
                ).unwrap_or_default();

                // 更新掌握程度
                let new_level = if user_answer == correct_answer { 2 } else { 0 };
                conn.execute(
                    "UPDATE mistakes SET mastery_level = ?1, review_count = review_count + 1 WHERE id = ?2",
                    params![new_level, mistake_id],
                ).map_err(|e| e.to_string())?;
            }
        }
    }

    Ok(record_id as i64)
}
