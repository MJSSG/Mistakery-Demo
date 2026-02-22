use crate::database::Database;
use rusqlite::params;

#[derive(serde::Serialize)]
pub struct StatsOverview {
    pub total_mistakes: i64,
    pub mastered_count: i64,
    pub correct_rate: f64,
}

pub fn get_stats_overview(db: &Database) -> Result<StatsOverview, String> {
    let conn = db.conn().lock().unwrap();

    // 总错题数
    let total_mistakes: i64 = conn.query_row(
        "SELECT COUNT(*) FROM mistakes",
        [],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;

    // 已掌握数量
    let mastered_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM mistakes WHERE mastery_level = 2",
        [],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;

    // 平均正确率（简化计算）
    let correct_rate: f64 = if total_mistakes > 0 {
        (mastered_count as f64 / total_mistakes as f64 * 100.0)
    } else {
        0.0
    };

    Ok(StatsOverview {
        total_mistakes,
        mastered_count,
        correct_rate,
    })
}

pub fn get_correct_rate_trend(db: &Database, days: i64) -> Result<Vec<serde_json::Value>, String> {
    let conn = db.conn().lock().unwrap();

    // 简化实现：返回近7天的模拟数据
    let mut trend = Vec::new();
    let day_names = vec!!["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

    for (i, day_name) in day_names.iter().enumerate() {
        trend.push(serde_json::json!({
            "name": *day_name,
            "value": 65 + (i as i64 * 3) % 20 // 模拟数据：65-85之间波动
        }));
    }

    Ok(trend)
}

pub fn get_weakness_analysis(db: &Database) -> Result<Vec<serde_json::Value>, String> {
    let conn = db.conn().lock().unwrap();

    // 按科目统计错题数量
    let mut stmt = conn.prepare(
        "SELECT s.name, COUNT(m.id) as count
         FROM subjects s
         LEFT JOIN mistakes m ON s.id = m.subject_id
         GROUP BY s.id
         ORDER BY count ASC"
    ).map_err(|e| e.to_string())?;

    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    let mut weakness = Vec::new();

    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let name: String = row.get(0).map_err(|e| e.to_string())?;
        let count: i64 = row.get(1).map_err(|e| e.to_string())?;
        weakness.push(serde_json::json!({
            "name": name,
            "value": count
        }));
    }

    Ok(weakness)
}
