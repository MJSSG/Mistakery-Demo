# Mistakery-Demo 设计文档

**日期**: 2026-02-22
**项目**: 本地错题学习程序
**版本**: 1.0

---

## 1. 项目概述

Mistakery-Demo 是一个**完全本地单机运行**的错题学习桌面应用，帮助用户高效管理和复习错题。

### 1.1 核心功能

- **错题录入**: 粘贴错题内容，自动解析题目、答案、解析
- **错题学习**: 智能组卷，计时练习，自动批阅，查看解析
- **统计分析**: 基础统计，正确率趋势，知识点薄弱分析
- **数据管理**: 导出/导入错题，数据库备份

### 1.2 目标用户

公务员考试考生，用于管理政治理论、常识判断、言语理解、数量关系、判断推理等科目的错题。

### 1.3 设计原则

- 无需登录，完全本地运行
- 简单易用，快速录入
- 智能解析，自动去重
- 数据安全，支持导出备份

---

## 2. 技术架构

### 2.1 技术栈

| 层级     | 技术                                |
| -------- | ----------------------------------- |
| 桌面框架 | Tauri 2.x                           |
| 前端     | Vue 3 + Vite + Element Plus + Pinia |
| 后端     | Rust                                |
| 数据库   | SQLite                              |
| 图表     | ECharts                             |

### 2.2 架构图

```
┌─────────────────────────────────────────────────────────────┐
│                    Tauri Desktop App                         │
├─────────────────────────────────────────────────────────────┤
│  Frontend (Vue 3 + Element Plus)                            │
│  ├── views/         (页面组件)                               │
│  ├── components/    (通用组件)                               │
│  ├── stores/        (Pinia 状态管理)                         │
│  └── api/           (Tauri API 调用)                         │
├─────────────────────────────────────────────────────────────┤
│  Tauri IPC Bridge                                                │
├─────────────────────────────────────────────────────────────┤
│  Backend (Rust)                                              │
│  ├── commands       (Tauri 命令)                             │
│  ├── models         (数据模型)                               │
│  └── database       (SQLite 操作)                            │
└─────────────────────────────────────────────────────────────┘
```

### 2.3 项目结构

```
Mistakery-Demo/
├── src-tauri/                 # Rust 后端
│   ├── src/
│   │   ├── commands/          # Tauri 命令
│   │   │   ├── mod.rs
│   │   │   ├── mistake.rs     # 错题相关命令
│   │   │   ├── practice.rs    # 练习相关命令
│   │   │   ├── stats.rs       # 统计相关命令
│   │   │   └── import_export.rs
│   │   ├── models/            # 数据模型
│   │   │   ├── mod.rs
│   │   │   ├── mistake.rs
│   │   │   ├── practice.rs
│   │   │   └── subject.rs
│   │   ├── database/          # 数据库操作
│   │   │   ├── mod.rs
│   │   │   ├── connection.rs
│   │   │   └── schema.rs
│   │   └── utils/             # 工具函数
│   │       └── parser.rs      # 题目解析器
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── src/                       # Vue 3 前端
│   ├── views/
│   │   ├── HomeView.vue
│   │   ├── MistakeEntryView.vue    # 错题录入
│   │   ├── MistakeListView.vue     # 错题列表
│   │   ├── MistakeDetailView.vue   # 错题详情
│   │   ├── PracticeSetupView.vue   # 练习设置（组卷）
│   │   ├── PracticeView.vue        # 开始练习
│   │   ├── PracticeResultView.vue  # 练习结果
│   │   ├── StatisticsView.vue      # 统计分析
│   │   └── SettingsView.vue        # 设置（导出/导入）
│   ├── components/
│   │   ├── QuestionCard.vue
│   │   ├── AnswerEditor.vue
│   │   └── StatsChart.vue
│   ├── stores/
│   │   ├── mistake.ts
│   │   ├── practice.ts
│   │   ├── subject.ts
│   │   └── app.ts
│   ├── api/
│   │   └── tauri.ts
│   ├── types/
│   │   └── index.ts
│   ├── App.vue
│   └── main.ts
│
├── docs/plans/                # 设计文档
├── package.json
├── vite.config.ts
└── README.md
```

---

## 3. 数据库设计

### 3.1 表结构

#### subjects（科目表）

```sql
CREATE TABLE subjects (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,        -- 一级分类名称
    color TEXT NOT NULL,              -- 显示颜色
    icon TEXT,                        -- 图标名称
    sort_order INTEGER DEFAULT 0,     -- 显示顺序
    created_at TEXT DEFAULT (datetime('now'))
);
```

预置数据：政治理论、常识判断、言语理解、数量关系、判断推理

#### questions（题目表）

```sql
CREATE TABLE questions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    content_hash TEXT UNIQUE NOT NULL,  -- 内容哈希（用于去重）
    content TEXT NOT NULL,               -- 题目内容
    option_a TEXT NOT NULL,              -- 选项 A
    option_b TEXT NOT NULL,              -- 选项 B
    option_c TEXT NOT NULL,              -- 选项 C
    option_d TEXT NOT NULL,              -- 选项 D
    answer TEXT NOT NULL,                -- 正确答案（A/B/C/D）
    analysis TEXT,                       -- 解析
    knowledge_point TEXT NOT NULL,       -- 二级分类
    difficulty INTEGER DEFAULT 1,        -- 难度：1-简单, 2-中等, 3-困难
    correct_rate REAL,                   -- 全站正确率（0-100）
    created_at TEXT DEFAULT (datetime('now'))
);
```

