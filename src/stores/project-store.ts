import { create } from "zustand"

export interface Project {
  id: string
  name: string
  path: string
  created_at: string
  providers: string[]
}

type ProjectStore = {
  projects: Project[]
  selectedProjectId: string | null
  loading: boolean
  setProjects: (projects: Project[]) => void
  setSelectedProjectId: (id: string | null) => void
  setLoading: (loading: boolean) => void
  addProject: (project: Project) => void
  removeProject: (id: string) => void
}

export const useProjectStore = create<ProjectStore>((set, get) => ({
  projects: [],
  selectedProjectId: null,
  loading: false,
  setProjects: (projects) => set({ projects }),
  setSelectedProjectId: (id) => set({ selectedProjectId: id }),
  setLoading: (loading) => set({ loading }),
  addProject: (project) => {
    const current = get().projects
    set({
      projects: [...current, project],
      selectedProjectId: project.id,
    })
  },
  removeProject: (id) => {
    const current = get().projects
    const next = current.filter((p) => p.id !== id)
    const selectedId = get().selectedProjectId
    set({
      projects: next,
      selectedProjectId: selectedId === id ? (next[0]?.id ?? null) : selectedId,
    })
  },
}))
