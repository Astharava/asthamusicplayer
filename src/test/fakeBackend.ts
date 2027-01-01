import { mockIPC } from "@tauri-apps/api/mocks";
import type { PlayerState, QueueEntry, Track } from "../types/ipc";
import { normalizeSearch } from "../utils/search";

export interface Call {
  cmd: string;
  args: Record<string, unknown>;
}

export function track(id: number, title: string, more: Partial<Track> = {}): Track {
  const artist = more.artist === undefined ? "宇多田ヒカル" : more.artist;
  const album = more.album === undefined ? "初恋" : more.album;
  return {
    id,
    path: `/music/${title}.flac`,
    fileName: `${title}.flac`,
    title,
    artist,
    album,
    albumArtist: artist,
    genre: "J-Pop",
    year: 2018,
    trackNumber: id,
    discNumber: 1,
    durationMs: 61_000,
    codec: "FLAC",
    bitrateKbps: 900,
    sampleRateHz: 44_100,
    channels: 2,
    fileSize: 1000 + id,
    addedAt: id,
    missing: false,
    favorite: false,
    artworkKey: null,
    search: normalizeSearch([title, artist ?? "", album ?? ""].join("\n")),
    ...more,
  };
}

export function entry(id: number, title: string): QueueEntry {
  return {
    id,
    trackId: id,
    path: `/music/${title}.flac`,
    title,
    artist: "宇多田ヒカル",
    album: "初恋",
    durationMs: 61_000,
  };
}

export function playerState(more: Partial<PlayerState> = {}): PlayerState {
  return {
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
    ...more,
  };
}

type Handlers = Record<string, (args: Record<string, unknown>) => unknown>;

/** Stands in for the Rust side of Tauri IPC in jsdom. Records every call. */
export function fakeBackend(overrides: Handlers = {}) {
  const calls: Call[] = [];
  const nothing = () => null;
  const handlers: Handlers = {
    app_info: () => ({
      name: "AsthaMusicPlayer",
      version: "0.2.0",
      platform: "linux",
      dataDir: "/tmp/data",
      logDir: "/tmp/logs",
      schemaVersion: 2,
    }),
    library_stats: () => ({ trackCount: 0, totalDurationMs: 0 }),
    get_settings: () => ({}),
    set_setting: nothing,
    unicode_roundtrip: (args) => args["samples"],
    exit_app: nothing,
    list_tracks: () => [],
    list_folders: () => [],
    list_playlists: () => [],
    playlist_entries: () => [],
    recently_played: () => [],
    scan_status: () => ({
      running: false,
      folder: null,
      done: 0,
      total: 0,
      last: null,
      revision: 0,
    }),
    player_state: () => playerState(),
    player_queue: () => [],
    player_eq: () => ({ enabled: false, preampDb: 0, gainsDb: Array<number>(10).fill(0) }),
    player_command: () => playerState(),
    play_playlist: () => playerState(),
    open_files: () => playerState(),
    add_music_folder: nothing,
    remove_music_folder: nothing,
    rescan_library: nothing,
    cancel_scan: nothing,
    set_favorite: nothing,
    create_playlist: () => 1,
    rename_playlist: nothing,
    delete_playlist: nothing,
    add_to_playlist: nothing,
    save_queue_as_playlist: () => 1,
    remove_from_playlist: nothing,
    move_in_playlist: nothing,
    import_playlist: nothing,
    export_playlist: () => true,
    ...overrides,
  };
  mockIPC((cmd, payload) => {
    const args = (payload ?? {}) as Record<string, unknown>;
    calls.push({ cmd, args });
    const handler = handlers[cmd];
    if (!handler) throw new Error(`unexpected command ${cmd}`);
    return handler(args);
  });
  return {
    calls,
    /** Arguments of every call of `cmd`. */
    argsOf: (cmd: string) => calls.filter((c) => c.cmd === cmd).map((c) => c.args),
    /** The player requests sent so far. */
    requests: () => calls.filter((c) => c.cmd === "player_command").map((c) => c.args["request"]),
  };
}
