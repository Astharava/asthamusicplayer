import { errorMessage, ipc } from "../services/ipc";
import { useAppStore } from "../stores/appStore";
import { useLibraryStore } from "../stores/libraryStore";
import { usePlayerStore } from "../stores/playerStore";
import { useUiStore } from "../stores/uiStore";

/** Runs a command the user asked for, showing why if it fails. */
export async function attempt(work: () => Promise<unknown>): Promise<void> {
  try {
    await work();
  } catch (error) {
    useAppStore.getState().report(errorMessage(error));
  }
}

const library = () => useLibraryStore.getState();

export const addFolder = () =>
  attempt(async () => {
    if (await ipc.addMusicFolder()) await library().reload();
  });

export const rescan = () => attempt(() => ipc.rescanLibrary());

export const openFiles = () =>
  attempt(async () => {
    await usePlayerStore.getState().apply(await ipc.openFiles());
  });

export const importPlaylist = () =>
  attempt(async () => {
    if ((await ipc.importPlaylist()) !== null) await library().reloadPlaylists();
  });

/** Asks for a name, creates the playlist and optionally fills it. */
export function newPlaylist(trackIds: number[] = []) {
  useUiStore.getState().openDialog({
    kind: "name",
    title: "New playlist",
    confirmLabel: "Create",
    onSubmit: (name) =>
      void attempt(async () => {
        const id = await ipc.createPlaylist(name);
        if (trackIds.length) await ipc.addToPlaylist(id, trackIds);
        await library().reloadPlaylists();
      }),
  });
}

export const addToPlaylist = (playlistId: number, trackIds: number[]) =>
  attempt(async () => {
    await ipc.addToPlaylist(playlistId, trackIds);
    await library().reloadPlaylists();
  });

export const setFavorite = (ids: number[], favorite: boolean) =>
  attempt(async () => {
    for (const id of ids) await ipc.setFavorite(id, favorite);
    await library().reload();
  });

export function saveQueue() {
  useUiStore.getState().openDialog({
    kind: "name",
    title: "Save queue as playlist",
    confirmLabel: "Save",
    onSubmit: (name) =>
      void attempt(async () => {
        await ipc.saveQueueAsPlaylist(name);
        await library().reloadPlaylists();
      }),
  });
}
