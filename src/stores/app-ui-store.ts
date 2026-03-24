import { create } from "zustand"
import type { ActiveView } from "@/components/side-nav"

type ActiveTab = "usage" | "conversations" | "skills"

type AppUiStore = {
  activeView: ActiveView
  activeTab: ActiveTab
  showAbout: boolean
  setActiveView: (view: ActiveView) => void
  setActiveTab: (tab: ActiveTab) => void
  setShowAbout: (value: boolean) => void
  resetState: () => void
}

const initialState = {
  activeView: "home" as ActiveView,
  activeTab: "usage" as ActiveTab,
  showAbout: false,
}

export const useAppUiStore = create<AppUiStore>((set) => ({
  ...initialState,
  setActiveView: (view) => set({ activeView: view }),
  setActiveTab: (tab) => set({ activeTab: tab }),
  setShowAbout: (value) => set({ showAbout: value }),
  resetState: () => set(initialState),
}))

export type { ActiveTab }
