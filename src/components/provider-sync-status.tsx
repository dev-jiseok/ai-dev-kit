import { useCallback, useEffect, useState } from "react"
import { RefreshCw } from "lucide-react"
import { invoke } from "@tauri-apps/api/core"
import type { Provider } from "@/lib/conversation-types"
import { PROVIDERS, PROVIDER_COLORS, PROVIDER_LABELS } from "@/lib/conversation-types"
import { cn } from "@/lib/utils"

interface SyncInfo {
  provider: Provider
  lastSyncedAt: string | null
  syncing: boolean
}

function timeAgoShort(dateStr: string | null): string {
  if (!dateStr) return "never"
  const diff = Date.now() - new Date(dateStr).getTime()
  const minutes = Math.floor(diff / 60000)
  if (minutes < 1) return "now"
  if (minutes < 60) return `${minutes}m`
  const hours = Math.floor(minutes / 60)
  if (hours < 24) return `${hours}h`
  return `${Math.floor(hours / 24)}d`
}

interface ProviderSyncStatusProps {
  projectId: string
}

export function ProviderSyncStatus({ projectId }: ProviderSyncStatusProps) {
  const [syncInfos, setSyncInfos] = useState<SyncInfo[]>(
    PROVIDERS.map((p) => ({ provider: p, lastSyncedAt: null, syncing: false }))
  )

  // Load initial sync state from backend when available
  useEffect(() => {
    // Future: invoke("get_sync_status", { project_id: projectId }) to get real data
    // For now, initialize with no sync history
    setSyncInfos(PROVIDERS.map((p) => ({ provider: p, lastSyncedAt: null, syncing: false })))
  }, [projectId])

  const handleSync = useCallback(async (provider: Provider) => {
    setSyncInfos((prev) =>
      prev.map((s) => s.provider === provider ? { ...s, syncing: true } : s)
    )
    try {
      await invoke("import_conversation", { project_id: projectId, provider })
      const now = new Date().toISOString()
      setSyncInfos((prev) =>
        prev.map((s) => s.provider === provider ? { ...s, syncing: false, lastSyncedAt: now } : s)
      )
    } catch (err) {
      console.error(`Sync failed for ${provider}:`, err)
      setSyncInfos((prev) =>
        prev.map((s) => s.provider === provider ? { ...s, syncing: false } : s)
      )
    }
  }, [projectId])

  return (
    <div className="flex items-center gap-1.5 flex-wrap flex-1 min-w-0">
      {syncInfos.map((info) => (
        <button
          key={info.provider}
          type="button"
          onClick={() => handleSync(info.provider)}
          disabled={info.syncing}
          title={`${PROVIDER_LABELS[info.provider]}: synced ${timeAgoShort(info.lastSyncedAt)}`}
          className={cn(
            "flex items-center gap-1 text-[10px] px-1 py-0.5 rounded transition-colors",
            "text-muted-foreground hover:text-foreground hover:bg-accent",
            "disabled:opacity-50"
          )}
        >
          <span
            className="inline-block size-1.5 rounded-full shrink-0"
            style={{ backgroundColor: PROVIDER_COLORS[info.provider] }}
          />
          <span className="tabular-nums">{timeAgoShort(info.lastSyncedAt)}</span>
          <RefreshCw className={cn("size-2.5", info.syncing && "animate-spin")} />
        </button>
      ))}
    </div>
  )
}