#### mistakes（错题记录表）

```sql
CREATE TABLE mistakes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    question_id INTEGER NOT NULL,        -- 关联题目
    subject_id INTEGER NOT NULL,         -- 一级分类
    wrong_answer TEXT NOT NULL,          -- 错误答案
    time_spent INTEGER DEFAULT 0,        -- 答题用时（秒）
    note TEXT,                           -- 个人笔记
    is_favorite INTEGER DEFAULT 0,       -- 是否收藏
    mastery_level INTEGER DEFAULT 0,     -- 0-未知, 1-熟悉, 2-掌握
    review_count INTEGER DEFAULT 0,      -- 复习次数
    last_review_at TEXT,                 -- 最后复习时间
    created_at TEXT DEFAULT (datetime('now')),
    updated_at TEXT DEFAULT (datetime('now')),
    FOREIGN KEY (question_id) REFERENCES questions(id),
    FOREIGN KEY (subject_id) REFERENCES subjects(id)
);
```

#### exams（试卷表）

```sql
CREATE TABLE exams (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,                 -- 试卷名称
    config TEXT NOT NULL,               -- 筛选配置（JSON）
    question_ids TEXT NOT NULL,         -- 题目 ID 列表（JSON）
    created_at TEXT DEFAULT (datetime('now'))
);
```

#### practice_records（练习记录表）

```sql
CREATE TABLE practice_records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    exam_id INTEGER NOT NULL,           -- 关联试卷
    started_at TEXT NOT NULL,           -- 开始时间
    completed_at TEXT NOT NULL,         -- 完成时间
    time_spent INTEGER NOT NULL,        -- 耗时（秒）
    total_count INTEGER NOT NULL,       -- 总题数
    correct_count INTEGER NOT NULL,     -- 正确数
    wrong_count INTEGER NOT NULL,       -- 错误数
    FOREIGN KEY (exam_id) REFERENCES exams(id)
);
```

#### practice_answers（答题记录表）

```sql
CREATE TABLE practice_answers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    record_id INTEGER NOT NULL,         -- 关联练习记录
    mistake_id INTEGER NOT NULL,        -- 关联错题
    user_answer TEXT NOT NULL,          -- 用户答案
    is_correct INTEGER NOT NULL,        -- 是否正确
    time_spent INTEGER NOT NULL,        -- 本题耗时（秒）
    FOREIGN KEY (record_id) REFERENCES practice_records(id),
    FOREIGN KEY (mistake_id) REFERENCES mistakes(id)
);
```

#### study_logs（学习记录表）

```sql
CREATE TABLE study_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    action TEXT NOT NULL,               -- 动作：entry, practice, review
    count INTEGER DEFAULT 1,            -- 数量
    duration INTEGER DEFAULT 0,         -- 时长（秒）
    created_at TEXT DEFAULT (datetime('now'))
);
```

### 3.2 索引

```sql
CREATE INDEX idx_mistakes_subject ON mistakes(subject_id);
CREATE INDEX idx_mistakes_mastery ON mistakes(mastery_level);
CREATE INDEX idx_mistakes_favorite ON mistakes(is_favorite);
CREATE INDEX idx_questions_type ON questions(knowledge_point);
CREATE INDEX idx_practice_records_date ON practice_records(started_at);
```

### 3.3 二级分类

```
政治理论：马思、毛思、中特、时政、党史
常识判断：法律、历史、地理、经济、人文、科技
言语理解：逻辑填空、片段阅读、语句表达
数量关系：简单计算、行程问题、工程问题、概率问题、几何问题、经济利润、排列组合
判断推理：图形推理、定义判断、类比推理、逻辑判断
```

---

## 4. 功能模块设计

### 4.1 错题录入

**流程**: 选择分类 → 粘贴错题 → 自动解析 → 预览确认 → 保存

**解析规则**:

- 第一行：二级分类
- 第二行：题目内容
- 选项：`**A**xxx **B**xxx **C**xxx **D**xxx`
- 答案：`我的答案：X 正确答案：Y`
- 用时：`答题用时：**XX秒**`
- 正确率：`全站正确率：**XX%**`
- 解析：`解析`之后的内容

### 4.2 错题列表

**功能**:

- 按科目、收藏、掌握程度筛选
- 搜索题目内容
- 查看详情、编辑、删除
- 批量操作

### 4.3 智能组卷

**筛选条件**:

- 科目（多选）
- 掌握程度（未知/熟悉/掌握）
- 题目数量（10/20/50题）

**流程**: 设置筛选条件 → 查看可用题目数 → 开始练习

### 4.4 练习功能

**答题中**:

- 显示当前题号/总题数
- 实时计时器
- 上一题/下一题导航
- 提交试卷按钮（右上角）

