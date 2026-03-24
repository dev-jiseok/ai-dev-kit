import { useCallback, useEffect, useState } from "react"
import { AlertTriangle, ArrowRight, Check, Loader2, X } from "lucide-react"
import { fetchUsageStatus, suggestSwitch, type UsageStatus, type SwitchSuggestion as SwitchSuggestionType } from "@/lib/usage-api"
import type { Provider } from "@/lib/conversation-types"
import { PROVIDER_COLORS, PROVIDER_LABELS } from "@/lib/conversation-types"
import { cn } from "@/lib/utils"

const LOW_THRESHOLD = 20

function ProviderDot({ provider }: { provider: string }) {
  const color = PROVIDER_COLORS[provider as Provider] ?? "#6B7280"
  return (
    <span
      className="inline-block size-2 rounded-full shrink-0"
      style={{ backgroundColor: color }}
    />
  )
}

export function SwitchSuggestionBanner() {
  const [statuses, setStatuses] = useState<UsageStatus[]>([])
  const [suggestion, setSuggestion] = useState<SwitchSuggestionType | null>(null)
  const [switching, setSwitching] = useState(false)
  const [switchDone, setSwitchDone] = useState(false)
  const [dismissed, setDismissed] = useState(false)

  useEffect(() => {
    fetchUsageStatus()
      .then(setStatuses)
      .catch((err) => console.error("Failed to fetch usage status:", err))
  }, [])

  // Find the provider running low
  const lowProvider = statuses.find(
    (s) => s.is_available && (s.session_remaining <= LOW_THRESHOLD || s.weekly_remaining <= LOW_THRESHOLD)
  )

  // Fetch suggestion when a provider is running low
  useEffect(() => {
    if (!lowProvider) {
      setSuggestion(null)
      return
    }
    suggestSwitch(lowProvider.provider)
      .then(setSuggestion)
      .catch((err) => console.error("Failed to get switch suggestion:", err))
  }, [lowProvider?.provider]) // eslint-disable-line react-hooks/exhaustive-deps

  const handleSwitch = useCallback(async () => {
    if (!suggestion) return
    setSwitching(true)
    // The actual switch is handled by the backend.
    // We simulate a brief delay for UX feedback, then show readiness.
    try {
      // Re-fetch suggestion to get updated conversation_ready state
      const updated = await suggestSwitch(lowProvider?.provider ?? "")
      setSuggestion(updated)
      setSwitchDone(true)
    } catch (err) {
      console.error("Switch failed:", err)
    } finally {
      setSwitching(false)
    }
  }, [suggestion, lowProvider?.provider])

  // Don't render if nothing to show
  if (!lowProvider || !suggestion || dismissed) return null

  const remaining = Math.min(lowProvider.session_remaining, lowProvider.weekly_remaining)
  const recLabel = PROVIDER_LABELS[suggestion.recommended_provider as Provider] ?? suggestion.recommended_provider
  const lowLabel = PROVIDER_LABELS[lowProvider.provider as Provider] ?? lowProvider.provider

  return (
    <div className={cn(
      "rounded-lg border px-2.5 py-2 mb-1",
      remaining <= 5
        ? "border-destructive/40 bg-destructive/5"
        : "border-yellow-500/40 bg-yellow-500/5"
    )}>
      {/* Warning line */}
      <div className="flex items-center gap-1.5 text-xs">
        <AlertTriangle className={cn(
          "size-3.5 shrink-0",
          remaining <= 5 ? "text-destructive" : "text-yellow-600 dark:text-yellow-400"
        )} />
        <ProviderDot provider={lowProvider.provider} />
        <span className="font-medium">{lowLabel}</span>
        <span className="text-muted-foreground">
          {remaining}% remaining
        </span>
        <button
          type="button"
          onClick={() => setDismissed(true)}
          className="ml-auto p-0.5 rounded hover:bg-accent transition-colors text-muted-foreground"
          aria-label="Dismiss"
        >
          <X className="size-3" />
        </button>
      </div>

      {/* Suggestion line */}
      <div className="flex items-center gap-1.5 mt-1.5">
        <span className="text-[10px] text-muted-foreground">Switch to:</span>
        <ProviderDot provider={suggestion.recommended_provider} />
        <span className="text-xs font-medium">{recLabel}</span>

        {!switchDone ? (
          <button
            type="button"
            onClick={handleSwitch}
            disabled={switching}
            className={cn(
              "ml-auto flex items-center gap-1 text-[10px] font-medium px-2 py-0.5 rounded transition-colors",
              "bg-primary text-primary-foreground hover:bg-primary/90 disabled:opacity-50"
            )}
          >
            {switching ? (
              <Loader2 className="size-3 animate-spin" />
            ) : (
              <ArrowRight className="size-3" />
            )}
            Switch
          </button>
        ) : (
          <div className="ml-auto flex items-center gap-1 text-[10px]">
            {suggestion.conversation_ready ? (
              <>
                <Check className="size-3 text-green-500" />
                <span className="text-green-600 dark:text-green-400 font-medium">Context ready</span>
              </>
            ) : (
              <>
                <Loader2 className="size-3 animate-spin text-muted-foreground" />
                <span className="text-muted-foreground">Preparing context...</span>
              </>
            )}
          </div>
        )}
      </div>

      {/* Reason */}
      {suggestion.reason && (
        <p className="text-[10px] text-muted-foreground mt-1">{suggestion.reason}</p>
      )}
    </div>
  )
}
