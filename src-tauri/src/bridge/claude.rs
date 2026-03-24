use super::{ParsedConversation, ParsedMessage};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct ClaudeJsonlEntry {
    #[serde(rename = "type")]
    entry_type: Option<String>,
    role: Option<String>,
    message: Option<ClaudeMessage>,
    timestamp: Option<String>,
    model: Option<String>,
    #[allow(dead_code)]
    cwd: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ClaudeMessage {
    #[allow(dead_code)]
    role: Option<String>,
    content: Option<serde_json::Value>,
    model: Option<String>,
}

/// Find the Claude projects directory for a given project path.
/// Claude Code stores conversations in ~/.claude/projects/{hash}/
/// where hash is derived from the absolute project path.
fn find_claude_project_dir(project_path: &str) -> Result<Option<PathBuf>, String> {
    let home = dirs::home_dir().ok_or("no home dir")?;
    let claude_projects = home.join(".claude").join("projects");

    if !claude_projects.exists() {
        return Ok(None);
    }

    let canonical = std::fs::canonicalize(project_path)
        .unwrap_or_else(|_| PathBuf::from(project_path));
    let path_str = canonical.to_string_lossy();

    // Claude Code uses the path with slashes replaced by dashes as directory name
    // e.g. /Users/foo/project -> -Users-foo-project
    let hashed = path_str.replace('/', "-");

    let target = claude_projects.join(&hashed);
    if target.exists() {
        return Ok(Some(target));
    }

    // Fallback: scan directories for a match in their stored metadata
    let entries = std::fs::read_dir(&claude_projects)
        .map_err(|e| format!("failed to read ~/.claude/projects: {}", e))?;

    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        // Check if directory name contains the project folder name
        let dir_name = dir.file_name().unwrap_or_default().to_string_lossy().to_string();
        if dir_name.contains(&hashed) || hashed.contains(&dir_name) {
            return Ok(Some(dir));
        }
    }

    Ok(None)
}

/// Parse all JSONL conversation files from the Claude project directory.
pub fn parse_conversations(project_path: &str) -> Result<Vec<ParsedConversation>, String> {
    let project_dir = find_claude_project_dir(project_path)?;
    let project_dir = match project_dir {
        Some(d) => d,
        None => return Ok(vec![]),
    };

    let mut conversations = Vec::new();

    let entries = std::fs::read_dir(&project_dir)
        .map_err(|e| format!("failed to read claude project dir: {}", e))?;

    for entry in entries.flatten() {
        let path = entry.path();
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "jsonl" {
            continue;
        }

        match parse_jsonl_file(&path) {
            Ok(conv) => {
                if !conv.messages.is_empty() {
                    conversations.push(conv);
                }
            }
            Err(e) => {
                log::warn!("failed to parse claude file {:?}: {}", path, e);
            }
        }
    }

    Ok(conversations)
}

fn parse_jsonl_file(path: &PathBuf) -> Result<ParsedConversation, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read file: {}", e))?;

    let mut messages = Vec::new();
    let mut model = String::new();
    let mut first_timestamp: Option<String> = None;
    let mut last_timestamp: Option<String> = None;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let entry: ClaudeJsonlEntry = match serde_json::from_str(line) {
            Ok(e) => e,
            Err(_) => continue,
        };

        if let Some(ref m) = entry.model {
            if !m.is_empty() {
                model = m.clone();
            }
        }

        let ts = entry.timestamp.clone().unwrap_or_default();
        if !ts.is_empty() {
            if first_timestamp.is_none() {
                first_timestamp = Some(ts.clone());
            }
            last_timestamp = Some(ts.clone());
        }

        let entry_type = entry.entry_type.as_deref().unwrap_or("");

        match entry_type {
            "human" | "user" => {
                if let Some(ref msg) = entry.message {
                    let content = extract_content(&msg.content);
                    if !content.is_empty() {
                        messages.push(ParsedMessage {
                            role: "user".to_string(),
                            content,
                            timestamp: ts,
                            provider: "claude".to_string(),
                        });
                    }
                }
            }
            "assistant" => {
                if let Some(ref msg) = entry.message {
                    if let Some(ref m) = msg.model {
                        if !m.is_empty() {
                            model = m.clone();
                        }
                    }
                    let content = extract_content(&msg.content);
                    if !content.is_empty() {
                        messages.push(ParsedMessage {
                            role: "assistant".to_string(),
                            content,
                            timestamp: ts,
                            provider: "claude".to_string(),
                        });
                    }
                }
            }
            "tool_result" | "tool_use" => {
                if let Some(ref msg) = entry.message {
                    let content = extract_content(&msg.content);
                    if !content.is_empty() {
                        messages.push(ParsedMessage {
                            role: "tool".to_string(),
                            content,
                            timestamp: ts,
                            provider: "claude".to_string(),
                        });
                    }
                }
            }
            _ => {
                // Try to extract from role field directly
                if let Some(ref role) = entry.role {
                    if let Some(ref msg) = entry.message {
                        let content = extract_content(&msg.content);
                        if !content.is_empty() {
                            messages.push(ParsedMessage {
                                role: role.clone(),
                                content,
                                timestamp: ts,
                                provider: "claude".to_string(),
                            });
                        }
                    }
                }
            }
        }
    }

    // Derive title from filename or first user message
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .to_string();

    let summary = messages
        .iter()
        .find(|m| m.role == "user")
        .map(|m| {
            if m.content.len() > 150 {
                format!("{}...", &m.content[..150])
            } else {
                m.content.clone()
            }
        })
        .unwrap_or_default();

    Ok(ParsedConversation {
        title,
        summary,
        model,
        tokens_used: 0,
        branch: None,
        worktree: None,
        started_at: first_timestamp,
        ended_at: last_timestamp,
        messages,
    })
}

fn extract_content(value: &Option<serde_json::Value>) -> String {
    match value {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Array(arr)) => {
            let mut parts = Vec::new();
            for item in arr {
                match item {
                    serde_json::Value::String(s) => parts.push(s.clone()),
                    serde_json::Value::Object(obj) => {
                        if let Some(serde_json::Value::String(text)) = obj.get("text") {
                            parts.push(text.clone());
                        }
                    }
                    _ => {}
                }
            }
            parts.join("\n")
        }
        Some(other) => other.to_string(),
        None => String::new(),
    }
}
