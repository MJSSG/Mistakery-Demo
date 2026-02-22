use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};

#[derive(Debug, Serialize, Deserialize)]
pub struct ParsedMistake {
    pub subject_name: String,
    pub content: String,
    pub options: [String; 4],
    pub my_answer: String,
    pub correct_answer: String,
    pub time_spent: Option<u32>,
    pub correct_rate: Option<f32>,
    pub analysis: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
}

pub fn parse_mistake_text(text: &str) -> Result<ParsedMistake, ParseError> {
    let lines: Vec<&str> = text.lines().collect();
    let mut index = 0;

    // 跳过空行
    while index < lines.len() && lines[index].trim().is_empty() {
        index += 1;
    }

    // 第一行：二级分类
    if index >= lines.len() {
        return Err(ParseError {
            message: "Missing subject name".into(),
            line: 0,
        });
    }
    let subject_name = lines[index].trim().to_string();
    index += 1;

    // 跳过空行
    while index < lines.len() && lines[index].trim().is_empty() {
        index += 1;
    }

    // 第二行：题目内容
    if index >= lines.len() {
        return Err(ParseError {
            message: "Missing question content".into(),
            line: index,
        });
    }
    let content = lines[index].trim().to_string();
    index += 1;

    // 跳过空行
    while index < lines.len() && lines[index].trim().is_empty() {
        index += 1;
    }

    // 解析选项 A-D
    let mut options = [String::new(), String::new(), String::new(), String::new()];
    for i in 0..4 {
        if index >= lines.len() {
            return Err(ParseError {
                message: format!("Missing option {}", ['A', 'B', 'C', 'D'][i]),
                line: index,
            });
        }
        let line = lines[index].trim();
        let option_label = ['A', 'B', 'C', 'D'][i];
        let prefix = format!("**{}**", option_label);

        if !line.starts_with(&prefix) {
            return Err(ParseError {
                message: format!("Invalid option format for {}", option_label),
                line: index,
            });
        }

        options[i] = line[prefix.len()..].trim().to_string();
        index += 1;

        // 跳过空行
        while index < lines.len() && lines[index].trim().is_empty() {
            index += 1;
        }
    }

    // 解析答案行：我的答案：X 正确答案：Y
    if index >= lines.len() {
        return Err(ParseError {
            message: "Missing answer line".into(),
            line: index,
        });
    }
    let answer_line = lines[index].trim();
    let (my_answer, correct_answer) = parse_answer_line(answer_line)?;
    index += 1;

    // 解析其他字段
    let mut time_spent = None;
    let mut correct_rate = None;

    while index < lines.len() {
        let line = lines[index].trim();

        if line.starts_with("答题用时：") {
            time_spent = parse_time_spent(line);
        } else if line.starts_with("全站正确率：") {
            correct_rate = parse_correct_rate(line);
        } else if line == "解析" {
            // 解析开始，收集剩余内容
            index += 1;
            let analysis: String = lines[index..].join("\n");
            return Ok(ParsedMistake {
                subject_name,
                content,
                options,
                my_answer,
                correct_answer,
                time_spent,
                correct_rate,
                analysis,
            });
        }

        index += 1;
    }

    // 没有解析部分
    Ok(ParsedMistake {
        subject_name,
        content,
        options,
        my_answer,
        correct_answer,
        time_spent,
        correct_rate,
        analysis: String::new(),
    })
}

fn parse_answer_line(line: &str) -> Result<(String, String), ParseError> {
    // 格式：我的答案：X 正确答案：Y
    let re = regex::Regex::new(r"我的答案：([A-D])").unwrap();
    let re2 = regex::Regex::new(r"正确答案：([A-D])").unwrap();

    let my_answer = re
        .captures(line)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string());

    let correct_answer = re2
        .captures(line)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string());

    match (my_answer, correct_answer) {
        (Some(a), Some(b)) => Ok((a, b)),
        _ => Err(ParseError {
            message: "Invalid answer format".into(),
            line: 0,
        }),
    }
}

fn parse_time_spent(line: &str) -> Option<u32> {
    let re = regex::Regex::new(r"答题用时：\*\*(\d+)秒\*\*").unwrap();
    re.captures(line)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok())
}

fn parse_correct_rate(line: &str) -> Option<f32> {
    let re = regex::Regex::new(r"全站正确率：\*\*(\d+)%\*\*").unwrap();
    re.captures(line)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<f32>().ok())
        .map(|p| p / 100.0)
}

pub fn calculate_content_hash(content: &str, options: &[String; 4]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    for opt in options {
        hasher.update(opt.as_bytes());
    }
    format!("{:x}", hasher.finalize())
}

// 解析多道题目
pub fn parse_multiple_mistakes(text: &str) -> Result<Vec<ParsedMistake>, ParseError> {
    let blocks: Vec<&str> = text.split("\n\n").collect();
    let mut results = Vec::new();

    for (i, block) in blocks.iter().enumerate() {
        if block.trim().is_empty() {
            continue;
        }
        match parse_mistake_text(block) {
            Ok(parsed) => results.push(parsed),
            Err(e) => {
                return Err(ParseError {
                    message: format!("Error parsing question {}: {}", i + 1, e.message),
                    line: i,
                })
            }
        }
    }

    if results.is_empty() {
        return Err(ParseError {
            message: "No valid questions found".into(),
            line: 0,
        });
    }

    Ok(results)
}
