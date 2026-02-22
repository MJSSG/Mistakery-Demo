#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod commands;
mod models;
mod utils;

use database::Database;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

static DB: Mutex<Option<Database>> = Mutex::new(None);

fn get_db_path() -> PathBuf {
    let app_dir = std::env::var("USERPROFILE")
        .unwrap_or_else(|_| ".".to_string());
    let config_path = format!("{}/.config/mistakery-demo", app_dir);
    PathBuf::from(config_path).join("mistakery.db")
}

#[tauri::command]
fn init_database() -> Result<(), String> {
    let db_path = get_db_path();

    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let db = Database::new(db_path).map_err(|e| e.to_string())?;
    db.init().map_err(|e| e.to_string())?;

    let mut db_guard = DB.lock().unwrap();
    *db_guard = Some(db);

    Ok(())
}

#[tauri::command]
fn parse_mistake(text: String) -> Result<utils::ParsedMistake, String> {
    utils::parse_mistake_text(&text).map_err(|e| e.message)
}

#[tauri::command]
fn parse_multiple_mistakes(text: String) -> Result<Vec<utils::ParsedMistake>, String> {
    utils::parse_multiple_mistakes(&text).map_err(|e| e.message)
}

#[tauri::command]
async fn get_subjects() -> Result<Vec<models::Subject>, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::subject::get_subjects(db)
}

#[tauri::command]
async fn save_mistake(data: commands::mistake::SaveMistakeData) -> Result<i64, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::mistake::save_mistake(db, data)
}

#[tauri::command]
async fn get_mistakes(filters: serde_json::Value) -> Result<Vec<serde_json::Value>, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::mistake::get_mistakes(db, filters)
}

#[tauri::command]
async fn delete_mistake(id: i64) -> Result<(), String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::mistake::delete_mistake(db, id)
}

#[tauri::command]
async fn toggle_favorite(id: i64) -> Result<(), String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::mistake::toggle_favorite(db, id)
}

#[tauri::command]
async fn export_json() -> Result<String, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::import_export::export_json(db)
}

#[tauri::command]
async fn import_from_file(file_path: String) -> Result<commands::import_export::ImportStats, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::import_export::import_from_file(db, file_path)
}

#[tauri::command]
async fn import_from_text(text: String) -> Result<commands::import_export::ImportStats, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::import_export::import_text(db, &text)
}

#[tauri::command]
async fn backup_database() -> Result<String, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::import_export::backup_database(db)
}

#[tauri::command]
async fn get_available_count(config: commands::practice::ExamConfig) -> Result<i64, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::practice::get_available_count(db, config)
}

#[tauri::command]
async fn create_exam(config: commands::practice::ExamConfig) -> Result<i64, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::practice::create_exam(db, config)
}

#[tauri::command]
async fn get_practice_questions(exam_id: i64) -> Result<commands::practice::PracticeQuestions, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::practice::get_practice_questions(db, exam_id)
}

#[tauri::command]
async fn get_practice_result(record_id: i64) -> Result<commands::practice::PracticeResult, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::practice::get_practice_result(db, record_id)
}

#[tauri::command]
async fn submit_practice(data: serde_json::Value) -> Result<i64, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::practice::submit_practice(db, data)
}

#[tauri::command]
async fn get_stats_overview() -> Result<commands::stats::StatsOverview, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::stats::get_stats_overview(db)
}

#[tauri::command]
async fn get_correct_rate_trend(days: i64) -> Result<Vec<serde_json::Value>, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::stats::get_correct_rate_trend(db, days)
}

#[tauri::command]
async fn get_weakness_analysis() -> Result<Vec<serde_json::Value>, String> {
    let db_guard = DB.lock().unwrap();
    let db = db_guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;

    commands::stats::get_weakness_analysis(db)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            init_database,
            parse_mistake,
            parse_multiple_mistakes,
            get_subjects,
            save_mistake,
            get_mistakes,
            delete_mistake,
            toggle_favorite,
            export_json,
            import_from_file,
            import_from_text,
            backup_database,
            get_available_count,
            create_exam,
            get_practice_questions,
            get_practice_result,
            submit_practice,
            get_stats_overview,
            get_correct_rate_trend,
            get_weakness_analysis,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
