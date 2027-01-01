import { create } from "zustand";
import { errorMessage, ipc } from "../services/ipc";
import type { AppInfo, LibraryStats } from "../types/ipc";
import { useTableStore } from "../components/library/tableStore";
import { useLayoutStore } from "./layoutStore";
import { useSettingsStore } from "./settingsStore";

interface AppState {
  status: "connecting" | "ready" | "error";
  info: AppInfo | null;
  stats: LibraryStats | null;
  error: string | null;
  init: () => Promise<void>;
  report: (message: string) => void;
  dismiss: () => void;
}

export const useAppStore = create<AppState>((set) => ({
  status: "connecting",
  info: null,
  stats: null,
  error: null,

  report: (error) => { set({ error }); },
  dismiss: () => { set({ error: null }); },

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
      useTableStore.getState().hydrate(settings["table.columns"]);
      set({ stats: await ipc.libraryStats(), status: "ready" });
    } catch (error) {
      set({ status: "error", error: errorMessage(error) });
    }
  },
}));
