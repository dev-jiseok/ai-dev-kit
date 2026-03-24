use crate::bridge;
use crate::db::DbState;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: String,
    pub role: String,
    pub content: String,
    pub timestamp: String,
    pub provider: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationMetadata {
    pub model: String,
    pub tokens_used: i64,
    pub started_at: String,
    pub ended_at: String,
    pub branch: Option<String>,
    pub worktree: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    pub id: String,
    pub project_id: String,
    pub provider: String,
    pub title: String,
    pub summary: String,
    pub messages: Vec<Message>,
    pub metadata: ConversationMetadata,
    pub shared: bool,
    pub shared_to: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub path: String,
    pub format: String,
}

fn row_to_conversation(
    conn: &rusqlite::Connection,
    id: String,
    project_id: String,
    provider: String,
    title: String,
    summary: String,
    model: String,
    tokens_used: i64,
    branch: Option<String>,
    worktree: Option<String>,
    shared: bool,
    shared_to_json: String,
    started_at: Option<String>,
    ended_at: Option<String>,
    created_at: String,
    include_messages: bool,
) -> Result<Conversation, String> {
    let shared_to: Vec<String> = serde_json::from_str(&shared_to_json).unwrap_or_default();

    let messages = if include_messages {
        let mut stmt = conn
            .prepare(
                "SELECT id, role, content, provider, timestamp FROM messages \
                 WHERE conversation_id = ?1 ORDER BY sort_order ASC",
            )
            .map_err(|e| format!("failed to prepare messages query: {}", e))?;

        let rows = stmt
            .query_map(rusqlite::params![id], |row| {
                Ok(Message {
                    id: row.get(0)?,
                    role: row.get(1)?,
                    content: row.get(2)?,
                    provider: row.get(3)?,
                    timestamp: row.get(4)?,
                })
            })
            .map_err(|e| format!("failed to query messages: {}", e))?;

        let mut msgs = Vec::new();
        for row in rows {
            msgs.push(row.map_err(|e| format!("failed to read message: {}", e))?);
        }
        msgs
    } else {
        vec![]
    };

    Ok(Conversation {
        id,
        project_id,
        provider,
        title,
        summary,
        messages,
        metadata: ConversationMetadata {
            model,
            tokens_used,
            started_at: started_at.unwrap_or_default(),
            ended_at: ended_at.unwrap_or_default(),
            branch,
            worktree,
        },
        shared,
        shared_to,
        created_at,
    })
}

#[tauri::command]
pub fn get_conversations(
    db: tauri::State<'_, DbState>,
    project_id: String,
) -> Result<Vec<Conversation>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, provider, title, summary, model, tokens_used, \
             branch, worktree, shared, shared_to, started_at, ended_at, created_at \
             FROM conversations WHERE project_id = ?1 ORDER BY created_at DESC",
        )
        .map_err(|e| format!("failed to prepare query: {}", e))?;

    let rows = stmt
        .query_map(rusqlite::params![project_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, i64>(6)?,
                row.get::<_, Option<String>>(7)?,
                row.get::<_, Option<String>>(8)?,
                row.get::<_, bool>(9)?,
                row.get::<_, String>(10)?,
                row.get::<_, Option<String>>(11)?,
                row.get::<_, Option<String>>(12)?,
                row.get::<_, String>(13)?,
            ))
        })
        .map_err(|e| format!("failed to query conversations: {}", e))?;

    let mut conversations = Vec::new();
    for row in rows {
        let (
            id,
            proj_id,
            provider,
            title,
            summary,
            model,
            tokens_used,
            branch,
            worktree,
            shared,
            shared_to_json,
            started_at,
            ended_at,
            created_at,
        ) = row.map_err(|e| format!("failed to read row: {}", e))?;

        conversations.push(row_to_conversation(
            &conn,
            id,
            proj_id,
            provider,
            title,
            summary,
            model,
            tokens_used,
            branch,
            worktree,
            shared,
            shared_to_json,
            started_at,
            ended_at,
            created_at,
            false,
        )?);
    }

    Ok(conversations)
}

#[tauri::command]
pub fn get_conversation_detail(
    db: tauri::State<'_, DbState>,
    conversation_id: String,
) -> Result<Conversation, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let row = conn
        .query_row(
            "SELECT id, project_id, provider, title, summary, model, tokens_used, \
             branch, worktree, shared, shared_to, started_at, ended_at, created_at \
             FROM conversations WHERE id = ?1",
            rusqlite::params![conversation_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                    row.get::<_, bool>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, Option<String>>(11)?,
                    row.get::<_, Option<String>>(12)?,
                    row.get::<_, String>(13)?,
                ))
            },
        )
        .map_err(|e| format!("conversation not found: {}", e))?;

    let (
        id,
        project_id,
        provider,
        title,
        summary,
        model,
        tokens_used,
        branch,
        worktree,
        shared,
        shared_to_json,
        started_at,
        ended_at,
        created_at,
    ) = row;

    row_to_conversation(
        &conn,
        id,
        project_id,
        provider,
        title,
        summary,
        model,
        tokens_used,
        branch,
        worktree,
        shared,
        shared_to_json,
        started_at,
        ended_at,
        created_at,
        true,
    )
}

