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

export type ViewId = (typeof LIBRARY_VIEWS)[number]["id"] | "settings" | "equalizer" | "textCheck";

interface LayoutState {
  view: ViewId;
  sidebarCollapsed: boolean;
  queueVisible: boolean;
  queueWidth: number;
  error: string | null;
  hydrate: (settings: Settings) => void;
  show: (view: ViewId) => void;
  toggleSidebar: () => void;
  toggleQueue: () => void;
  restoreDefaults: () => void;
  setQueueWidth: (width: number) => void;
  saveQueueWidth: () => void;
}

const DEFAULT_QUEUE_WIDTH = 260;

const clampWidth = (width: number) =>
  Number.isFinite(width) ? Math.round(Math.min(600, Math.max(180, width))) : DEFAULT_QUEUE_WIDTH;

export const useLayoutStore = create<LayoutState>((set, get) => {
  const save = (key: SettingKey, value: boolean | number) => {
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
    queueWidth: DEFAULT_QUEUE_WIDTH,
    error: null,
    hydrate: (settings) => {
      set({
        sidebarCollapsed: settings["layout.sidebarCollapsed"] === "true",
        queueVisible: settings["layout.queueVisible"] !== "false",
        queueWidth: clampWidth(Number(settings["layout.queueWidth"] ?? DEFAULT_QUEUE_WIDTH)),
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
      set({ queueWidth: DEFAULT_QUEUE_WIDTH });
      save("layout.queueWidth", DEFAULT_QUEUE_WIDTH);
    },
    setQueueWidth: (width) => {
      set({ queueWidth: clampWidth(width) });
    },
    saveQueueWidth: () => {
      save("layout.queueWidth", get().queueWidth);
    },
  };
});
