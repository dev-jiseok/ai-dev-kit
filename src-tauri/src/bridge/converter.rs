use crate::conversation_commands::Conversation;
use std::path::Path;

/// Convert a conversation to the specified target format.
pub fn convert(conv: &Conversation, target: &str) -> Result<String, String> {
    match target {
        "claude" => to_claude_format(conv),
        "codex" => to_codex_format(conv),
        "markdown" | "md" => to_markdown(conv),
        _ => Err(format!("unsupported export target: {}", target)),
    }
}

/// Convert to Claude JSONL format.
fn to_claude_format(conv: &Conversation) -> Result<String, String> {
    let mut lines = Vec::new();

    // Session header
    let header = serde_json::json!({
        "type": "session",
        "model": conv.metadata.model,
        "timestamp": conv.metadata.started_at,
    });
    lines.push(serde_json::to_string(&header).unwrap_or_default());

    for msg in &conv.messages {
        let entry_type = match msg.role.as_str() {
            "user" => "human",
            "assistant" => "assistant",
            "tool" => "tool_result",
            "system" => "system",
            _ => "human",
        };

        let entry = serde_json::json!({
            "type": entry_type,
            "message": {
                "role": msg.role,
                "content": msg.content,
            },
            "timestamp": msg.timestamp,
        });
        lines.push(serde_json::to_string(&entry).unwrap_or_default());
    }

    Ok(lines.join("\n"))
}

/// Convert to Codex JSON format.
fn to_codex_format(conv: &Conversation) -> Result<String, String> {
    let items: Vec<serde_json::Value> = conv
        .messages
        .iter()
        .map(|msg| {
            serde_json::json!({
                "role": msg.role,
                "content": msg.content,
                "timestamp": msg.timestamp,
            })
        })
        .collect();

    let session = serde_json::json!({
        "id": conv.id,
        "model": conv.metadata.model,
        "items": items,
    });

    serde_json::to_string_pretty(&session)
        .map_err(|e| format!("failed to serialize codex format: {}", e))
}

/// Convert to readable Markdown.
fn to_markdown(conv: &Conversation) -> Result<String, String> {
    let mut md = String::new();

    md.push_str(&format!("# {}\n\n", conv.title));
    md.push_str(&format!(
        "**Provider:** {} | **Model:** {} | **Messages:** {}\n\n",
        conv.provider,
        conv.metadata.model,
        conv.messages.len()
    ));

    if !conv.summary.is_empty() {
        md.push_str(&format!("> {}\n\n", conv.summary));
    }

    md.push_str("---\n\n");

    for msg in &conv.messages {
        let role_label = match msg.role.as_str() {
            "user" => "User",
            "assistant" => "Assistant",
            "system" => "System",
            "tool" => "Tool",
            _ => &msg.role,
        };

        md.push_str(&format!("### {}\n", role_label));
        if !msg.timestamp.is_empty() {
            md.push_str(&format!("*{}*\n\n", msg.timestamp));
        }
        md.push_str(&msg.content);
        md.push_str("\n\n---\n\n");
    }

    Ok(md)
}

/// Write exported content to the provider's expected location for sharing.
pub fn write_to_provider_location(
    target: &str,
    project_path: &str,
    title: &str,
    content: &str,
    summary: &str,
) -> Result<(), String> {
    match target {
        "claude" => write_for_claude(project_path, title, content, summary),
        "codex" => write_for_codex(project_path, title, content, summary),
        _ => {
            // Generic: write markdown to project root
            let filename = sanitize_filename(title);
            let path = Path::new(project_path).join(format!(".shared-context-{}.md", filename));
            std::fs::write(&path, content)
                .map_err(|e| format!("failed to write shared context: {}", e))?;
            Ok(())
        }
    }
}

/// Write context file to .claude/ directory so Claude Code can pick it up.
fn write_for_claude(
    project_path: &str,
    title: &str,
    _content: &str,
    summary: &str,
) -> Result<(), String> {
    let claude_dir = Path::new(project_path).join(".claude");
    std::fs::create_dir_all(&claude_dir)
        .map_err(|e| format!("failed to create .claude dir: {}", e))?;

    let filename = sanitize_filename(title);
    let context_path = claude_dir.join(format!("shared-context-{}.md", filename));

    let context_content = format!(
        "# Shared Context: {}\n\n\
         > This context was shared from another AI provider via OpenUsage.\n\n\
         ## Summary\n\n{}\n",
        title, summary
    );

    std::fs::write(&context_path, context_content)
        .map_err(|e| format!("failed to write claude context: {}", e))?;

    Ok(())
}

/// Write context file to project root for Codex to pick up.
fn write_for_codex(
    project_path: &str,
    title: &str,
    _content: &str,
    summary: &str,
) -> Result<(), String> {
    let codex_dir = Path::new(project_path).join(".codex");
    std::fs::create_dir_all(&codex_dir)
        .map_err(|e| format!("failed to create .codex dir: {}", e))?;

    let filename = sanitize_filename(title);
    let context_path = codex_dir.join(format!("shared-context-{}.md", filename));

    let context_content = format!(
        "# Shared Context: {}\n\n\
         > This context was shared from another AI provider via OpenUsage.\n\n\
         ## Summary\n\n{}\n",
        title, summary
    );

    std::fs::write(&context_path, context_content)
        .map_err(|e| format!("failed to write codex context: {}", e))?;

    Ok(())
}

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect::<String>()
        .to_lowercase()
}