#[tauri::command]
pub fn delete_conversation(
    db: tauri::State<'_, DbState>,
    conversation_id: String,
) -> Result<bool, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let rows = conn
        .execute(
            "DELETE FROM conversations WHERE id = ?1",
            rusqlite::params![conversation_id],
        )
        .map_err(|e| format!("failed to delete conversation: {}", e))?;
    Ok(rows > 0)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateConversationPayload {
    pub title: Option<String>,
    pub summary: Option<String>,
    pub shared: Option<bool>,
    pub shared_to: Option<Vec<String>>,
}

#[tauri::command]
pub fn update_conversation(
    db: tauri::State<'_, DbState>,
    conversation_id: String,
    updates: UpdateConversationPayload,
) -> Result<bool, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let mut set_clauses = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(ref title) = updates.title {
        set_clauses.push("title = ?");
        params.push(Box::new(title.clone()));
    }
    if let Some(ref summary) = updates.summary {
        set_clauses.push("summary = ?");
        params.push(Box::new(summary.clone()));
    }
    if let Some(shared) = updates.shared {
        set_clauses.push("shared = ?");
        params.push(Box::new(shared));
    }
    if let Some(ref shared_to) = updates.shared_to {
        set_clauses.push("shared_to = ?");
        params.push(Box::new(serde_json::to_string(shared_to).unwrap_or_default()));
    }

    if set_clauses.is_empty() {
        return Ok(false);
    }

    let placeholders: Vec<String> = set_clauses
        .iter()
        .enumerate()
        .map(|(i, clause)| clause.replace("?", &format!("?{}", i + 1)))
        .collect();
    let sql = format!(
        "UPDATE conversations SET {} WHERE id = ?{}",
        placeholders.join(", "),
        params.len() + 1
    );
    params.push(Box::new(conversation_id));

    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let rows = conn
        .execute(&sql, param_refs.as_slice())
        .map_err(|e| format!("failed to update conversation: {}", e))?;

    Ok(rows > 0)
}

#[tauri::command]
pub fn import_conversation(
    db: tauri::State<'_, DbState>,
    project_id: String,
    provider: String,
) -> Result<Conversation, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let project_path: String = conn
        .query_row(
            "SELECT path FROM projects WHERE id = ?1",
            rusqlite::params![project_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("project not found: {}", e))?;

    let parsed = match provider.as_str() {
        "claude" => bridge::claude::parse_conversations(&project_path)?,
        "codex" => bridge::codex::parse_conversations(&project_path)?,
        _ => return Err(format!("unsupported provider: {}", provider)),
    };

    if parsed.is_empty() {
        return Err(format!("no conversations found for provider '{}'", provider));
    }

    let mut last_conversation = None;

    for conv in parsed {
        let conv_id = Uuid::new_v4().to_string();
        let shared_to_json = "[]";

        conn.execute(
            "INSERT INTO conversations (id, project_id, provider, title, summary, model, \
             tokens_used, branch, worktree, shared, shared_to, started_at, ended_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11, ?12)",
            rusqlite::params![
                conv_id,
                project_id,
                provider,
                conv.title,
                conv.summary,
                conv.model,
                conv.tokens_used,
                conv.branch,
                conv.worktree,
                shared_to_json,
                conv.started_at,
                conv.ended_at,
            ],
        )
        .map_err(|e| format!("failed to insert conversation: {}", e))?;

        for (i, msg) in conv.messages.iter().enumerate() {
            let msg_id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO messages (id, conversation_id, role, content, provider, timestamp, sort_order) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    msg_id,
                    conv_id,
                    msg.role,
                    msg.content,
                    msg.provider,
                    msg.timestamp,
                    i as i64,
                ],
            )
            .map_err(|e| format!("failed to insert message: {}", e))?;
        }

        let created_at: String = conn
            .query_row(
                "SELECT created_at FROM conversations WHERE id = ?1",
                rusqlite::params![conv_id],
                |row| row.get(0),
            )
            .map_err(|e| format!("failed to read created_at: {}", e))?;

        let messages: Vec<Message> = conv
            .messages
            .into_iter()
            .map(|m| Message {
                id: String::new(),
                role: m.role,
                content: m.content,
                timestamp: m.timestamp,
                provider: m.provider,
            })
            .collect();

        last_conversation = Some(Conversation {
            id: conv_id,
            project_id: project_id.clone(),
            provider: provider.clone(),
            title: conv.title,
            summary: conv.summary,
            messages,
            metadata: ConversationMetadata {
                model: conv.model,
                tokens_used: conv.tokens_used,
                started_at: conv.started_at.unwrap_or_default(),
                ended_at: conv.ended_at.unwrap_or_default(),
                branch: conv.branch,
                worktree: conv.worktree,
            },
            shared: false,
            shared_to: vec![],
            created_at,
        });
    }

    last_conversation.ok_or_else(|| "no conversations imported".to_string())
}

