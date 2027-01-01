import type { Track } from "../../types/ipc";
import { compareText } from "../../utils/search";

export type GroupKind = "albums" | "artists" | "genres" | "folders";

export interface Group {
  key: string;
  name: string;
  detail: string;
  artworkKey: string | null;
  tracks: Track[];
}

const folderOf = (path: string) => path.slice(0, Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")));

/** Album order: disc, then track number, then name. */
export function albumOrder(a: Track, b: Track): number {
  return (
    (a.discNumber ?? 1) - (b.discNumber ?? 1) ||
    (a.trackNumber ?? Infinity) - (b.trackNumber ?? Infinity) ||
    compareText(a.fileName, b.fileName)
  );
}

/** Artist, then album, then album order. */
export function libraryOrder(a: Track, b: Track): number {
  return (
    compareText(a.albumArtist ?? a.artist ?? "", b.albumArtist ?? b.artist ?? "") ||
    compareText(a.album ?? "", b.album ?? "") ||
    albumOrder(a, b)
  );
}

function describe(kind: GroupKind, track: Track) {
  switch (kind) {
    case "albums": {
      const artist = track.albumArtist ?? track.artist ?? "";
      return {
        key: JSON.stringify([track.album, track.album ? artist : ""]),
        name: track.album ?? "Unknown album",
        detail: track.album ? artist : "",
      };
    }
    case "artists": {
      const name = track.artist ?? "Unknown artist";
      return { key: name, name, detail: "" };
    }
    case "genres": {
      const name = track.genre ?? "Unknown genre";
      return { key: name, name, detail: "" };
    }
    case "folders": {
      const path = folderOf(track.path);
      return { key: path, name: folderOf(path) ? path.slice(folderOf(path).length + 1) : path, detail: path };
    }
  }
}

export function groupTracks(kind: GroupKind, tracks: Track[]): Group[] {
  const groups = new Map<string, Group>();
  for (const track of tracks) {
    const { key, name, detail } = describe(kind, track);
    let group = groups.get(key);
    if (!group) {
      group = { key, name, detail, artworkKey: null, tracks: [] };
      groups.set(key, group);
    }
    group.artworkKey ??= track.artworkKey;
    group.tracks.push(track);
  }
  const order = kind === "albums" ? albumOrder : kind === "folders" ? (a: Track, b: Track) => compareText(a.fileName, b.fileName) : libraryOrder;
  for (const group of groups.values()) group.tracks.sort(order);
  return [...groups.values()];
}
