/**
 * Project API -- mock implementation until backend Phase 1 is ready.
 *
 * When backend is done, replace mock bodies with:
 *   import { invoke } from "@tauri-apps/api/core"
 *   invoke<Project[]>("get_projects")
 */

import type { Project } from "@/stores/project-store"

let mockIdCounter = 0
function nextId(): string {
  mockIdCounter += 1
  return `mock-project-${mockIdCounter}`
}

// --- Mock store (in-memory) ---
let mockProjects: Project[] = []

export async function fetchProjects(): Promise<Project[]> {
  // TODO: return invoke<Project[]>("get_projects")
  return mockProjects
}

export async function addProject(path: string, name?: string): Promise<Project> {
  // TODO: return invoke<Project>("add_project", { path, name })
  const project: Project = {
    id: nextId(),
    name: name ?? path.split("/").filter(Boolean).pop() ?? "Untitled",
    path,
    created_at: new Date().toISOString(),
    providers: [],
  }
  mockProjects = [...mockProjects, project]
  return project
}

export async function removeProject(id: string): Promise<boolean> {
  // TODO: return invoke<boolean>("remove_project", { id })
  mockProjects = mockProjects.filter((p) => p.id !== id)
  return true
}
