use crate::db::DbState;
use serde::Serialize;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skill {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub source_provider: String,
    pub content: String,
    pub file_path: String,
    pub compatible_with: Vec<String>,
    pub synced: bool,
    pub last_synced_at: Option<String>,
}

struct ScannedSkill {
    name: String,
    source_provider: String,
    content: String,
    file_path: String,
    compatible_with: Vec<String>,
}

// ── Skill file detection rules ──────────────────────────────────────────

struct SkillPattern {
    provider: &'static str,
    paths: &'static [&'static str],
    globs: &'static [&'static str],
    compatible: &'static [&'static str],
}

const SKILL_PATTERNS: &[SkillPattern] = &[
    SkillPattern {
        provider: "claude",
        paths: &["CLAUDE.md"],
        globs: &[".claude/agents"],
        compatible: &["claude", "codex", "cursor"],
    },
    SkillPattern {
        provider: "codex",
        paths: &["AGENTS.md"],
        globs: &[".codex/agents"],
        compatible: &["codex", "claude", "cursor"],
    },
    SkillPattern {
        provider: "cursor",
        paths: &[".cursorrules"],
        globs: &[],
        compatible: &["cursor", "claude", "codex"],
    },
    SkillPattern {
        provider: "copilot",
        paths: &[".github/copilot-instructions.md"],
        globs: &[],
        compatible: &["copilot", "claude", "codex"],
    },
];

fn scan_skills(project_path: &str, provider_filter: Option<&str>) -> Result<Vec<ScannedSkill>, String> {
    let root = Path::new(project_path);
    if !root.exists() {
        return Err(format!("project path does not exist: {}", project_path));
    }

    let mut results = Vec::new();

    for pattern in SKILL_PATTERNS {
        if let Some(filter) = provider_filter {
            if pattern.provider != filter {
                continue;
            }
        }

        // Check fixed paths
        for rel_path in pattern.paths {
            let full = root.join(rel_path);
            if full.exists() && full.is_file() {
                if let Ok(content) = std::fs::read_to_string(&full) {
                    let name = Path::new(rel_path)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    results.push(ScannedSkill {
                        name,
                        source_provider: pattern.provider.to_string(),
                        content,
                        file_path: full.to_string_lossy().to_string(),
                        compatible_with: pattern.compatible.iter().map(|s| s.to_string()).collect(),
                    });
                }
            }
        }

        // Check glob directories for *.md files
        for glob_dir in pattern.globs {
            let dir = root.join(glob_dir);
            if dir.exists() && dir.is_dir() {
                scan_md_files(&dir, pattern.provider, pattern.compatible, &mut results);
            }
        }
    }

    Ok(results)
}

fn scan_md_files(
    dir: &PathBuf,
    provider: &str,
    compatible: &[&str],
    results: &mut Vec<ScannedSkill>,
) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "md" {
            continue;
        }
        if let Ok(content) = std::fs::read_to_string(&path) {
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            results.push(ScannedSkill {
                name,
                source_provider: provider.to_string(),
                content,
                file_path: path.to_string_lossy().to_string(),
                compatible_with: compatible.iter().map(|s| s.to_string()).collect(),
            });
        }
    }
}

// ── Tauri commands ──────────────────────────────────────────────────────

#[tauri::command]
pub fn get_skills(
    db: tauri::State<'_, DbState>,
    project_id: String,
) -> Result<Vec<Skill>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, name, source_provider, content, file_path, \
             compatible_with, synced, last_synced_at \
             FROM skills WHERE project_id = ?1 ORDER BY name ASC",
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
                row.get::<_, String>(6)?,
                row.get::<_, bool>(7)?,
                row.get::<_, Option<String>>(8)?,
            ))
        })
        .map_err(|e| format!("failed to query skills: {}", e))?;

    let mut skills = Vec::new();
    for row in rows {
        let (id, project_id, name, source_provider, content, file_path, compat_json, synced, last_synced_at) =
            row.map_err(|e| format!("failed to read row: {}", e))?;
        let compatible_with: Vec<String> = serde_json::from_str(&compat_json).unwrap_or_default();
        skills.push(Skill {
            id,
            project_id,
            name,
            source_provider,
            content,
            file_path,
            compatible_with,
            synced,
            last_synced_at,
        });
    }

    Ok(skills)
}

#[tauri::command]
pub fn import_skills(
    db: tauri::State<'_, DbState>,
    project_id: String,
    provider: String,
) -> Result<Vec<Skill>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let project_path: String = conn
        .query_row(
            "SELECT path FROM projects WHERE id = ?1",
            rusqlite::params![project_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("project not found: {}", e))?;

    let scanned = scan_skills(&project_path, Some(&provider))?;
    let mut imported = Vec::new();

    for skill in scanned {
        // Skip if already imported (same file_path + project)
        let exists: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM skills WHERE project_id = ?1 AND file_path = ?2",
                rusqlite::params![project_id, skill.file_path],
                |row| row.get(0),
            )
            .unwrap_or(false);

        if exists {
            continue;
        }

        let id = Uuid::new_v4().to_string();
        let compat_json = serde_json::to_string(&skill.compatible_with).unwrap_or_default();

        conn.execute(
            "INSERT INTO skills (id, project_id, name, source_provider, content, file_path, compatible_with) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                id,
                project_id,
                skill.name,
                skill.source_provider,
                skill.content,
                skill.file_path,
                compat_json,
            ],
        )
        .map_err(|e| format!("failed to insert skill: {}", e))?;

        let created_at: String = conn
            .query_row(
                "SELECT created_at FROM skills WHERE id = ?1",
                rusqlite::params![id],
                |row| row.get(0),
            )
            .unwrap_or_default();

        let _ = created_at; // created_at not in Skill struct per API contract

        imported.push(Skill {
            id,
            project_id: project_id.clone(),
            name: skill.name,
            source_provider: skill.source_provider,
            content: skill.content,
            file_path: skill.file_path,
            compatible_with: skill.compatible_with,
            synced: false,
            last_synced_at: None,
        });
    }

    Ok(imported)
}

