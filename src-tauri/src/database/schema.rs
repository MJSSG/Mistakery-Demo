pub const SCHEMA_SQL: &str = r#"
-- 科目表
CREATE TABLE IF NOT EXISTS subjects (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL,
    icon TEXT,
    sort_order INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now'))
);

-- 题目表
CREATE TABLE IF NOT EXISTS questions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    content_hash TEXT UNIQUE NOT NULL,
    content TEXT NOT NULL,
    option_a TEXT NOT NULL,
    option_b TEXT NOT NULL,
    option_c TEXT NOT NULL,
    option_d TEXT NOT NULL,
    answer TEXT NOT NULL,
    analysis TEXT,
    knowledge_point TEXT NOT NULL,
    difficulty INTEGER DEFAULT 1,
    correct_rate REAL,
    created_at TEXT DEFAULT (datetime('now'))
);

-- 错题记录表
CREATE TABLE IF NOT EXISTS mistakes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    question_id INTEGER NOT NULL,
    subject_id INTEGER NOT NULL,
    wrong_answer TEXT NOT NULL,
    time_spent INTEGER DEFAULT 0,
    note TEXT,
    is_favorite INTEGER DEFAULT 0,
    mastery_level INTEGER DEFAULT 0,
    review_count INTEGER DEFAULT 0,
    last_review_at TEXT,
    created_at TEXT DEFAULT (datetime('now')),
    updated_at TEXT DEFAULT (datetime('now')),
    FOREIGN KEY (question_id) REFERENCES questions(id),
    FOREIGN KEY (subject_id) REFERENCES subjects(id)
);

-- 练习会话表
CREATE TABLE IF NOT EXISTS practice_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TEXT DEFAULT (datetime('now'))
);

-- 练习记录表
CREATE TABLE IF NOT EXISTS practice_records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id INTEGER NOT NULL,
    mistake_id INTEGER NOT NULL,
    user_answer TEXT,
    is_correct INTEGER DEFAULT 0,
    time_spent INTEGER DEFAULT 0,
    created_at TEXT DEFAULT (datetime('now')),
    FOREIGN KEY (session_id) REFERENCES practice_sessions(id),
    FOREIGN KEY (mistake_id) REFERENCES mistakes(id)
);

-- 索引
CREATE INDEX IF NOT EXISTS idx_mistakes_subject ON mistakes(subject_id);
CREATE INDEX IF NOT EXISTS idx_mistakes_mastery ON mistakes(mastery_level);
CREATE INDEX IF NOT EXISTS idx_mistakes_favorite ON mistakes(is_favorite);
CREATE INDEX IF NOT EXISTS idx_practice_records_session ON practice_records(session_id);
"#;

pub const INITIAL_SUBJECTS_SQL: &str = r#"
INSERT OR IGNORE INTO subjects (name, color, icon, sort_order) VALUES
    ('政治理论', '#ff6e00', 'book', 1),
    ('常识判断', '#52c41a', 'compass', 2),
    ('言语理解', '#1890ff', 'chat', 3),
    ('数量关系', '#722ed1', 'calculator', 4),
    ('判断推理', '#fa8c16', 'connection', 5);
"#;
