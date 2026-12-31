import { create } from "zustand";
import { errorMessage, ipc } from "../services/ipc";
import type { SettingKey, Settings } from "../types/ipc";

export const LIBRARY_VIEWS = [
  { id: "home", label: "Home" },
  { id: "all", label: "All Music" },
  { id: "songs", label: "Songs" },
  { id: "albums", label: "Albums" },
  { id: "artists", label: "Artists" },
  { id: "genres", label: "Genres" },
  { id: "folders", label: "Folders" },
  { id: "playlists", label: "Playlists" },
] as const;

export type ViewId = (typeof LIBRARY_VIEWS)[number]["id"] | "settings" | "textCheck";

interface LayoutState {
  view: ViewId;
  sidebarCollapsed: boolean;
  queueVisible: boolean;
  error: string | null;
  hydrate: (settings: Settings) => void;
  show: (view: ViewId) => void;
  toggleSidebar: () => void;
  toggleQueue: () => void;
  restoreDefaults: () => void;
}

export const useLayoutStore = create<LayoutState>((set, get) => {
  const save = (key: SettingKey, value: boolean) => {
    ipc.setSetting(key, String(value)).catch((error: unknown) => {
      set({ error: errorMessage(error) });
    });
  };
  const setSidebar = (sidebarCollapsed: boolean) => {
    set({ sidebarCollapsed });
    save("layout.sidebarCollapsed", sidebarCollapsed);
  };
  const setQueue = (queueVisible: boolean) => {
    set({ queueVisible });
    save("layout.queueVisible", queueVisible);
  };
  return {
    view: "home",
    sidebarCollapsed: false,
    queueVisible: true,
    error: null,
    hydrate: (settings) => {
      set({
        sidebarCollapsed: settings["layout.sidebarCollapsed"] === "true",
        queueVisible: settings["layout.queueVisible"] !== "false",
      });
    },
    show: (view) => {
      set({ view });
    },
    toggleSidebar: () => {
      setSidebar(!get().sidebarCollapsed);
    },
    toggleQueue: () => {
      setQueue(!get().queueVisible);
    },
    restoreDefaults: () => {
      setSidebar(false);
      setQueue(true);
    },
  };
});
