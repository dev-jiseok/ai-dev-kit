import { invoke } from "@tauri-apps/api/core"
import type { Project } from "@/stores/project-store"

export async function fetchProjects(): Promise<Project[]> {
  return invoke<Project[]>("get_projects")
}

export async function addProject(path: string, name?: string): Promise<Project> {
  return invoke<Project>("add_project", { path, name })
}

export async function removeProject(id: string): Promise<boolean> {
  return invoke<boolean>("remove_project", { id })
}
