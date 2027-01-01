import { invoke } from "@tauri-apps/api/core";
import type {
  AppInfo,
  EqSettings,
  Folder,
  LibraryStats,
  PlayerRequest,
  PlayerState,
  Playlist,
  PlaylistEntry,
  QueueEntry,
  ScanStatus,
  SettingKey,
  Settings,
  Track,
} from "../types/ipc";

/** The only place the frontend talks to Rust. */
export const ipc = {
  appInfo: () => invoke<AppInfo>("app_info"),
  exitApp: () => invoke<null>("exit_app"),
  unicodeRoundtrip: (samples: string[]) => invoke<string[]>("unicode_roundtrip", { samples }),

  getSettings: () => invoke<Settings>("get_settings"),
  setSetting: (key: SettingKey, value: string) => invoke<null>("set_setting", { key, value }),

  libraryStats: () => invoke<LibraryStats>("library_stats"),
  listTracks: () => invoke<Track[]>("list_tracks"),
  listFolders: () => invoke<Folder[]>("list_folders"),
  addMusicFolder: () => invoke<Folder | null>("add_music_folder"),
  removeMusicFolder: (id: number) => invoke<null>("remove_music_folder", { id }),
  rescanLibrary: () => invoke<null>("rescan_library"),
  cancelScan: () => invoke<null>("cancel_scan"),
  scanStatus: () => invoke<ScanStatus>("scan_status"),
  setFavorite: (id: number, favorite: boolean) => invoke<null>("set_favorite", { id, favorite }),
  recentlyPlayed: () => invoke<number[]>("recently_played"),
  artwork: (key: string) => invoke<string>("get_artwork", { key }),

  playerState: () => invoke<PlayerState>("player_state"),
  playerQueue: () => invoke<QueueEntry[]>("player_queue"),
  playerEq: () => invoke<EqSettings>("player_eq"),
  player: (request: PlayerRequest) => invoke<PlayerState>("player_command", { request }),
  openFiles: () => invoke<PlayerState>("open_files"),

  listPlaylists: () => invoke<Playlist[]>("list_playlists"),
  createPlaylist: (name: string) => invoke<number>("create_playlist", { name }),
  renamePlaylist: (playlistId: number, name: string) =>
    invoke<null>("rename_playlist", { playlistId, name }),
  deletePlaylist: (playlistId: number) => invoke<null>("delete_playlist", { playlistId }),
  playlistEntries: (playlistId: number) =>
    invoke<PlaylistEntry[]>("playlist_entries", { playlistId }),
  addToPlaylist: (playlistId: number, trackIds: number[]) =>
    invoke<null>("add_to_playlist", { playlistId, trackIds }),
  saveQueueAsPlaylist: (name: string) => invoke<number>("save_queue_as_playlist", { name }),
  removeFromPlaylist: (playlistId: number, entryId: number) =>
    invoke<null>("remove_from_playlist", { playlistId, entryId }),
  moveInPlaylist: (playlistId: number, from: number, to: number) =>
    invoke<null>("move_in_playlist", { playlistId, from, to }),
  playPlaylist: (playlistId: number, start: number) =>
    invoke<PlayerState>("play_playlist", { playlistId, start }),
  importPlaylist: () => invoke<number | null>("import_playlist"),
  exportPlaylist: (playlistId: number, name: string) =>
    invoke<boolean>("export_playlist", { playlistId, name }),
};

/** A user-facing sentence for anything a command can reject with. */
export function errorMessage(error: unknown): string {
  if (
    typeof error === "object" &&
    error !== null &&
    "message" in error &&
    typeof error.message === "string"
  ) {
    return error.message;
  }
  return typeof error === "string"
    ? error
    : "Something went wrong. See the diagnostic log for details.";
}
