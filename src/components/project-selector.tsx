import { useCallback, useEffect, useRef, useState } from "react"
import { ChevronDown, FolderOpen, Plus, Trash2 } from "lucide-react"
import { useShallow } from "zustand/react/shallow"
import { useProjectStore } from "@/stores/project-store"
import { fetchProjects, addProject, removeProject } from "@/lib/project-api"
import { cn } from "@/lib/utils"

export function ProjectSelector() {
  const {
    projects,
    selectedProjectId,
    setProjects,
    setSelectedProjectId,
    addProject: addToStore,
    removeProject: removeFromStore,
  } = useProjectStore(
    useShallow((s) => ({
      projects: s.projects,
      selectedProjectId: s.selectedProjectId,
      setProjects: s.setProjects,
      setSelectedProjectId: s.setSelectedProjectId,
      addProject: s.addProject,
      removeProject: s.removeProject,
    }))
  )

  const [open, setOpen] = useState(false)
  const dropdownRef = useRef<HTMLDivElement>(null)

  // Load projects on mount
  useEffect(() => {
    fetchProjects().then((list) => {
      setProjects(list)
      if (list.length > 0 && !selectedProjectId) {
        setSelectedProjectId(list[0].id)
      }
    }).catch(console.error)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  // Close dropdown on outside click
  useEffect(() => {
    if (!open) return
    function handleClick(e: MouseEvent) {
      if (dropdownRef.current && !dropdownRef.current.contains(e.target as Node)) {
        setOpen(false)
      }
    }
    document.addEventListener("mousedown", handleClick)
    return () => document.removeEventListener("mousedown", handleClick)
  }, [open])

  const handleAddProject = useCallback(async () => {
    let path: string | null = null
    try {
      const { open } = await import("@tauri-apps/plugin-dialog")
      const selected = await open({ directory: true, multiple: false })
      if (!selected) return
      path = typeof selected === "string" ? selected : null
    } catch {
      // Fallback if dialog plugin is unavailable (e.g. dev without Tauri)
      path = window.prompt("Enter project folder path:")
    }
    if (!path) return

    try {
      const project = await addProject(path)
      addToStore(project)
      setOpen(false)
    } catch (err) {
      console.error("Failed to add project:", err)
    }
  }, [addToStore])

  const handleRemoveProject = useCallback(
    async (e: React.MouseEvent, id: string) => {
      e.stopPropagation()
      try {
        await removeProject(id)
        removeFromStore(id)
      } catch (err) {
        console.error("Failed to remove project:", err)
      }
    },
    [removeFromStore]
  )

  const selectedProject = projects.find((p) => p.id === selectedProjectId)

  return (
    <div ref={dropdownRef} className="relative">
      <button
        type="button"
        onClick={() => setOpen((prev) => !prev)}
        className={cn(
          "flex items-center gap-1.5 w-full px-2 py-1 rounded-md text-xs font-medium transition-colors",
          "hover:bg-accent text-muted-foreground hover:text-foreground",
          open && "bg-accent text-foreground"
        )}
      >
        <FolderOpen className="size-3.5 shrink-0" />
        <span className="truncate flex-1 text-left">
          {selectedProject ? selectedProject.name : "Select project"}
        </span>
        <ChevronDown
          className={cn(
            "size-3 shrink-0 transition-transform",
            open && "rotate-180"
          )}
        />
      </button>

      {open && (
        <div className="absolute top-full left-0 right-0 mt-1 z-50 rounded-md border bg-popover shadow-md overflow-hidden">
          {projects.length > 0 && (
            <div className="max-h-40 overflow-y-auto">
              {projects.map((project) => (
                <button
                  key={project.id}
                  type="button"
                  onClick={() => {
                    setSelectedProjectId(project.id)
                    setOpen(false)
                  }}
                  className={cn(
                    "flex items-center gap-2 w-full px-2.5 py-1.5 text-xs transition-colors",
                    "hover:bg-accent",
                    project.id === selectedProjectId
                      ? "text-foreground bg-accent/50"
                      : "text-muted-foreground"
                  )}
                >
                  <FolderOpen className="size-3 shrink-0" />
                  <span className="truncate flex-1 text-left">{project.name}</span>
                  <button
                    type="button"
                    onClick={(e) => handleRemoveProject(e, project.id)}
                    className="shrink-0 p-0.5 rounded hover:bg-destructive/10 hover:text-destructive transition-colors"
                    aria-label={`Remove ${project.name}`}
                  >
                    <Trash2 className="size-3" />
                  </button>
                </button>
              ))}
            </div>
          )}

          <button
            type="button"
            onClick={handleAddProject}
            className="flex items-center gap-2 w-full px-2.5 py-1.5 text-xs text-muted-foreground hover:text-foreground hover:bg-accent transition-colors border-t"
          >
            <Plus className="size-3 shrink-0" />
            <span>Add project</span>
          </button>
        </div>
      )}
    </div>
  )
}
