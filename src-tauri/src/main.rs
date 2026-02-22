#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod models;
mod utils;

use database::Database;
use std::fs;
use std::path::PathBuf;

fn get_db_path() -> PathBuf {
    let app_dir = std::env::var("USERPROFILE")
        .unwrap_or_else(|| ".".to_string());
    let config_path = format!("{}/.config/mistakery-demo", app_dir);
    PathBuf::from(config_path).join("mistakery.db")
}

#[tauri::command]
async fn init_database() -> Result<(), String> {
    let db_path = get_db_path();

    // 确保目录存在
    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let db = Database::new(db_path).map_err(|e| e.to_string())?;
    db.init().map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn parse_mistake(text: String) -> Result<utils::ParsedMistake, String> {
    utils::parse_mistake_text(&text).map_err(|e| e.message)
}

#[tauriari::command]
async fn parse_multiple_mistakes(text: String) -> Result<Vec<utils::ParsedMistake>, String> {
    utils::parse_multiple_mistakes(&text).map_err(|e| e.message)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            init_database,
            parse_mistake,
            parse_multiple_mistakes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
