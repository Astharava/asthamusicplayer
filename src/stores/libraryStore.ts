import { create } from "zustand";
import { errorMessage, ipc } from "../services/ipc";
import type { Folder, Playlist, ScanStatus, Track } from "../types/ipc";
import { useAppStore } from "./appStore";

interface LibraryState {
  tracks: Track[];
  folders: Folder[];
  playlists: Playlist[];
  /** Track ids, most recently played first. */
  recent: number[];
  scan: ScanStatus | null;
  loaded: boolean;
  /** Bumped after each reload, so views can refetch what they hold. */
  generation: number;
  reload: () => Promise<void>;
  reloadPlaylists: () => Promise<void>;
  reloadRecent: () => Promise<void>;
  /** Reads the scan status and reloads if the library changed. */
  pollScan: () => Promise<void>;
}

const report = (error: unknown) => { useAppStore.getState().report(errorMessage(error)); };

export const useLibraryStore = create<LibraryState>((set, get) => ({
  tracks: [],
  folders: [],
  playlists: [],
  recent: [],
  scan: null,
  loaded: false,
  generation: 0,

  reload: async () => {
    try {
      const [tracks, folders, playlists, recent, stats] = await Promise.all([
        ipc.listTracks(),
        ipc.listFolders(),
        ipc.listPlaylists(),
        ipc.recentlyPlayed(),
        ipc.libraryStats(),
      ]);
      useAppStore.setState({ stats });
      set({ tracks, folders, playlists, recent, loaded: true, generation: get().generation + 1 });
    } catch (error) {
      report(error);
    }
  },

  reloadPlaylists: async () => {
    try {
      set({ playlists: await ipc.listPlaylists(), generation: get().generation + 1 });
    } catch (error) {
      report(error);
    }
  },

  reloadRecent: async () => {
    try {
      set({ recent: await ipc.recentlyPlayed() });
    } catch (error) {
      report(error);
    }
  },

  pollScan: async () => {
    // Failures here repeat every second and are already reported by reload.
    const scan = await ipc.scanStatus().catch(() => null);
    if (!scan) return;
    const changed = get().scan !== null && get().scan?.revision !== scan.revision;
    set({ scan });
    if (changed) await get().reload();
  },
}));