**批阅结果**:

- 总用时、正确率统计
- 每题显示我的答案 vs 正确答案
- 每题下方显示解析
- 可选：仅查看错题

### 4.5 统计分析

**统计项**:

- 错题总数、已掌握数量、平均正确率
- 正确率趋势（近7天折线图）
- 知识点薄弱分析（柱状图）
- 科目分布（饼图）
- 学习时长统计

### 4.6 数据管理

**导出**:

- 导出所有错题为 JSON 文件

**导入**:

- JSON 文件导入（自动去重）
- 文本文件批量导入（支持粘贴格式）
- 直接粘贴导入

**备份**:

- 备份 SQLite 数据库文件

---

## 5. API 设计

### 5.1 错题相关

```rust
#[tauri::command]
async fn parse_mistake(text: String) -> Result<ParsedMistake, String>

#[tauri::command]
async fn save_mistake(data: SaveMistakeData) -> Result<i64, String>

#[tauri::command]
async fn get_mistakes(filters: MistakeFilters) -> Result<Vec<MistakeItem>, String>

#[tauri::command]
async fn get_mistake_detail(id: i64) -> Result<MistakeDetail, String>

#[tauri::command]
async fn update_mistake(id: i64, data: UpdateMistakeData) -> Result<(), String>

#[tauri::command]
async fn delete_mistake(id: i64) -> Result<(), String>

#[tauri::command]
async fn batch_delete_mistakes(ids: Vec<i64>) -> Result<(), String>

#[tauri::command]
async fn toggle_favorite(id: i64) -> Result<(), String>
```

### 5.2 练习相关

```rust
#[tauri::command]
async fn get_available_count(config: ExamConfig) -> Result<i64, String>

#[tauri::command]
async fn create_exam(config: ExamConfig) -> Result<i64, String>

#[tauri::command]
async fn start_practice(exam_id: i64) -> Result<PracticeSession, String>

#[tauri::command]
async fn submit_answer(session_id: i64, question_index: usize, answer: String) -> Result<(), String>

#[tauri::command]
async fn submit_exam(session_id: i64) -> Result<PracticeResult, String>

#[tauri::command]
async fn get_practice_result(record_id: i64, only_wrong: bool) -> Result<Vec<QuestionResult>, String>
```

### 5.3 统计相关

```rust
#[tauri::command]
async fn get_stats_overview() -> Result<StatsOverview, String>

#[tauri::command]
async fn get_correct_rate_trend(days: i64) -> Result<Vec<TrendPoint>, String>

#[tauri::command]
async fn get_weakness_analysis() -> Result<Vec<WeaknessItem>, String>

#[tauri::command]
async fn get_subject_distribution() -> Result<Vec<SubjectStat>, String>
```

### 5.4 导入导出

```rust
#[tauri::command]
async fn export_json() -> Result<String, String>

#[tauri::command]
async fn import_json(file_path: String) -> Result<ImportStats, String>

#[tauri::command]
async fn import_text_file(file_path: String) -> Result<ImportStats, String>

#[tauri::command]
async fn import_text(text: String) -> Result<ImportStats, String>

#[tauri::command]
async fn backup_database() -> Result<String, String>
```

---

## 6. UI 设计

### 6.1 整体布局

- 左侧：导航侧边栏
- 主区域：内容页面

### 6.2 页面列表

| 路由                     | 页面     | 功能           |
| ------------------------ | -------- | -------------- |
| `/`                    | 首页     | 概览统计       |
| `/entry`               | 错题录入 | 粘贴录入       |
| `/mistakes`            | 错题列表 | 查看、编辑错题 |
| `/practice/setup`      | 智能组卷 | 筛选题目       |
| `/practice/:id`        | 开始练习 | 答题界面       |
| `/practice/result/:id` | 练习结果 | 批阅结果       |
| `/statistics`          | 统计分析 | 图表统计       |
| `/settings`            | 设置     | 导入导出       |

### 6.3 设计风格

- 主色调：橙色（#ff6e00）
- 组件库：Element Plus
- 图标库：Element Plus Icons

---

## 7. 开发计划

详见实现计划文档。

---

## 8. 附录

### 8.1 导入格式示例

**文本格式**:

```
常识判断

下列选项中，最直接体现了生命新陈代谢的是：

**A**长江后浪推前浪，一浪高过一浪

**B**今春，香肌消几分，履带宽三寸

**C**江畔何人初见月，江月何年初照人

**D**庭中地白树栖鸦，冷露无声湿桂花

我的答案：D 正确答案：B

答题用时：**17秒**

全站正确率：**54%**

解析

【思路】
A项："长江后浪推前浪..."
B项："今春，香肌消几分..."
因此，答案为B。
```

### 8.2 去重机制

基于 `content_hash`（题目内容+选项的 SHA256 哈希）识别重复题目。

### 8.3 数据库文件位置

- Windows: `%APPDATA%\com.mistakery.demo\data.db`
- macOS: `~/Library/Application Support/com.mistakery.demo/data.db`
- Linux: `~/.config/com.mistakery.demo/data.db`
