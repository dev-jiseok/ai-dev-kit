import { useCallback, useEffect, useState } from "react"
import { Check, ChevronDown, ChevronRight, Download, FileCode2, Loader2, RefreshCw } from "lucide-react"
import { fetchSkills, importSkills, syncSkill, type Skill } from "@/lib/skill-api"
import type { Provider } from "@/lib/conversation-types"
import { PROVIDERS, PROVIDER_COLORS, PROVIDER_LABELS } from "@/lib/conversation-types"
import { Badge } from "@/components/ui/badge"
import { cn } from "@/lib/utils"

interface SkillManagerProps {
  projectId: string
}

function ProviderDot({ provider }: { provider: string }) {
  const color = PROVIDER_COLORS[provider as Provider] ?? "#6B7280"
  return (
    <span
      className="inline-block size-2 rounded-full shrink-0"
      style={{ backgroundColor: color }}
      title={PROVIDER_LABELS[provider as Provider] ?? provider}
    />
  )
}

function SkillCard({
  skill,
  onSync,
}: {
  skill: Skill
  onSync: (skillId: string, target: string) => Promise<void>
}) {
  const [expanded, setExpanded] = useState(false)
  const [syncTarget, setSyncTarget] = useState<string | null>(null)
  const [showTargets, setShowTargets] = useState(false)
  const [syncSuccess, setSyncSuccess] = useState<string | null>(null)

  const handleSync = useCallback(async (target: string) => {
    setSyncTarget(target)
    setSyncSuccess(null)
    try {
      await onSync(skill.id, target)
      setSyncSuccess(target)
      setTimeout(() => {
        setSyncSuccess(null)
        setShowTargets(false)
      }, 1200)
    } catch {
      // error handled in parent
    } finally {
      setSyncTarget(null)
    }
  }, [onSync, skill.id])

  const syncableTargets = PROVIDERS.filter(
    (p) => p !== skill.source_provider && skill.compatible_with.includes(p)
  )

  return (
    <div className="rounded-md border overflow-hidden">
      {/* Header row */}
      <button
        type="button"
        onClick={() => setExpanded(!expanded)}
        className="flex items-center gap-2 w-full px-2.5 py-2 text-left hover:bg-accent/50 transition-colors"
      >
        {expanded ? <ChevronDown className="size-3 shrink-0" /> : <ChevronRight className="size-3 shrink-0" />}
        <ProviderDot provider={skill.source_provider} />
        <div className="flex-1 min-w-0">
          <span className="text-xs font-medium truncate block">{skill.name}</span>
          <span className="text-[10px] text-muted-foreground truncate block">{skill.file_path}</span>
        </div>
        <div className="flex items-center gap-1 shrink-0">
          {skill.compatible_with.map((p) => (
            <ProviderDot key={p} provider={p} />
          ))}
        </div>
        {skill.synced ? (
          <Badge variant="outline" className="text-[9px] px-1 py-0 shrink-0 text-green-600 border-green-600/30">
            synced
          </Badge>
        ) : (
          <Badge variant="outline" className="text-[9px] px-1 py-0 shrink-0 opacity-50">
            local
          </Badge>
        )}
      </button>

      {/* Expanded content */}
      {expanded && (
        <div className="border-t">
          {/* Code preview */}
          <pre className="text-[10px] leading-relaxed p-2.5 bg-muted/30 overflow-x-auto max-h-40 overflow-y-auto">
            <code>{skill.content}</code>
          </pre>

          {/* Sync controls */}
          {syncableTargets.length > 0 && (
            <div className="flex items-center gap-1.5 px-2.5 py-1.5 border-t">
              <button
                type="button"
                onClick={() => setShowTargets(!showTargets)}
                className="flex items-center gap-1 text-[10px] text-muted-foreground hover:text-foreground transition-colors"
              >
                <RefreshCw className="size-2.5" />
                Sync to
              </button>
              {showTargets && syncableTargets.map((target) => (
                <button
                  key={target}
                  type="button"
                  onClick={() => handleSync(target)}
                  disabled={syncTarget !== null}
                  className={cn(
                    "flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded transition-colors",
                    "hover:bg-accent disabled:opacity-50"
                  )}
                >
                  <ProviderDot provider={target} />
                  {PROVIDER_LABELS[target as Provider] ?? target}
                  {syncTarget === target && <Loader2 className="size-2.5 animate-spin" />}
                  {syncSuccess === target && <Check className="size-2.5 text-green-500" />}
                </button>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  )
}

export function SkillManager({ projectId }: SkillManagerProps) {
  const [skills, setSkills] = useState<Skill[]>([])
  const [loading, setLoading] = useState(false)
  const [importing, setImporting] = useState<string | null>(null)

  const loadSkills = useCallback(async () => {
    setLoading(true)
    try {
      const list = await fetchSkills(projectId)
      setSkills(list)
    } catch (err) {
      console.error("Failed to fetch skills:", err)
    } finally {
      setLoading(false)
    }
  }, [projectId])

  useEffect(() => {
    setSkills([])
    loadSkills()
  }, [loadSkills])

  const handleImport = useCallback(async (provider: string) => {
    setImporting(provider)
    try {
      const imported = await importSkills(projectId, provider)
      setSkills((prev) => {
        const existingIds = new Set(prev.map((s) => s.id))
        const newSkills = imported.filter((s) => !existingIds.has(s.id))
        return [...prev, ...newSkills]
      })
    } catch (err) {
      console.error(`Failed to import skills from ${provider}:`, err)
    } finally {
      setImporting(null)
    }
  }, [projectId])

  const handleSync = useCallback(async (skillId: string, target: string) => {
    await syncSkill(skillId, target)
    setSkills((prev) =>
      prev.map((s) =>
        s.id === skillId
          ? { ...s, synced: true, last_synced_at: new Date().toISOString() }
          : s
      )
    )
  }, [])

  if (loading) {
    return <div className="text-xs text-muted-foreground text-center py-8">Loading skills...</div>
  }

  return (
    <div className="flex flex-col gap-2">
      {/* Import bar */}
      <div className="flex items-center gap-1.5 flex-wrap">
        <span className="text-[10px] text-muted-foreground shrink-0">
          <Download className="size-3 inline mr-0.5" />
          Import from:
        </span>
        {PROVIDERS.map((p) => (
          <button
            key={p}
            type="button"
            onClick={() => handleImport(p)}
            disabled={importing !== null}
            className={cn(
              "flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded transition-colors",
              "hover:bg-accent text-muted-foreground hover:text-foreground",
              "disabled:opacity-50"
            )}
          >
            <ProviderDot provider={p} />
            {PROVIDER_LABELS[p]}
            {importing === p && <Loader2 className="size-2.5 animate-spin" />}
          </button>
        ))}
      </div>

      {/* Skills list */}
      {skills.length === 0 && (
        <div className="flex flex-col items-center justify-center py-10 text-muted-foreground gap-2">
          <FileCode2 className="size-6 opacity-40" />
          <p className="text-xs">No skills found. Import from a provider above.</p>
        </div>
      )}
      {skills.map((skill) => (
        <SkillCard key={skill.id} skill={skill} onSync={handleSync} />
      ))}
    </div>
  )
}
