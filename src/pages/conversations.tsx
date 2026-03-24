import { MessagesSquare } from "lucide-react"

export function ConversationsPage() {
  return (
    <div className="flex flex-col items-center justify-center py-12 text-muted-foreground gap-3">
      <MessagesSquare className="size-8 opacity-40" />
      <p className="text-sm font-medium">Conversations</p>
      <p className="text-xs text-center max-w-48">
        AI conversation history and context sharing will appear here.
      </p>
    </div>
  )
}
