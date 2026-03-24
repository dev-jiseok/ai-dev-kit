import { useCallback, useEffect, useState } from "react"
import { ArrowLeft, Share2, Check } from "lucide-react"
import { fetchConversationDetail, shareConversation } from "@/lib/conversation-api"
import type { Conversation, Message, Provider } from "@/lib/conversation-types"
import { PROVIDERS, PROVIDER_COLORS, PROVIDER_LABELS } from "@/lib/conversation-types"
import { cn } from "@/lib/utils"

interface ConversationDetailProps {
  conversationId: string
  onBack: () => void
}

function MessageBubble({ message }: { message: Message }) {
  const isUser = message.role === "user"
  const provider = message.provider as Provider
  const color = PROVIDER_COLORS[provider] ?? "#6B7280"

  return (
    <div className={cn("flex flex-col gap-0.5", isUser ? "items-end" : "items-start")}>
      <div className="flex items-center gap-1 text-[10px] text-muted-foreground px-1">
        {!isUser && (
          <span
            className="inline-block size-1.5 rounded-full"
            style={{ backgroundColor: color }}
          />
        )}
        <span>{isUser ? "You" : PROVIDER_LABELS[provider] ?? message.provider}</span>
      </div>
      <div
        className={cn(
          "rounded-lg px-2.5 py-1.5 text-xs max-w-[85%] whitespace-pre-wrap break-words",
          isUser
            ? "bg-primary text-primary-foreground"
            : "bg-muted text-foreground"
        )}
        style={!isUser ? { borderLeft: `2px solid ${color}` } : undefined}
      >
        {message.content}
      </div>
    </div>
  )
}

export function ConversationDetail({ conversationId, onBack }: ConversationDetailProps) {
  const [conversation, setConversation] = useState<Conversation | null>(null)
  const [loading, setLoading] = useState(true)
  const [shareTarget, setShareTarget] = useState<Provider | null>(null)
  const [shareSuccess, setShareSuccess] = useState(false)

  useEffect(() => {
    setLoading(true)
    fetchConversationDetail(conversationId)
      .then(setConversation)
      .catch((err) => console.error("Failed to load conversation:", err))
      .finally(() => setLoading(false))
  }, [conversationId])

  const handleShare = useCallback(async (target: Provider) => {
    setShareTarget(target)
    setShareSuccess(false)
    try {
      await shareConversation(conversationId, [target])
      setShareSuccess(true)
      setTimeout(() => {
        setShareTarget(null)
        setShareSuccess(false)
      }, 1500)
    } catch (err) {
      console.error("Failed to share:", err)
      setShareTarget(null)
    }
  }, [conversationId])

  if (loading) {
    return <div className="text-xs text-muted-foreground text-center py-8">Loading...</div>
  }

  if (!conversation) {
    return <div className="text-xs text-muted-foreground text-center py-8">Conversation not found.</div>
  }

  const otherProviders = PROVIDERS.filter((p) => p !== conversation.provider)

  return (
    <div className="flex flex-col gap-2">
      {/* Header */}
      <div className="flex items-center gap-2">
        <button
          type="button"
          onClick={onBack}
          className="p-0.5 rounded hover:bg-accent transition-colors"
          aria-label="Back"
        >
          <ArrowLeft className="size-3.5" />
        </button>
        <div className="flex-1 min-w-0">
          <p className="text-xs font-medium truncate">{conversation.title}</p>
          <p className="text-[10px] text-muted-foreground">
            {PROVIDER_LABELS[conversation.provider]}
            {conversation.metadata.model && ` / ${conversation.metadata.model}`}
          </p>
        </div>
      </div>

      {/* Share bar */}
      <div className="flex items-center gap-1 text-[10px] text-muted-foreground">
        <Share2 className="size-3 shrink-0" />
        <span className="shrink-0">Share to:</span>
        {otherProviders.map((p) => (
          <button
            key={p}
            type="button"
            onClick={() => handleShare(p)}
            disabled={shareTarget !== null}
            className={cn(
              "flex items-center gap-1 px-1.5 py-0.5 rounded transition-colors",
              "hover:bg-accent disabled:opacity-50"
            )}
          >
            <span
              className="inline-block size-1.5 rounded-full"
              style={{ backgroundColor: PROVIDER_COLORS[p] }}
            />
            {PROVIDER_LABELS[p]}
            {shareTarget === p && shareSuccess && <Check className="size-2.5 text-green-500" />}
          </button>
        ))}
      </div>

      {/* Messages */}
      <div className="flex flex-col gap-2 py-1">
        {conversation.messages.length === 0 && (
          <p className="text-xs text-muted-foreground text-center py-4">No messages.</p>
        )}
        {conversation.messages.map((msg, i) => (
          <MessageBubble key={`${msg.timestamp}-${i}`} message={msg} />
        ))}
      </div>
    </div>
  )
}
