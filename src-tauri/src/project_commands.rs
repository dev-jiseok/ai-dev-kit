use crate::db::DbState;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub path: String,
    pub providers: Vec<String>,
    pub created_at: String,
}

#[tauri::command]
pub fn get_projects(db: tauri::State<'_, DbState>) -> Result<Vec<Project>, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, path, providers, created_at FROM projects ORDER BY created_at DESC")
        .map_err(|e| format!("failed to prepare query: {}", e))?;

    let rows = stmt
        .query_map([], |row| {
            let id: String = row.get(0)?;
            let name: String = row.get(1)?;
            let path: String = row.get(2)?;
            let providers_json: String = row.get(3)?;
            let created_at: String = row.get(4)?;
            Ok((id, name, path, providers_json, created_at))
        })
        .map_err(|e| format!("failed to query projects: {}", e))?;

    let mut projects = Vec::new();
    for row in rows {
        let (id, name, path, providers_json, created_at) =
            row.map_err(|e| format!("failed to read row: {}", e))?;
        let providers: Vec<String> =
            serde_json::from_str(&providers_json).unwrap_or_default();
        projects.push(Project {
            id,
            name,
            path,
            providers,
            created_at,
        });
    }

    Ok(projects)
}

#[tauri::command]
pub fn add_project(
    db: tauri::State<'_, DbState>,
    path: String,
    name: Option<String>,
) -> Result<Project, String> {
    let project_name = name.unwrap_or_else(|| {
        std::path::Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".to_string())
    });

    let id = Uuid::new_v4().to_string();
    let providers_json = "[]";

    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO projects (id, name, path, providers) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![id, project_name, path, providers_json],
    )
    .map_err(|e| format!("failed to insert project: {}", e))?;

    let created_at: String = conn
        .query_row(
            "SELECT created_at FROM projects WHERE id = ?1",
            rusqlite::params![id],
            |row| row.get(0),
        )
        .map_err(|e| format!("failed to read created_at: {}", e))?;

    Ok(Project {
        id,
        name: project_name,
        path,
        providers: vec![],
        created_at,
    })
}

#[tauri::command]
pub fn remove_project(db: tauri::State<'_, DbState>, id: String) -> Result<bool, String> {
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    let rows_affected = conn
        .execute(
            "DELETE FROM projects WHERE id = ?1",
            rusqlite::params![id],
        )
        .map_err(|e| format!("failed to delete project: {}", e))?;

    Ok(rows_affected > 0)
}
