import { create } from "zustand";
import { errorMessage, ipc } from "../services/ipc";
import type { AppInfo, LibraryStats } from "../types/ipc";
import { useLayoutStore } from "./layoutStore";
import { useSettingsStore } from "./settingsStore";

interface AppState {
  status: "connecting" | "ready" | "error";
  info: AppInfo | null;
  stats: LibraryStats | null;
  error: string | null;
  init: () => Promise<void>;
}

export const useAppStore = create<AppState>((set) => ({
  status: "connecting",
  info: null,
  stats: null,
  error: null,

  init: async () => {
    try {
      // app_info works even without a database, so fetch it first.
      const info = await ipc.appInfo();
      // Lets the font tokens adapt to the OS.
      document.documentElement.dataset["platform"] = info.platform;
      set({ info });
      const settings = await ipc.getSettings();
      useSettingsStore.getState().hydrate(settings);
      useLayoutStore.getState().hydrate(settings);
      set({ stats: await ipc.libraryStats(), status: "ready", error: null });
    } catch (error) {
      set({ status: "error", error: errorMessage(error) });
    }
  },
}));