#[tauri::command]
pub fn export_conversation(
    db: tauri::State<'_, DbState>,
    conversation_id: String,
    target: String,
) -> Result<ExportResult, String> {
    let conv = get_conversation_detail_inner(db, &conversation_id)?;
    let output = bridge::converter::convert(&conv, &target)?;
    let home = dirs::home_dir().ok_or("no home dir")?;
    let export_dir = home.join(".openusage").join("exports");
    std::fs::create_dir_all(&export_dir)
        .map_err(|e| format!("failed to create export dir: {}", e))?;

    let extension = match target.as_str() {
        "markdown" | "md" => "md",
        "claude" => "jsonl",
        "codex" => "json",
        _ => "txt",
    };
    let filename = format!("{}_{}.{}", conv.provider, &conv.id[..8], extension);
    let path = export_dir.join(&filename);
    std::fs::write(&path, &output)
        .map_err(|e| format!("failed to write export: {}", e))?;

    Ok(ExportResult {
        path: path.to_string_lossy().to_string(),
        format: target,
    })
}

#[tauri::command]
pub fn share_conversation(
    db: tauri::State<'_, DbState>,
    conversation_id: String,
    targets: Vec<String>,
) -> Result<bool, String> {
    let conv = get_conversation_detail_inner(db.clone(), &conversation_id)?;

    let project_path: String = {
        let conn = db.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT path FROM projects WHERE id = ?1",
            rusqlite::params![conv.project_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("project not found: {}", e))?
    };

    let summary = generate_summary(&conv);

    for target in &targets {
        let content = bridge::converter::convert(&conv, target)?;
        bridge::converter::write_to_provider_location(
            target,
            &project_path,
            &conv.title,
            &content,
            &summary,
        )?;
    }

    // Update shared state in DB
    {
        let conn = db.conn.lock().map_err(|e| e.to_string())?;
        let shared_to_json = serde_json::to_string(&targets).unwrap_or_default();
        conn.execute(
            "UPDATE conversations SET shared = 1, shared_to = ?1 WHERE id = ?2",
            rusqlite::params![shared_to_json, conversation_id],
        )
        .map_err(|e| format!("failed to update shared state: {}", e))?;
    }

    Ok(true)
}

fn get_conversation_detail_inner(
    db: tauri::State<'_, DbState>,
    conversation_id: &str,
) -> Result<Conversation, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let row = conn
        .query_row(
            "SELECT id, project_id, provider, title, summary, model, tokens_used, \
             branch, worktree, shared, shared_to, started_at, ended_at, created_at \
             FROM conversations WHERE id = ?1",
            rusqlite::params![conversation_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                    row.get::<_, bool>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, Option<String>>(11)?,
                    row.get::<_, Option<String>>(12)?,
                    row.get::<_, String>(13)?,
                ))
            },
        )
        .map_err(|e| format!("conversation not found: {}", e))?;

    let (
        id,
        project_id,
        provider,
        title,
        summary,
        model,
        tokens_used,
        branch,
        worktree,
        shared,
        shared_to_json,
        started_at,
        ended_at,
        created_at,
    ) = row;

    row_to_conversation(
        &conn,
        id,
        project_id,
        provider,
        title,
        summary,
        model,
        tokens_used,
        branch,
        worktree,
        shared,
        shared_to_json,
        started_at,
        ended_at,
        created_at,
        true,
    )
}

fn generate_summary(conv: &Conversation) -> String {
    let msg_count = conv.messages.len();
    let user_msgs: Vec<&Message> = conv
        .messages
        .iter()
        .filter(|m| m.role == "user")
        .collect();

    let first_user = user_msgs
        .first()
        .map(|m| {
            if m.content.len() > 200 {
                format!("{}...", &m.content[..200])
            } else {
                m.content.clone()
            }
        })
        .unwrap_or_default();

    format!(
        "Conversation '{}' ({} provider, {} messages). First request: {}",
        conv.title, conv.provider, msg_count, first_user
    )
}
