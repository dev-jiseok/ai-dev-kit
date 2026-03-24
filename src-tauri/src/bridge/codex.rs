use super::{ParsedConversation, ParsedMessage};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize)]
struct CodexSession {
    id: Option<String>,
    model: Option<String>,
    #[allow(dead_code)]
    instructions: Option<String>,
    items: Option<Vec<CodexItem>>,
    // Some versions use different field names
    messages: Option<Vec<CodexItem>>,
}

#[derive(Debug, Deserialize)]
struct CodexItem {
    #[serde(rename = "type")]
    item_type: Option<String>,
    role: Option<String>,
    content: Option<serde_json::Value>,
    #[serde(rename = "created_at")]
    created_at: Option<f64>,
    timestamp: Option<String>,
}

/// Find Codex conversation files for a given project path.
/// Codex CLI stores sessions in ~/.codex/ directory.
fn find_codex_sessions(project_path: &str) -> Result<Vec<PathBuf>, String> {
    let home = dirs::home_dir().ok_or("no home dir")?;
    let codex_dir = home.join(".codex");

    if !codex_dir.exists() {
        return Ok(vec![]);
    }

    let mut session_files = Vec::new();

    // Look for session files - Codex may store them as JSON files
    scan_dir_for_sessions(&codex_dir, project_path, &mut session_files)?;

    Ok(session_files)
}

fn scan_dir_for_sessions(
    dir: &PathBuf,
    project_path: &str,
    results: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("failed to read codex dir: {}", e))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            // Check subdirectories (sessions might be nested)
            let _ = scan_dir_for_sessions(&path, project_path, results);
            continue;
        }

        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "json" && ext != "jsonl" {
            continue;
        }

        // Check if the session file is associated with this project
        if let Ok(content) = std::fs::read_to_string(&path) {
            if content.contains(project_path)
                || path
                    .to_string_lossy()
                    .contains(&project_path.replace('/', "-"))
            {
                results.push(path);
            }
        }
    }

    Ok(())
}

pub fn parse_conversations(project_path: &str) -> Result<Vec<ParsedConversation>, String> {
    let session_files = find_codex_sessions(project_path)?;
    let mut conversations = Vec::new();

    for file in session_files {
        match parse_session_file(&file) {
            Ok(conv) => {
                if !conv.messages.is_empty() {
                    conversations.push(conv);
                }
            }
            Err(e) => {
                log::warn!("failed to parse codex file {:?}: {}", file, e);
            }
        }
    }

    Ok(conversations)
}

fn parse_session_file(path: &PathBuf) -> Result<ParsedConversation, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read file: {}", e))?;

    // Try JSON format first (single session object)
    if let Ok(session) = serde_json::from_str::<CodexSession>(&content) {
        return parse_session(session, path);
    }

    // Try JSONL format (line-by-line)
    let mut messages = Vec::new();
    let mut model = String::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if let Ok(item) = serde_json::from_str::<CodexItem>(line) {
            if let Some(msg) = parse_item(&item, &mut model) {
                messages.push(msg);
            }
        }
    }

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

    let first_ts = messages.first().map(|m| m.timestamp.clone());
    let last_ts = messages.last().map(|m| m.timestamp.clone());

    Ok(ParsedConversation {
        title,
        summary,
        model,
        tokens_used: 0,
        branch: None,
        worktree: None,
        started_at: first_ts,
        ended_at: last_ts,
        messages,
    })
}

fn parse_session(
    session: CodexSession,
    path: &PathBuf,
) -> Result<ParsedConversation, String> {
    let model = session.model.unwrap_or_default();
    let mut messages = Vec::new();
    let mut model_ref = model.clone();

    let items = session.items.or(session.messages).unwrap_or_default();
    for item in &items {
        if let Some(msg) = parse_item(item, &mut model_ref) {
            messages.push(msg);
        }
    }

    let title = session.id.unwrap_or_else(|| {
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string()
    });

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

    let first_ts = messages.first().map(|m| m.timestamp.clone());
    let last_ts = messages.last().map(|m| m.timestamp.clone());

    Ok(ParsedConversation {
        title,
        summary,
        model,
        tokens_used: 0,
        branch: None,
        worktree: None,
        started_at: first_ts,
        ended_at: last_ts,
        messages,
    })
}

fn parse_item(item: &CodexItem, _model: &mut String) -> Option<ParsedMessage> {
    let role = item
        .role
        .as_deref()
        .or(item.item_type.as_deref())
        .unwrap_or("");

    let normalized_role = match role {
        "user" | "human" => "user",
        "assistant" | "model" => "assistant",
        "system" => "system",
        "function_call" | "tool_use" | "tool_result" | "function_call_output" => "tool",
        _ => return None,
    };

    let content = extract_content(&item.content)?;
    if content.is_empty() {
        return None;
    }

    let timestamp = item
        .timestamp
        .clone()
        .or_else(|| {
            item.created_at
                .map(|ts| format!("{:.0}", ts))
        })
        .unwrap_or_default();

    Some(ParsedMessage {
        role: normalized_role.to_string(),
        content,
        timestamp,
        provider: "codex".to_string(),
    })
}

fn extract_content(value: &Option<serde_json::Value>) -> Option<String> {
    match value {
        Some(serde_json::Value::String(s)) => {
            if s.is_empty() { None } else { Some(s.clone()) }
        }
        Some(serde_json::Value::Array(arr)) => {
            let parts: Vec<String> = arr
                .iter()
                .filter_map(|item| match item {
                    serde_json::Value::String(s) => Some(s.clone()),
                    serde_json::Value::Object(obj) => {
                        obj.get("text").and_then(|v| v.as_str()).map(|s| s.to_string())
                    }
                    _ => None,
                })
                .collect();
            if parts.is_empty() { None } else { Some(parts.join("\n")) }
        }
        Some(other) => {
            let s = other.to_string();
            if s.is_empty() || s == "null" { None } else { Some(s) }
        }
        None => None,
    }
}
