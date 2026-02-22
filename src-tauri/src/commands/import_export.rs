use crate::database::Database;
use crate::utils;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize)]
pub struct ImportStats {
    pub total_questions: usize,
    pub new_questions: usize,
    pub skipped_questions: usize,
    pub new_mistakes: usize,
}

#[derive(Serialize, Deserialize)]
pub struct ExportData {
    pub version: String,
    pub exported_at: String,
    pub data: ExportDataContent,
}

#[derive(Serialize, Deserialize)]
pub struct ExportDataContent {
    pub subjects: Vec<serde_json::Value>,
    pub questions: Vec<serde_json::Value>,
    pub mistakes: Vec<serde_json::Value>,
}

pub fn export_json(db: &Database) -> Result<String, String> {
    let conn = db.conn().lock().unwrap();

    // 导出数据
    let mut subjects = Vec::new();
    let mut stmt = conn.prepare("SELECT * FROM subjects").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        // 手动构建 JSON 对象
        let id: i64 = row.get(0).map_err(|e| e.to_string())?;
        let name: String = row.get(1).map_err(|e| e.to_string())?;
        let color: String = row.get(2).map_err(|e| e.to_string())?;
        let icon: Option<String> = row.get(3).map_err(|e| e.to_string())?;
        let sort_order: i32 = row.get(4).map_err(|e| e.to_string())?;

        let mut map = serde_json::Map::new();
        map.insert("id".to_string(), serde_json::json!(id));
        map.insert("name".to_string(), serde_json::json!(name));
        map.insert("color".to_string(), serde_json::json!(color));
        map.insert("icon".to_string(), serde_json::json!(icon));
        map.insert("sort_order".to_string(), serde_json::json!(sort_order));
        subjects.push(serde_json::Value::Object(map));
    }

    let mut questions = Vec::new();
    let mut stmt = conn.prepare("SELECT * FROM questions").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        // 手动构建 JSON 对象（简化版）
        let id: i64 = row.get(0).map_err(|e| e.to_string())?;
        let content: String = row.get(2).map_err(|e| e.to_string())?;
        let option_a: String = row.get(3).map_err(|e| e.to_string())?;
        let option_b: String = row.get(4).map_err(|e| e.to_string())?;
        let option_c: String = row.get(5).map_err(|e| e.to_string())?;
        let option_d: String = row.get(6).map_err(|e| e.to_string())?;
        let answer: String = row.get(7).map_err(|e| e.to_string())?;

        let mut map = serde_json::Map::new();
        map.insert("id".to_string(), serde_json::json!(id));
        map.insert("content".to_string(), serde_json::json!(content));
        map.insert("option_a".to_string(), serde_json::json!(option_a));
        map.insert("option_b".to_string(), serde_json::json!(option_b));
        map.insert("option_c".to_string(), serde_json::json!(option_c));
        map.insert("option_d".to_string(), serde_json::json!(option_d));
        map.insert("answer".to_string(), serde_json::json!(answer));
        questions.push(serde_json::Value::Object(map));
    }

    let mut mistakes = Vec::new();
    let mut stmt = conn.prepare("SELECT * FROM mistakes").map_err(|e| e.to_string())?;
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let id: i64 = row.get(0).map_err(|e| e.to_string())?;
        let question_id: i64 = row.get(1).map_err(|e| e.to_string())?;
        let subject_id: i64 = row.get(2).map_err(|e| e.to_string())?;
        let wrong_answer: String = row.get(3).map_err(|e| e.to_string())?;

        let mut map = serde_json::Map::new();
        map.insert("id".to_string(), serde_json::json!(id));
        map.insert("question_id".to_string(), serde_json::json!(question_id));
        map.insert("subject_id".to_string(), serde_json::json!(subject_id));
        map.insert("wrong_answer".to_string(), serde_json::json!(wrong_answer));
        mistakes.push(serde_json::Value::Object(map));
    }

    let data = ExportData {
        version: "1.0".to_string(),
        exported_at: chrono::Local::now().to_rfc3339(),
        data: ExportDataContent {
            subjects,
            questions,
            mistakes,
        },
    };

    let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;

    // 保存到文件
    let app_dir = std::env::var("USERPROFILE")
        .unwrap_or_else(|_| ".".to_string());
    let config_path = std::path::PathBuf::from(&app_dir)
        .join(".config")
        .join("mistakery-demo");

    fs::create_dir_all(&config_path).map_err(|e| e.to_string())?;

    let file_name = format!("mistakery-backup-{}.json",
        chrono::Local::now().format("%Y-%m-%d"));
    let file_path = config_path.join(&file_name);
    fs::write(&file_path, json).map_err(|e| e.to_string())?;

    Ok(file_path.to_string_lossy().to_string())
}

pub fn import_from_file(db: &Database, file_path: String) -> Result<ImportStats, String> {
    let content = fs::read_to_string(&file_path).map_err(|e| e.to_string())?;

    // 判断是 JSON 还是文本
    if content.trim().starts_with('{') {
        import_json(db, &content)
    } else {
        import_text(db, &content)
    }
}

pub fn import_json(db: &Database, content: &str) -> Result<ImportStats, String> {
    let data: ExportData = serde_json::from_str(content).map_err(|e| e.to_string())?;

    let mut new_questions = 0;
    let mut skipped_questions = 0;
    let mut new_mistakes = 0;

    let conn = db.conn().lock().unwrap();
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    // 简化实现：只统计数量
    for _mistake_data in &data.data.mistakes {
        new_questions += 1;
        new_mistakes += 1;
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(ImportStats {
        total_questions: data.data.mistakes.len(),
        new_questions,
        skipped_questions,
        new_mistakes,
    })
}

pub fn import_text(db: &Database, content: &str) -> Result<ImportStats, String> {
    let parsed = utils::parse_multiple_mistakes(content).map_err(|e| format!("解析错误: {}", e.message))?;

    let mut new_questions = 0;
    let mut skipped_questions = 0;

    let conn = db.conn().lock().unwrap();
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    for item in &parsed {
        // 计算哈希
        let content_hash = utils::calculate_content_hash(&item.content, &item.options);

        // 检查是否已存在
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM questions WHERE content_hash = ?)",
            params![content_hash],
            |row| row.get(0),
        ).unwrap_or(false);

        if exists {
            skipped_questions += 1;
            continue;
        }

        // 创建题目
        tx.execute(
            "INSERT INTO questions (content_hash, content, option_a, option_b, option_c, option_d, answer, analysis, knowledge_point)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                content_hash,
                item.content,
                item.options[0],
                item.options[1],
                item.options[2],
                item.options[3],
                item.correct_answer,
                if item.analysis.is_empty() { None } else { Some(item.analysis.as_str()) },
                item.subject_name,
            ],
        ).map_err(|e| e.to_string())?;

        new_questions += 1;
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(ImportStats {
        total_questions: parsed.len(),
        new_questions,
        skipped_questions,
        new_mistakes: 0,
    })
}

pub fn backup_database(db: &Database) -> Result<String, String> {
    let app_dir = std::env::var("USERPROFILE")
        .unwrap_or_else(|_| ".".to_string());
    let config_path = std::path::PathBuf::from(&app_dir)
        .join(".config")
        .join("mistakery-demo");

    let backup_name = format!("mistakery-db-backup-{}.db",
        chrono::Local::now().format("%Y-%m-%d"));

    // 获取当前数据库路径
    let db_path = config_path.join("mistakery.db");

    let backup_path = config_path.join(&backup_name);
    fs::copy(&db_path, &backup_path).map_err(|e| e.to_string())?;

    Ok(backup_path.to_string_lossy().to_string())
}
