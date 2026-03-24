use crate::db::DbState;
use crate::plugin_engine::runtime::{self, MetricLine, PluginOutput};
use crate::AppState;
use serde::Serialize;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStatus {
    pub provider: String,
    pub session_remaining: f64,
    pub weekly_remaining: f64,
    pub is_available: bool,
    pub reset_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SwitchSuggestion {
    pub recommended_provider: String,
    pub reason: String,
    pub conversation_ready: bool,
    pub action: String,
}

#[tauri::command]
pub fn get_usage_status(
    state: tauri::State<'_, Mutex<AppState>>,
) -> Result<Vec<UsageStatus>, String> {
    let (plugins, app_data_dir, app_version) = {
        let locked = state.lock().map_err(|e| e.to_string())?;
        (
            locked.plugins.clone(),
            locked.app_data_dir.clone(),
            locked.app_version.clone(),
        )
    };

    let mut statuses = Vec::new();

    for plugin in &plugins {
        let output = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            runtime::run_probe(plugin, &app_data_dir, &app_version)
        }));

        let output = match output {
            Ok(o) => o,
            Err(_) => {
                log::warn!("probe panicked for plugin {}", plugin.manifest.id);
                continue;
            }
        };

        if let Some(status) = extract_usage_status(&output) {
            statuses.push(status);
        }
    }

    Ok(statuses)
}

fn extract_usage_status(output: &PluginOutput) -> Option<UsageStatus> {
    let mut session_remaining: f64 = 100.0;
    let mut weekly_remaining: f64 = 100.0;
    let mut reset_at = String::new();
    let mut has_progress = false;
    let mut has_error = false;

    for line in &output.lines {
        match line {
            MetricLine::Progress {
                label,
                used,
                limit,
                resets_at,
                ..
            } => {
                has_progress = true;
                let remaining_pct = if *limit > 0.0 {
                    ((limit - used) / limit * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };

                let label_lower = label.to_lowercase();
                if label_lower.contains("session") || label_lower.contains("daily") {
                    session_remaining = remaining_pct;
                    if let Some(ra) = resets_at {
                        reset_at = ra.clone();
                    }
                } else if label_lower.contains("week") || label_lower.contains("month") {
                    weekly_remaining = remaining_pct;
                    if reset_at.is_empty() {
                        if let Some(ra) = resets_at {
                            reset_at = ra.clone();
                        }
                    }
                } else {
                    // Generic progress line - use as session by default
                    if session_remaining == 100.0 {
                        session_remaining = remaining_pct;
                    }
                    if let Some(ra) = resets_at {
                        if reset_at.is_empty() {
                            reset_at = ra.clone();
                        }
                    }
                }
            }
            MetricLine::Badge { label, .. } if label == "Error" => {
                has_error = true;
            }
            _ => {}
        }
    }

    if !has_progress {
        return None;
    }

    let is_available = !has_error && session_remaining > 0.0;

    Some(UsageStatus {
        provider: output.provider_id.clone(),
        session_remaining,
        weekly_remaining,
        is_available,
        reset_at,
    })
}

#[tauri::command]
pub fn suggest_switch(
    state: tauri::State<'_, Mutex<AppState>>,
    db: tauri::State<'_, DbState>,
    current_provider: String,
) -> Result<SwitchSuggestion, String> {
    let statuses = get_usage_status(state)?;

    let current_status = statuses
        .iter()
        .find(|s| s.provider == current_provider);

    // If current provider still has plenty of capacity, suggest waiting
    if let Some(current) = current_status {
        if current.is_available && current.session_remaining > 20.0 {
            return Ok(SwitchSuggestion {
                recommended_provider: current_provider,
                reason: format!(
                    "Current provider still has {:.0}% session remaining",
                    current.session_remaining
                ),
                conversation_ready: false,
                action: "wait".to_string(),
            });
        }
    }

    // Get conversation frequency per provider for ranking
    let provider_frequency = get_provider_frequency(&db);

    // Score alternatives: remaining tokens (weight 3) > frequency (weight 1)
    let mut candidates: Vec<(&UsageStatus, f64)> = statuses
        .iter()
        .filter(|s| s.provider != current_provider && s.is_available)
        .map(|s| {
            let token_score = (s.session_remaining * 0.7 + s.weekly_remaining * 0.3) * 3.0;
            let freq_score = provider_frequency
                .iter()
                .find(|(p, _)| p == &s.provider)
                .map(|(_, count)| *count as f64)
                .unwrap_or(0.0);
            let total = token_score + freq_score;
            (s, total)
        })
        .collect();

    candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    match candidates.first() {
        Some((best, _)) => {
            let has_conversations = provider_frequency
                .iter()
                .any(|(p, count)| p == &best.provider && *count > 0);

            Ok(SwitchSuggestion {
                recommended_provider: best.provider.clone(),
                reason: format!(
                    "{} has {:.0}% session remaining (current provider low)",
                    best.provider, best.session_remaining
                ),
                conversation_ready: has_conversations,
                action: if best.session_remaining > 50.0 {
                    "auto_switch".to_string()
                } else {
                    "manual_switch".to_string()
                },
            })
        }
        None => Ok(SwitchSuggestion {
            recommended_provider: current_provider,
            reason: "No alternative providers available".to_string(),
            conversation_ready: false,
            action: "wait".to_string(),
        }),
    }
}

fn get_provider_frequency(db: &tauri::State<'_, DbState>) -> Vec<(String, i64)> {
    let conn = match db.conn.lock() {
        Ok(c) => c,
        Err(_) => return vec![],
    };

    let mut stmt = match conn.prepare(
        "SELECT provider, COUNT(*) as cnt FROM conversations GROUP BY provider ORDER BY cnt DESC",
    ) {
        Ok(s) => s,
        Err(_) => return vec![],
    };

    let rows = match stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    }) {
        Ok(r) => r,
        Err(_) => return vec![],
    };

    rows.flatten().collect()
}
