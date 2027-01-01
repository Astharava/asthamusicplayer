import type { Track } from "../../types/ipc";
import { formatDuration } from "../../utils/format";

export interface Column {
  id: string;
  label: string;
  width: number;
  /** Hidden until chosen from the header's menu. */
  optional?: boolean;
  text: (track: Track) => string;
  /** What to sort by; `null` sorts last. */
  value: (track: Track) => string | number | null;
}

const text = (id: string, label: string, width: number, get: (t: Track) => string | null, optional = false): Column => ({
  id, label, width, optional,
  text: (t) => get(t) ?? "",
  value: get,
});

const number = (
  id: string,
  label: string,
  width: number,
  get: (t: Track) => number | null,
  show: (value: number) => string = String,
  optional = false,
): Column => ({
  id, label, width, optional,
  text: (t) => {
    const value = get(t);
    return value === null ? "" : show(value);
  },
  value: get,
});

export const COLUMNS: Column[] = [
  number("trackNumber", "#", 40, (t) => t.trackNumber),
  text("fileName", "File name", 150, (t) => t.fileName),
  text("title", "Title", 190, (t) => t.title),
  text("artist", "Artist", 130, (t) => t.artist),
  text("album", "Album", 130, (t) => t.album),
  number("durationMs", "Duration", 70, (t) => t.durationMs, formatDuration),
  text("codec", "Format", 62, (t) => t.codec),
  number("bitrateKbps", "Bitrate", 80, (t) => t.bitrateKbps, (v) => `${v} kbps`),
  text("albumArtist", "Album artist", 180, (t) => t.albumArtist, true),
  text("genre", "Genre", 120, (t) => t.genre, true),
  number("year", "Year", 60, (t) => t.year, String, true),
  number("addedAt", "Date added", 110, (t) => t.addedAt, (v) => new Date(v * 1000).toLocaleDateString(), true),
];
