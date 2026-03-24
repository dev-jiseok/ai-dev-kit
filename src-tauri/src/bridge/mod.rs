pub mod claude;
pub mod codex;
pub mod converter;

/// Common parsed conversation before DB insertion.
#[derive(Debug, Clone)]
pub struct ParsedConversation {
    pub title: String,
    pub summary: String,
    pub model: String,
    pub tokens_used: i64,
    pub branch: Option<String>,
    pub worktree: Option<String>,
    pub started_at: Option<String>,
    pub ended_at: Option<String>,
    pub messages: Vec<ParsedMessage>,
}

#[derive(Debug, Clone)]
pub struct ParsedMessage {
    pub role: String,
    pub content: String,
    pub timestamp: String,
    pub provider: String,
}
