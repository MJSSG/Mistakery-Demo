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

#[derive(Serialize)]
pub struct PracticeResult {
    pub total_count: i32,
    pub correct_count: i32,
    pub wrong_count: i32,
    pub correct_rate: f32,
    pub time_spent: i32,
    pub questions: Vec<QuestionResult>,
}

#[derive(Serialize)]
pub struct QuestionResult {
    pub mistake_id: i64,
    pub content: String,
    pub option_a: String,
    pub option_b: String,
    pub option_c: String,
    pub option_d: String,
    pub correct_answer: String,
    pub user_answer: Option<String>,
    pub is_wrong: bool,
    pub analysis: String,
}

pub fn get_practice_result(db: &Database, record_id: i64) -> Result<PracticeResult, String> {
    let conn = db.conn().lock().unwrap();

    // 获取练习记录
    let (time_spent, session_id): (i32, i64) = conn.query_row(
        "SELECT time_spent, session_id FROM practice_records WHERE id = ?",
        params![record_id],
        |row| {
            let ts: i32 = row.get(0)?;
            let sid: i64 = row.get(1)?;
            Ok((ts, sid))
        },
    ).map_err(|e| e.to_string())?;

    // 获取该会话的所有题目
    let mut query = String::from(
        "SELECT
            m.id as mistake_id,
            q.content,
            q.option_a, q.option_b, q.option_c, q.option_d,
            q.answer as correct_answer,
            pr.user_answer,
            pr.is_correct as is_correct,
            q.analysis
        FROM practice_records pr
        JOIN mistakes m ON pr.mistake_id = m.id
        JOIN questions q ON m.question_id = q.id
        WHERE pr.session_id = ?
        ORDER BY pr.id"
    );
    let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
    let mut rows = stmt.query(params![session_id]).map_err(|e| e.to_string())?;

    let mut questions = Vec::new();
    let mut correct_count = 0;

    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let is_correct: i32 = row.get(7).map_err(|e| e.to_string())?;
        if is_correct == 1 {
            correct_count += 1;
        }

        questions.push(QuestionResult {
            mistake_id: row.get(0).map_err(|e| e.to_string())?,
            content: row.get(1).map_err(|e| e.to_string())?,
            option_a: row.get(2).map_err(|e| e.to_string())?,
            option_b: row.get(3).map_err(|e| e.to_string())?,
            option_c: row.get(4).map_err(|e| e.to_string())?,
            option_d: row.get(5).map_err(|e| e.to_string())?,
            correct_answer: row.get(6).map_err(|e| e.to_string())?,
            user_answer: row.get(8).map_err(|e| e.to_string())?,
            is_wrong: is_correct == 0,
            analysis: row.get(9).map_err(|e| e.to_string())?,
        });
    }

    let total_count = questions.len() as i32;
    let wrong_count = total_count - correct_count;
    let correct_rate = if total_count > 0 {
        (correct_count as f32 / total_count as f32) * 100.0
    } else {
        0.0
    };

    Ok(PracticeResult {
        total_count,
        correct_count,
        wrong_count,
        correct_rate,
        time_spent,
        questions,
    })
}

pub fn submit_practice(db: &Database, data: serde_json::Value) -> Result<i64, String> {
    let conn = db.conn().lock().unwrap();

    let exam_id = data.get("exam_id").and_then(|v| v.as_i64()).unwrap_or(0);
    let time_spent = data.get("time_spent").and_then(|v| v.as_i64()).unwrap_or(0);
    let empty_answers = serde_json::Map::new();
    let answers = data.get("answers").and_then(|v| v.as_object()).unwrap_or(&empty_answers);

    // 创建练习记录
    let record_id = conn.execute(
        "INSERT INTO practice_records (session_id, time_spent, created_at) VALUES (?1, ?2, datetime('now'))",
        params![exam_id, time_spent],
    ).map_err(|e| e.to_string())?;

    // 保存答题记录并更新掌握程度
    for (mistake_id_str, user_answer_value) in answers.iter() {
        let mistake_id = match mistake_id_str.parse::<i64>() {
            Ok(id) => id,
            Err(_) => continue,
        };
        let user_answer = match user_answer_value.as_str() {
            Some(ans) => ans,
            None => continue,
        };

        // 获取正确答案
        let correct_answer: String = conn.query_row(
            "SELECT q.answer FROM mistakes m JOIN questions q ON m.question_id = q.id WHERE m.id = ?",
            params![mistake_id],
            |row| row.get(0),
        ).unwrap_or_default();

        let is_correct = if user_answer == correct_answer { 1 } else { 0 };

        // 保存答题记录
        conn.execute(
            "INSERT INTO practice_records (session_id, mistake_id, user_answer, is_correct, created_at) VALUES (?1, ?2, ?3, ?4, datetime('now'))",
            params![exam_id, mistake_id, user_answer, is_correct],
        ).map_err(|e| e.to_string())?;

        // 更新掌握程度
        let new_level = if is_correct == 1 { 2 } else { 0 };
        conn.execute(
            "UPDATE mistakes SET mastery_level = ?1, review_count = review_count + 1 WHERE id = ?2",
            params![new_level, mistake_id],
        ).map_err(|e| e.to_string())?;
    }

    Ok(record_id as i64)
}