#[tauri::command]
pub fn sync_skill(
    db: tauri::State<'_, DbState>,
    skill_id: String,
    target: String,
) -> Result<bool, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;

    let (content, source_provider, _file_path, project_id): (String, String, String, String) = conn
        .query_row(
            "SELECT content, source_provider, file_path, project_id FROM skills WHERE id = ?1",
            rusqlite::params![skill_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .map_err(|e| format!("skill not found: {}", e))?;

    let project_path: String = conn
        .query_row(
            "SELECT path FROM projects WHERE id = ?1",
            rusqlite::params![project_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("project not found: {}", e))?;

    let converted = convert_skill(&content, &source_provider, &target)?;
    let target_path = write_skill_file(&project_path, &target, &converted)?;

    let now = chrono_now();
    conn.execute(
        "UPDATE skills SET synced = 1, last_synced_at = ?1 WHERE id = ?2",
        rusqlite::params![now, skill_id],
    )
    .map_err(|e| format!("failed to update sync status: {}", e))?;

    log::info!(
        "synced skill {} from {} to {} at {}",
        skill_id,
        source_provider,
        target,
        target_path
    );

    Ok(true)
}

// ── Skill conversion ────────────────────────────────────────────────────

fn convert_skill(content: &str, source: &str, target: &str) -> Result<String, String> {
    if source == target {
        return Ok(content.to_string());
    }

    match (source, target) {
        ("claude", "codex") => Ok(claude_to_codex(content)),
        ("codex", "claude") => Ok(codex_to_claude(content)),
        (_, "cursor") => Ok(to_cursorrules(content, source)),
        ("cursor", "claude") => Ok(cursorrules_to_claude(content)),
        ("cursor", "codex") => Ok(cursorrules_to_codex(content)),
        _ => Ok(generic_convert(content, source, target)),
    }
}

fn claude_to_codex(content: &str) -> String {
    let mut output = String::new();
    output.push_str("# AGENTS.md\n");
    output.push_str("# Converted from CLAUDE.md by OpenUsage\n\n");

    for line in content.lines() {
        // Convert Claude-specific directives
        if line.starts_with("# ") && !line.contains("CLAUDE") {
            output.push_str(line);
            output.push('\n');
        } else if line.contains("CLAUDE.md") {
            output.push_str(&line.replace("CLAUDE.md", "AGENTS.md"));
            output.push('\n');
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }

    output
}

fn codex_to_claude(content: &str) -> String {
    let mut output = String::new();
    output.push_str("# CLAUDE.md\n");
    output.push_str("# Converted from AGENTS.md by OpenUsage\n\n");

    for line in content.lines() {
        if line.contains("AGENTS.md") {
            output.push_str(&line.replace("AGENTS.md", "CLAUDE.md"));
            output.push('\n');
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }

    output
}

fn to_cursorrules(content: &str, source: &str) -> String {
    let mut output = String::new();
    output.push_str(&format!(
        "// .cursorrules - Converted from {} by OpenUsage\n\n",
        match source {
            "claude" => "CLAUDE.md",
            "codex" => "AGENTS.md",
            "copilot" => "copilot-instructions.md",
            _ => "skill file",
        }
    ));

    // Strip markdown headers and convert to plain instruction style
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            // Convert headers to comment-style sections
            output.push_str(&format!("// {}\n", &trimmed[2..]));
        } else if trimmed.starts_with("## ") {
            output.push_str(&format!("// {}\n", &trimmed[3..]));
        } else if trimmed.starts_with("### ") {
            output.push_str(&format!("// {}\n", &trimmed[4..]));
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }

    output
}

fn cursorrules_to_claude(content: &str) -> String {
    let mut output = String::from("# CLAUDE.md\n# Converted from .cursorrules by OpenUsage\n\n");

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("// ") {
            // Convert comments back to markdown headers
            output.push_str(&format!("## {}\n", &trimmed[3..]));
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }

    output
}

fn cursorrules_to_codex(content: &str) -> String {
    let mut output = String::from("# AGENTS.md\n# Converted from .cursorrules by OpenUsage\n\n");

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("// ") {
            output.push_str(&format!("## {}\n", &trimmed[3..]));
        } else {
            output.push_str(line);
            output.push('\n');
        }
    }

    output
}

fn generic_convert(content: &str, source: &str, target: &str) -> String {
    format!(
        "# Converted from {} ({}) by OpenUsage\n\n{}",
        source, target, content
    )
}

fn write_skill_file(project_path: &str, target: &str, content: &str) -> Result<String, String> {
    let root = Path::new(project_path);

    let target_path = match target {
        "claude" => {
            let path = root.join("CLAUDE.md");
            path
        }
        "codex" => {
            let path = root.join("AGENTS.md");
            path
        }
        "cursor" => {
            let path = root.join(".cursorrules");
            path
        }
        "copilot" => {
            let dir = root.join(".github");
            std::fs::create_dir_all(&dir)
                .map_err(|e| format!("failed to create .github dir: {}", e))?;
            dir.join("copilot-instructions.md")
        }
        _ => return Err(format!("unsupported sync target: {}", target)),
    };

    std::fs::write(&target_path, content)
        .map_err(|e| format!("failed to write skill file: {}", e))?;

    Ok(target_path.to_string_lossy().to_string())
}

fn chrono_now() -> String {
    let now = time::OffsetDateTime::now_utc();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        now.year(),
        now.month() as u8,
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    )
}
