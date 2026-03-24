import { useCallback, useState } from "react"
import { ArrowLeft, Check, Loader2 } from "lucide-react"
import { importConversation } from "@/lib/conversation-api"
import type { Conversation, Provider } from "@/lib/conversation-types"
import { PROVIDERS, PROVIDER_COLORS, PROVIDER_LABELS } from "@/lib/conversation-types"
import { cn } from "@/lib/utils"

interface ConversationImportProps {
  projectId: string
  onDone: (conversation: Conversation) => void
  onCancel: () => void
}

type ImportState = "select" | "importing" | "preview"

export function ConversationImport({ projectId, onDone, onCancel }: ConversationImportProps) {
  const [state, setState] = useState<ImportState>("select")
  const [selectedProvider, setSelectedProvider] = useState<Provider | null>(null)
  const [imported, setImported] = useState<Conversation | null>(null)
  const [error, setError] = useState<string | null>(null)

  const handleImport = useCallback(async (provider: Provider) => {
    setSelectedProvider(provider)
    setState("importing")
    setError(null)
    try {
      const conv = await importConversation(projectId, provider)
      setImported(conv)
      setState("preview")
    } catch (err) {
      setError(err instanceof Error ? err.message : "Import failed")
      setState("select")
    }
  }, [projectId])

  const handleConfirm = useCallback(() => {
    if (imported) onDone(imported)
  }, [imported, onDone])

  return (
    <div className="flex flex-col gap-3">
      {/* Header */}
      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={onCancel}
          className="p-0.5 rounded hover:bg-accent transition-colors"
          aria-label="Cancel"
        >
          <ArrowLeft className="size-3.5" />
        </button>
        <p className="text-xs font-medium">Import Conversation</p>
      </div>

      {error && (
        <div className="text-xs text-destructive bg-destructive/10 rounded px-2 py-1">
          {error}
        </div>
      )}

      {/* Provider selection */}
      {state === "select" && (
        <div className="flex flex-col gap-1">
          <p className="text-[10px] text-muted-foreground">Select AI provider to import from:</p>
          {PROVIDERS.map((p) => (
            <button
              key={p}
              type="button"
              onClick={() => handleImport(p)}
              className="flex items-center gap-2 w-full px-2.5 py-2 rounded-md text-xs hover:bg-accent transition-colors text-left"
            >
              <span
                className="inline-block size-3 rounded-full shrink-0"
                style={{ backgroundColor: PROVIDER_COLORS[p] }}
              />
              <span className="font-medium">{PROVIDER_LABELS[p]}</span>
            </button>
          ))}
        </div>
      )}

      {/* Importing progress */}
      {state === "importing" && (
        <div className="flex flex-col items-center gap-2 py-8">
          <Loader2 className="size-5 animate-spin text-muted-foreground" />
          <p className="text-xs text-muted-foreground">
            Importing from {selectedProvider ? PROVIDER_LABELS[selectedProvider] : ""}...
          </p>
        </div>
      )}

      {/* Preview */}
      {state === "preview" && imported && (
        <div className="flex flex-col gap-2">
          <div className="rounded-md border p-2.5">
            <div className="flex items-center gap-2 mb-1.5">
              <span
                className="inline-block size-2.5 rounded-full"
                style={{ backgroundColor: PROVIDER_COLORS[imported.provider] }}
              />
              <span className="text-xs font-medium">{imported.title}</span>
            </div>
            {imported.summary && (
              <p className="text-[10px] text-muted-foreground mb-1">{imported.summary}</p>
            )}
            <div className="flex items-center gap-2 text-[10px] text-muted-foreground">
              <span>{imported.messages.length} messages</span>
              {imported.metadata.tokens_used > 0 && (
                <span>{imported.metadata.tokens_used.toLocaleString()} tokens</span>
              )}
              <span>{imported.metadata.model}</span>
            </div>

            {/* Message preview (first 3) */}
            {imported.messages.length > 0 && (
              <div className="mt-2 border-t pt-1.5 flex flex-col gap-1">
                {imported.messages.slice(0, 3).map((msg, i) => (
                  <div key={i} className="text-[10px] text-muted-foreground truncate">
                    <span className={cn(
                      "font-medium",
                      msg.role === "user" ? "text-foreground" : "text-muted-foreground"
                    )}>
                      {msg.role === "user" ? "You" : PROVIDER_LABELS[msg.provider as Provider] ?? msg.provider}:
                    </span>{" "}
                    {msg.content.slice(0, 80)}{msg.content.length > 80 ? "..." : ""}
                  </div>
                ))}
                {imported.messages.length > 3 && (
                  <p className="text-[10px] text-muted-foreground italic">
                    +{imported.messages.length - 3} more messages
                  </p>
                )}
              </div>
            )}
          </div>

          <div className="flex items-center gap-2 justify-end">
            <button
              type="button"
              onClick={onCancel}
              className="text-xs text-muted-foreground hover:text-foreground px-2 py-1 rounded transition-colors"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={handleConfirm}
              className="flex items-center gap-1 text-xs font-medium bg-primary text-primary-foreground px-2.5 py-1 rounded transition-colors hover:bg-primary/90"
            >
              <Check className="size-3" />
              Add to project
            </button>
          </div>
        </div>
      )}
    </div>
  )
}
