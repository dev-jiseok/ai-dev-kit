use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;

pub fn db_path() -> Result<PathBuf, String> {
    let home = dirs::home_dir().ok_or("could not determine home directory")?;
    let dir = home.join(".openusage");
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("failed to create ~/.openusage directory: {}", e))?;
    Ok(dir.join("data.db"))
}

pub fn init_db() -> Result<Connection, String> {
    let path = db_path()?;
    let conn =
        Connection::open(&path).map_err(|e| format!("failed to open database: {}", e))?;

    conn.execute_batch("PRAGMA journal_mode=WAL;")
        .map_err(|e| format!("failed to set WAL mode: {}", e))?;
    conn.execute_batch("PRAGMA foreign_keys=ON;")
        .map_err(|e| format!("failed to enable foreign keys: {}", e))?;

    run_migrations(&conn)?;
    Ok(conn)
}

fn run_migrations(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            path TEXT NOT NULL UNIQUE,
            providers TEXT DEFAULT '[]',
            created_at TEXT DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS conversations (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
            provider TEXT NOT NULL,
            title TEXT NOT NULL,
            summary TEXT DEFAULT '',
            model TEXT DEFAULT '',
            tokens_used INTEGER DEFAULT 0,
            branch TEXT,
            worktree TEXT,
            shared INTEGER DEFAULT 0,
            shared_to TEXT DEFAULT '[]',
            started_at TEXT,
            ended_at TEXT,
            created_at TEXT DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS messages (
            id TEXT PRIMARY KEY,
            conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
            role TEXT NOT NULL,
            content TEXT NOT NULL,
            provider TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            sort_order INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS skills (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
            name TEXT NOT NULL,
            source_provider TEXT NOT NULL,
            content TEXT NOT NULL,
            file_path TEXT NOT NULL,
            compatible_with TEXT DEFAULT '[]',
            synced INTEGER DEFAULT 0,
            last_synced_at TEXT,
            created_at TEXT DEFAULT (datetime('now'))
        );
        ",
    )
    .map_err(|e| format!("migration failed: {}", e))?;

    Ok(())
}

pub struct DbState {
    pub conn: Mutex<Connection>,
}
