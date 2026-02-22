use rusqlite::{Connection, Result as SqliteResult};
use std::path::PathBuf;
use std::sync::Mutex;
use crate::database::schema;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: PathBuf) -> SqliteResult<Self> {
        let conn = Connection::open(db_path)?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    pub fn init(&self) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        // 创建表
        conn.execute_batch(schema::SCHEMA_SQL)?;
        // 插入初始科目数据
        conn.execute_batch(schema::INITIAL_SUBJECTS_SQL)?;
        Ok(())
    }

    pub fn conn(&self) -> &Mutex<Connection> {
        &self.conn
    }
}
