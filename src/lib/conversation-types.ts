export type Provider = "claude" | "codex" | "gemini" | "copilot" | "cursor"

export interface Message {
  role: "user" | "assistant" | "system" | "tool"
  content: string
  timestamp: string
  provider: string
}

export interface Conversation {
  id: string
  project_id: string
  provider: Provider
  title: string
  summary: string
  messages: Message[]
  metadata: {
    model: string
    tokens_used: number
    started_at: string
    ended_at: string
    branch?: string
    worktree?: string
  }
  shared: boolean
  shared_to: string[]
  created_at: string
}

export const PROVIDERS: Provider[] = ["claude", "codex", "gemini", "copilot", "cursor"]

export const PROVIDER_COLORS: Record<Provider, string> = {
  claude: "#D97706",
  codex: "#10B981",
  gemini: "#3B82F6",
  copilot: "#6366F1",
  cursor: "#EC4899",
}

export const PROVIDER_LABELS: Record<Provider, string> = {
  claude: "Claude",
  codex: "Codex",
  gemini: "Gemini",
  copilot: "Copilot",
  cursor: "Cursor",
}
