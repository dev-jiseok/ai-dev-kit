import { invoke } from "@tauri-apps/api/core"
import type { Conversation } from "@/lib/conversation-types"

export async function fetchConversations(projectId: string): Promise<Conversation[]> {
  return invoke<Conversation[]>("get_conversations", { project_id: projectId })
}

export async function fetchConversationDetail(conversationId: string): Promise<Conversation> {
  return invoke<Conversation>("get_conversation_detail", { conversation_id: conversationId })
}

export async function importConversation(projectId: string, provider: string): Promise<Conversation> {
  return invoke<Conversation>("import_conversation", { project_id: projectId, provider })
}

export async function shareConversation(conversationId: string, targets: string[]): Promise<boolean> {
  return invoke<boolean>("share_conversation", { conversation_id: conversationId, targets })
}

export async function deleteConversation(conversationId: string): Promise<boolean> {
  return invoke<boolean>("delete_conversation", { conversation_id: conversationId })
}
