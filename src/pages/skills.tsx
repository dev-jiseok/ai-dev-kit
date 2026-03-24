import { FileCode2 } from "lucide-react"

export function SkillsPage() {
  return (
    <div className="flex flex-col items-center justify-center py-12 text-muted-foreground gap-3">
      <FileCode2 className="size-8 opacity-40" />
      <p className="text-sm font-medium">Skills</p>
      <p className="text-xs text-center max-w-48">
        AI skill files (CLAUDE.md, AGENTS.md, .cursorrules) management will appear here.
      </p>
    </div>
  )
}
