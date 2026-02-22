use crate::database::Database;
use crate::models::Subject;

pub fn get_subjects(db: &Database) -> Result<Vec<Subject>, String> {
    let conn = db.conn().lock().unwrap();

    let mut stmt = conn
        .prepare("SELECT id, name, color, icon, sort_order FROM subjects ORDER BY sort_order")
        .map_err(|e| e.to_string())?;

    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    let mut subjects = Vec::new();

    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        subjects.push(Subject::from_row(&row).map_err(|e| e.to_string())?);
    }

    Ok(subjects)
}
