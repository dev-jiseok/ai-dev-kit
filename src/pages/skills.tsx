import { FileCode2 } from "lucide-react"
import { useShallow } from "zustand/react/shallow"
import { useProjectStore } from "@/stores/project-store"
import { SkillManager } from "@/components/skill-manager"

export function SkillsPage() {
  const selectedProjectId = useProjectStore(
    useShallow((s) => s.selectedProjectId)
  )

  if (!selectedProjectId) {
    return (
      <div className="flex flex-col items-center justify-center py-12 text-muted-foreground gap-3">
        <FileCode2 className="size-8 opacity-40" />
        <p className="text-xs text-center max-w-48">
          Select a project to manage skills.
        </p>
      </div>
    )
  }

  return <SkillManager projectId={selectedProjectId} />
}
