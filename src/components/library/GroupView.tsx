import { ChevronLeft } from "lucide-react";
import { useState } from "react";
import type { Track } from "../../types/ipc";
import { compareText } from "../../utils/search";
import { Artwork } from "../common/Artwork";
import { TrackTable } from "./TrackTable";
import { groupTracks, type GroupKind } from "./groups";

const NOUNS: Record<GroupKind, string> = { albums: "albums", artists: "artists", genres: "genres", folders: "folders" };

/** Albums, artists, genres or folders: a list of groups, then one group's tracks. */
export function GroupView({ kind, tracks }: { kind: GroupKind; tracks: Track[] }) {
  const [open, setOpen] = useState<string | null>(null);
  const groups = groupTracks(kind, tracks).sort((a, b) => compareText(a.name, b.name));
  const group = groups.find((g) => g.key === open);

  if (group) {
    return (
      <>
        <div className="flex items-center gap-2 border-b border-line px-2 py-1">
          <button type="button" onClick={() => { setOpen(null); }} className="flex items-center gap-1 border border-line bg-secondary px-2 hover:border-muted">
            <ChevronLeft size={14} aria-hidden />
            All {NOUNS[kind]}
          </button>
          <span lang="ja" className="truncate font-semibold" title={group.name}>{group.name}</span>
        </div>
        <TrackTable key={group.key} tracks={group.tracks} />
      </>
    );
  }
  if (groups.length === 0) return <p className="p-3 text-muted">No {NOUNS[kind]} to show.</p>;
  return (
    <ul className="min-h-0 flex-1 overflow-auto">
      {groups.map((g) => (
        <li key={g.key} className="border-b border-line" style={{ contentVisibility: "auto", containIntrinsicSize: "44px" }}>
          <button type="button" onClick={() => { setOpen(g.key); }} className="flex w-full items-center gap-3 px-2 py-1 text-left hover:bg-secondary">
            {kind === "albums" && <Artwork artworkKey={g.artworkKey} size={36} />}
            <span className="min-w-0 flex-1">
              <span lang="ja" className="block truncate" title={g.name}>{g.name}</span>
              {g.detail && <span lang="ja" className="block truncate text-xs text-muted">{g.detail}</span>}
            </span>
            <span className="text-xs text-muted">{g.tracks.length} {g.tracks.length === 1 ? "track" : "tracks"}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}
