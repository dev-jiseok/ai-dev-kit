import { useCallback, useEffect, useState } from "react"
import { MessagesSquare, Import, Link2, Lock, Trash2 } from "lucide-react"
import { useShallow } from "zustand/react/shallow"
import { useProjectStore } from "@/stores/project-store"
import { fetchConversations, deleteConversation } from "@/lib/conversation-api"
import type { Conversation, Provider } from "@/lib/conversation-types"
import { PROVIDERS, PROVIDER_COLORS, PROVIDER_LABELS } from "@/lib/conversation-types"
import { ConversationDetail } from "@/components/conversation-detail"
import { ConversationImport } from "@/components/conversation-import"
import { ProviderSyncStatus } from "@/components/provider-sync-status"
import { Badge } from "@/components/ui/badge"
import { cn } from "@/lib/utils"

function timeAgo(dateStr: string): string {
  const diff = Date.now() - new Date(dateStr).getTime()
  const minutes = Math.floor(diff / 60000)
  if (minutes < 1) return "just now"
  if (minutes < 60) return `${minutes}m ago`
  const hours = Math.floor(minutes / 60)
  if (hours < 24) return `${hours}h ago`
  const days = Math.floor(hours / 24)
  return `${days}d ago`
}

function ProviderDot({ provider }: { provider: Provider }) {
  return (
    <span
      className="inline-block size-2.5 rounded-full shrink-0"
      style={{ backgroundColor: PROVIDER_COLORS[provider] }}
      title={PROVIDER_LABELS[provider]}
    />
  )
}

export function ConversationsPage() {
  const selectedProjectId = useProjectStore(
    useShallow((s) => s.selectedProjectId)
  )

  const [conversations, setConversations] = useState<Conversation[]>([])
  const [loading, setLoading] = useState(false)
  const [filterProvider, setFilterProvider] = useState<Provider | null>(null)
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [showImport, setShowImport] = useState(false)

  const loadConversations = useCallback(async () => {
    if (!selectedProjectId) return
    setLoading(true)
    try {
      const list = await fetchConversations(selectedProjectId)
      setConversations(list)
    } catch (err) {
      console.error("Failed to fetch conversations:", err)
    } finally {
      setLoading(false)
    }
  }, [selectedProjectId])

  useEffect(() => {
    setSelectedId(null)
    setConversations([])
    loadConversations()
  }, [loadConversations])

  const handleDelete = useCallback(async (e: React.MouseEvent, id: string) => {
    e.stopPropagation()
    try {
      await deleteConversation(id)
      setConversations((prev) => prev.filter((c) => c.id !== id))
      if (selectedId === id) setSelectedId(null)
    } catch (err) {
      console.error("Failed to delete conversation:", err)
    }
  }, [selectedId])

  const handleImportDone = useCallback((imported: Conversation) => {
    setConversations((prev) => [imported, ...prev])
    setShowImport(false)
  }, [])

  if (selectedId) {
    return (
      <ConversationDetail
        conversationId={selectedId}
        onBack={() => setSelectedId(null)}
      />
    )
  }

  if (showImport && selectedProjectId) {
    return (
      <ConversationImport
        projectId={selectedProjectId}
        onDone={handleImportDone}
        onCancel={() => setShowImport(false)}
      />
    )
  }

  if (!selectedProjectId) {
    return (
      <div className="flex flex-col items-center justify-center py-12 text-muted-foreground gap-3">
        <MessagesSquare className="size-8 opacity-40" />
        <p className="text-xs text-center max-w-48">
          Select a project to view conversations.
        </p>
      </div>
    )
  }

  const filtered = filterProvider
    ? conversations.filter((c) => c.provider === filterProvider)
    : conversations

  return (
    <div className="flex flex-col gap-2">
      {/* Header: sync status + import button */}
      <div className="flex items-center justify-between gap-2">
        <ProviderSyncStatus projectId={selectedProjectId} />
        <button
          type="button"
          onClick={() => setShowImport(true)}
          className="flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground transition-colors px-1.5 py-0.5 rounded hover:bg-accent shrink-0"
        >
          <Import className="size-3" />
          Import
        </button>
      </div>

      {/* Provider filter */}
      <div className="flex items-center gap-1 flex-wrap">
        <button
          type="button"
          onClick={() => setFilterProvider(null)}
          className={cn(
            "text-[10px] px-1.5 py-0.5 rounded-full transition-colors",
            filterProvider === null
              ? "bg-foreground/10 text-foreground font-medium"
              : "text-muted-foreground hover:text-foreground"
          )}
        >
          All
        </button>
        {PROVIDERS.map((p) => (
          <button
            key={p}
            type="button"
            onClick={() => setFilterProvider(filterProvider === p ? null : p)}
            className={cn(
              "flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded-full transition-colors",
              filterProvider === p
                ? "bg-foreground/10 text-foreground font-medium"
                : "text-muted-foreground hover:text-foreground"
            )}
          >
            <ProviderDot provider={p} />
            {PROVIDER_LABELS[p]}
          </button>
        ))}
      </div>

      {/* Conversation list */}
      {loading && (
        <div className="text-xs text-muted-foreground text-center py-6">Loading...</div>
      )}
      {!loading && filtered.length === 0 && (
        <div className="flex flex-col items-center justify-center py-10 text-muted-foreground gap-2">
          <MessagesSquare className="size-6 opacity-40" />
          <p className="text-xs">No conversations yet.</p>
        </div>
      )}
      {!loading && filtered.map((conv) => (
        <button
          key={conv.id}
          type="button"
          onClick={() => setSelectedId(conv.id)}
          className="flex items-start gap-2 w-full px-2 py-1.5 rounded-md text-left hover:bg-accent transition-colors group"
        >
          <ProviderDot provider={conv.provider} />
          <div className="flex-1 min-w-0">
            <div className="flex items-center gap-1.5">
              <span className="text-xs font-medium text-foreground truncate">
                {conv.title}
              </span>
              {conv.shared ? (
                <Badge variant="outline" className="text-[9px] px-1 py-0 gap-0.5 shrink-0">
                  <Link2 className="size-2" />
                  shared
                </Badge>
              ) : (
                <Badge variant="outline" className="text-[9px] px-1 py-0 gap-0.5 shrink-0 opacity-50">
                  <Lock className="size-2" />
                  local
                </Badge>
              )}
            </div>
            <div className="flex items-center gap-2 text-[10px] text-muted-foreground mt-0.5">
              <span>{PROVIDER_LABELS[conv.provider]}</span>
              <span>{timeAgo(conv.created_at)}</span>
              {conv.metadata.tokens_used > 0 && (
                <span>{conv.metadata.tokens_used.toLocaleString()} tokens</span>
              )}
            </div>
          </div>
          <button
            type="button"
            onClick={(e) => handleDelete(e, conv.id)}
            className="shrink-0 p-0.5 rounded opacity-0 group-hover:opacity-100 hover:bg-destructive/10 hover:text-destructive transition-all"
            aria-label={`Delete ${conv.title}`}
          >
            <Trash2 className="size-3" />
          </button>
        </button>
      ))}
    </div>
  )
}
