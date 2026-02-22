use crate::database::Database;
use crate::utils;
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SaveMistakeData {
    pub question: QuestionData,
    pub subject_id: i64,
    pub wrong_answer: String,
    pub time_spent: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct QuestionData {
    pub content: String,
    pub options: [String; 4],
    pub correct_answer: String,
    pub analysis: String,
    pub knowledge_point: String,
    pub correct_rate: Option<f32>,
}

pub fn save_mistake(db: &Database, data: SaveMistakeData) -> Result<i64, String> {
    let conn = db.conn().lock().unwrap();

    // 计算内容哈希
    let content_hash = utils::calculate_content_hash(&data.question.content, &data.question.options);

    // 检查题目是否已存在
    let question_id: Option<i64> = conn
        .query_row(
            "SELECT id FROM questions WHERE content_hash = ?",
            params![content_hash],
            |row| row.get(0),
        )
        .ok();

    let question_id = match question_id {
        Some(id) => id,
        None => {
            // 插入新题目
            conn.execute(
                "INSERT INTO questions (content_hash, content, option_a, option_b, option_c, option_d, answer, analysis, knowledge_point, correct_rate)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    content_hash,
                    data.question.content,
                    data.question.options[0],
                    data.question.options[1],
                    data.question.options[2],
                    data.question.options[3],
                    data.question.correct_answer,
                    data.question.analysis,
                    data.question.knowledge_point,
                    data.question.correct_rate,
                ],
            )
            .map_err(|e| e.to_string())?;
            conn.last_insert_rowid()
        }
    };

    // 插入错题记录
    conn.execute(
        "INSERT INTO mistakes (question_id, subject_id, wrong_answer, time_spent)
         VALUES (?, ?, ?, ?)",
        params![question_id, data.subject_id, data.wrong_answer, data.time_spent],
    )
    .map_err(|e| e.to_string())?;

    Ok(conn.last_insert_rowid())
}

pub fn get_mistakes(db: &Database, filters: serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    let conn = db.conn().lock().unwrap();
    let mut query = String::from(
        "SELECT m.id, m.question_id, m.subject_id, s.name as subject_name,
                q.content, q.option_a, q.option_b, q.option_c, q.option_d,
                q.answer as correct_answer, m.wrong_answer, m.time_spent,
                m.is_favorite, m.mastery_level, m.created_at
         FROM mistakes m
         JOIN questions q ON m.question_id = q.id
         JOIN subjects s ON m.subject_id = s.id
         WHERE 1=1"
    );

    let mut params: Vec<String> = vec![];

    // 过滤科目
    if let Some(subject_id) = filters.get("subject_id").and_then(|v| v.as_i64()) {
        query.push_str(&format!(" AND m.subject_id = {}", subject_id));
    }

    // 过滤收藏
    if let Some(is_favorite) = filters.get("is_favorite").and_then(|v| v.as_bool()) {
        query.push_str(&format!(" AND m.is_favorite = {}", if is_favorite { 1 } else { 0 }));
    }

    // 过滤掌握程度
    if let Some(level) = filters.get("mastery_level").and_then(|v| v.as_i64()) {
        query.push_str(&format!(" AND m.mastery_level = {}", level));
    }

    // 搜索
    if let Some(search) = filters.get("search").and_then(|v| v.as_str()) {
        query.push_str(" AND q.content LIKE ?");
        params.push(format!("%{}%", search));
    }

    query.push_str(" ORDER BY m.created_at DESC");

    let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
    let mut results = Vec::new();

    let mut rows = stmt
        .query(rusqlite::params_from_iter(params))
        .map_err(|e| e.to_string())?;

    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let is_favorite: i32 = row.get(11).map_err(|e| e.to_string())?;
        results.push(serde_json::json!({
            "id": row.get::<_, i64>(0).map_err(|e| e.to_string())?,
            "question_id": row.get::<_, i64>(1).map_err(|e| e.to_string())?,
            "subject_id": row.get::<_, i64>(2).map_err(|e| e.to_string())?,
            "subject_name": row.get::<_, String>(3).map_err(|e| e.to_string())?,
            "content": row.get::<_, String>(4).map_err(|e| e.to_string())?,
            "option_a": row.get::<_, String>(5).map_err(|e| e.to_string())?,
            "option_b": row.get::<_, String>(6).map_err(|e| e.to_string())?,
            "option_c": row.get::<_, String>(7).map_err(|e| e.to_string())?,
            "option_d": row.get::<_, String>(8).map_err(|e| e.to_string())?,
            "correct_answer": row.get::<_, String>(9).map_err(|e| e.to_string())?,
            "wrong_answer": row.get::<_, String>(10).map_err(|e| e.to_string())?,
            "time_spent": row.get::<_, i32>(11).map_err(|e| e.to_string())?,
            "is_favorite": is_favorite == 1,
            "mastery_level": row.get::<_, i32>(12).map_err(|e| e.to_string())?,
            "created_at": row.get::<_, String>(13).map_err(|e| e.to_string())?,
        }));
    }

    Ok(results)
}

pub fn delete_mistake(db: &Database, id: i64) -> Result<(), String> {
    let conn = db.conn().lock().unwrap();

    conn.execute(
        "DELETE FROM mistakes WHERE id = ?",
        params![id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

pub fn toggle_favorite(db: &Database, id: i64) -> Result<(), String> {
    let conn = db.conn().lock().unwrap();

    conn.execute(
        "UPDATE mistakes SET is_favorite = CASE WHEN is_favorite = 1 THEN 0 ELSE 1 END WHERE id = ?",
        params![id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}
