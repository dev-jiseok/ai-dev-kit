import { invoke } from "@tauri-apps/api/core"

export interface Skill {
  id: string
  project_id: string
  name: string
  source_provider: string
  content: string
  file_path: string
  compatible_with: string[]
  synced: boolean
  last_synced_at?: string
}

export async function fetchSkills(projectId: string): Promise<Skill[]> {
  return invoke<Skill[]>("get_skills", { project_id: projectId })
}

export async function importSkills(projectId: string, provider: string): Promise<Skill[]> {
  return invoke<Skill[]>("import_skills", { project_id: projectId, provider })
}

export async function syncSkill(skillId: string, target: string): Promise<boolean> {
  return invoke<boolean>("sync_skill", { skill_id: skillId, target })
}
