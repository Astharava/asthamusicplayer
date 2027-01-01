/** Mirrors the serialised Rust types in src-tauri/src. */
export interface AppInfo {
  name: string;
  version: string;
  platform: string;
  dataDir: string;
  logDir: string;
  /** null when the database could not be opened. */
  schemaVersion: number | null;
}

export interface LibraryStats {
  trackCount: number;
  totalDurationMs: number;
}

export interface AppError {
  code: string;
  message: string;
}

export type Settings = Partial<Record<SettingKey, string>>;

export type SettingKey =
  | "appearance.accent"
  | "layout.sidebarCollapsed"
  | "layout.queueVisible"
  | "layout.queueWidth"
  | "table.columns";

export interface Track {
  id: number;
  path: string;
  fileName: string;
  title: string;
  artist: string | null;
  album: string | null;
  albumArtist: string | null;
  genre: string | null;
  year: number | null;
  trackNumber: number | null;
  discNumber: number | null;
  durationMs: number | null;
  codec: string;
  bitrateKbps: number | null;
  sampleRateHz: number | null;
  channels: number | null;
  fileSize: number;
  addedAt: number;
  missing: boolean;
  favorite: boolean;
  artworkKey: string | null;
  /** Normalised by the backend; see utils/search.ts. */
  search: string;
}

export interface Folder {
  id: number;
  path: string;
  trackCount: number;
}

export interface ScanStatus {
  running: boolean;
  folder: string | null;
  done: number;
  total: number;
  last: {
    added: number;
    updated: number;
    missing: number;
    failed: string[];
    unavailable: string[];
    cancelled: boolean;
    error: string | null;
  } | null;
  revision: number;
}

export type RepeatMode = "off" | "all" | "one";

export interface QueueEntry {
  id: number;
  trackId: number | null;
  path: string;
  title: string;
  artist: string | null;
  album: string | null;
  durationMs: number | null;
}

export interface PlayerState {
  status: "stopped" | "playing" | "paused";
  current: QueueEntry | null;
  positionMs: number;
  durationMs: number | null;
  volume: number;
  muted: boolean;
  shuffle: boolean;
  repeat: RepeatMode;
  queueVersion: number;
  error: { id: number; message: string } | null;
}

export interface EqSettings {
  enabled: boolean;
  preampDb: number;
  gainsDb: number[];
}

export type PlayerRequest =
  | { type: "playTracks"; ids: number[]; start: number }
  | { type: "appendTracks"; ids: number[] }
  | { type: "playNextTracks"; ids: number[] }
  | { type: "playEntry"; id: number }
  | { type: "removeEntry"; id: number }
  | { type: "moveEntry"; from: number; to: number }
  | { type: "clearQueue" }
  | { type: "toggle" }
  | { type: "play" }
  | { type: "pause" }
  | { type: "stop" }
  | { type: "next" }
  | { type: "previous" }
  | { type: "seek"; ms: number }
  | { type: "setVolume"; volume: number }
  | { type: "setMuted"; muted: boolean }
  | { type: "setShuffle"; shuffle: boolean }
  | { type: "setRepeat"; repeat: RepeatMode }
  | { type: "setEq"; settings: EqSettings };

export interface Playlist {
  id: number;
  name: string;
  count: number;
}

export interface PlaylistEntry {
  id: number;
  path: string;
  title: string;
  artist: string | null;
  durationMs: number | null;
  trackId: number | null;
  missing: boolean;
}
