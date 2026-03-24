import { invoke } from "@tauri-apps/api/core"

export interface UsageStatus {
  provider: string
  session_remaining: number
  weekly_remaining: number
  is_available: boolean
  reset_at: string
}

export interface SwitchSuggestion {
  recommended_provider: string
  reason: string
  conversation_ready: boolean
  action: "auto_switch" | "manual_switch" | "wait"
}

export async function fetchUsageStatus(): Promise<UsageStatus[]> {
  return invoke<UsageStatus[]>("get_usage_status")
}

export async function suggestSwitch(currentProvider: string): Promise<SwitchSuggestion> {
  return invoke<SwitchSuggestion>("suggest_switch", { current_provider: currentProvider })
}
