import { create } from "zustand";
import { errorMessage, ipc } from "../services/ipc";
import type { EqSettings, PlayerRequest, PlayerState, QueueEntry } from "../types/ipc";
import { useAppStore } from "./appStore";
import { useLibraryStore } from "./libraryStore";

const STOPPED: PlayerState = {
  status: "stopped",
  current: null,
  positionMs: 0,
  durationMs: null,
  volume: 1,
  muted: false,
  shuffle: false,
  repeat: "off",
  queueVersion: 0,
  error: null,
};

interface PlayerStore {
  state: PlayerState;
  queue: QueueEntry[];
  /** The queue version `queue` was read at. */
  queueRead: number | null;
  eq: EqSettings;
  dismissedError: number;
  init: () => Promise<void>;
  poll: () => Promise<void>;
  send: (request: PlayerRequest) => Promise<void>;
  /** Takes a state returned by any command. */
  apply: (state: PlayerState) => Promise<void>;
  setEq: (eq: EqSettings) => void;
  dismissError: () => void;
}

const report = (error: unknown) => { useAppStore.getState().report(errorMessage(error)); };

export const usePlayerStore = create<PlayerStore>((set, get) => ({
  state: STOPPED,
  queue: [],
  queueRead: null,
  eq: { enabled: false, preampDb: 0, gainsDb: Array<number>(10).fill(0) },
  dismissedError: 0,

  init: async () => {
    try {
      set({ eq: await ipc.playerEq() });
    } catch (error) {
      report(error);
    }
  },

  poll: async () => {
    const state = await ipc.playerState().catch(() => null);
    if (state) await get().apply(state);
  },

  send: async (request) => {
    try {
      await get().apply(await ipc.player(request));
    } catch (error) {
      report(error);
    }
  },

  apply: async (state) => {
    const trackChanged = state.current?.id !== get().state.current?.id;
    set({ state });
    if (state.queueVersion !== get().queueRead) {
      set({ queueRead: state.queueVersion });
      try {
        set({ queue: await ipc.playerQueue() });
      } catch (error) {
        set({ queueRead: null });
        report(error);
      }
    }
    if (trackChanged && state.status === "playing") await useLibraryStore.getState().reloadRecent();
  },

  setEq: (eq) => {
    set({ eq });
    void get().send({ type: "setEq", settings: eq });
  },

  dismissError: () => { set({ dismissedError: get().state.error?.id ?? 0 }); },
}));
