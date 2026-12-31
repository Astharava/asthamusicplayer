import { create } from "zustand";
import { errorMessage, ipc } from "../services/ipc";
import type { Settings } from "../types/ipc";
import { DEFAULT_ACCENT, applyAccent, normalizeHex } from "../utils/color";

interface SettingsState {
  accent: string;
  error: string | null;
  hydrate: (settings: Settings) => void;
  load: () => Promise<void>;
  /** Shows an accent without saving it (live preview while dragging a picker). */
  previewAccent: (value: string) => void;
  setAccent: (value: string) => Promise<void>;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  accent: DEFAULT_ACCENT,
  error: null,

  hydrate: (settings) => {
    const stored = settings["appearance.accent"];
    const accent = stored === undefined ? DEFAULT_ACCENT : normalizeHex(stored);
    applyAccent(accent ?? DEFAULT_ACCENT);
    set({
      accent: accent ?? DEFAULT_ACCENT,
      error: accent ? null : "The saved accent colour was invalid, so the default is in use.",
    });
  },

  load: async () => {
    try {
      get().hydrate(await ipc.getSettings());
    } catch (error) {
      set({ error: errorMessage(error) });
    }
  },

  previewAccent: (value) => {
    const accent = normalizeHex(value);
    if (!accent) return;
    applyAccent(accent);
    set({ accent, error: null });
  },

  setAccent: async (value) => {
    const accent = normalizeHex(value);
    if (!accent) {
      set({ error: `That is not a valid hex colour. Use a form like ${DEFAULT_ACCENT}.` });
      return;
    }
    get().previewAccent(accent);
    try {
      await ipc.setSetting("appearance.accent", accent);
    } catch (error) {
      set({ error: errorMessage(error) });
    }
  },
}));
