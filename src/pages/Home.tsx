import { FolderPlus } from "lucide-react";
import { addFolder, openFiles } from "../app/actions";
import { Artwork } from "../components/common/Artwork";
import { groupTracks } from "../components/library/groups";
import { useAppStore } from "../stores/appStore";
import { useLayoutStore } from "../stores/layoutStore";
import { useLibraryStore } from "../stores/libraryStore";
import { usePlayerStore } from "../stores/playerStore";
import type { Track } from "../types/ipc";
import { formatDuration } from "../utils/format";
import { ViewHeading } from "./ViewHeading";

const SHOWN = 10;
const BUTTON = "flex items-center gap-2 border border-line bg-secondary px-3 py-1 hover:border-muted";

const play = (tracks: Track[], start: number) =>
  void usePlayerStore.getState().send({ type: "playTracks", ids: tracks.map((t) => t.id), start });

function TrackList({ title, tracks }: { title: string; tracks: Track[] }) {
  if (tracks.length === 0) return null;
  return (
    <section className="min-w-0">
      <h2 className="border-b border-line font-semibold">{title}</h2>
      <ul>
        {tracks.map((track, index) => (
          <li key={track.id}>
            <button type="button" onDoubleClick={() => { play(tracks, index); }} onKeyDown={(e) => { if (e.key === "Enter") play(tracks, index); }} className="flex w-full gap-2 px-1 text-left hover:bg-secondary" title={`${track.title}. Double-click to play.`}>
              <span lang="ja" className="min-w-0 flex-1 truncate">{track.title}</span>
              <span lang="ja" className="max-w-2/5 truncate text-muted">{track.artist}</span>
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}

export function Home() {
  const stats = useAppStore((s) => s.stats);
  const tracks = useLibraryStore((s) => s.tracks);
  const folders = useLibraryStore((s) => s.folders);
  const playlists = useLibraryStore((s) => s.playlists);
  const recentIds = useLibraryStore((s) => s.recent);
  const show = useLayoutStore((s) => s.show);

  const byId = new Map(tracks.map((t) => [t.id, t]));
  const present = tracks.filter((t) => !t.missing);
  const recentlyPlayed = recentIds.flatMap((id) => byId.get(id) ?? []).slice(0, SHOWN);
  const recentlyAdded = [...present].sort((a, b) => b.addedAt - a.addedAt || b.id - a.id).slice(0, SHOWN);
  const favorites = present.filter((t) => t.favorite).slice(0, SHOWN);
  const albums = groupTracks("albums", recentlyAdded.length ? [...present].sort((a, b) => b.addedAt - a.addedAt) : []).slice(0, 12);

  return (
    <>
      <ViewHeading title="Home" />
      <div className="min-h-0 flex-1 overflow-auto p-3">
        {tracks.length === 0 ? (
          <>
            <h2 className="font-semibold">{folders.length ? "No music found yet" : "Your library is empty"}</h2>
            <p className="text-muted">
              {folders.length
                ? "Supported formats are MP3, FLAC, WAV, OGG, M4A and AAC. A scan may still be running."
                : "Add the folder that holds your music. It stays on this computer and is never changed."}
            </p>
          </>
        ) : (
          <p className="text-muted">
            {stats?.trackCount ?? 0} tracks · total {formatDuration(stats?.totalDurationMs ?? 0)}
          </p>
        )}
        <div className="mt-2 flex gap-2">
          <button type="button" onClick={() => void addFolder()} className={BUTTON}>
            <FolderPlus size={15} aria-hidden />
            Add music folder
          </button>
          <button type="button" onClick={() => void openFiles()} className={BUTTON}>Open files</button>
        </div>

        <div className="mt-4 grid grid-cols-[repeat(auto-fit,minmax(15rem,1fr))] gap-4">
          <TrackList title="Recently played" tracks={recentlyPlayed} />
          <TrackList title="Recently added" tracks={recentlyAdded} />
          <TrackList title="Favourites" tracks={favorites} />
        </div>

        {albums.length > 0 && (
          <section className="mt-4">
            <h2 className="border-b border-line font-semibold">Albums</h2>
            <div className="mt-2 flex flex-wrap gap-3">
              {albums.map((album) => (
                <button key={album.key} type="button" title={`${album.name}. Click to play.`} onClick={() => { play(album.tracks, 0); }} className="w-24 text-left">
                  <Artwork artworkKey={album.artworkKey} size={96} />
                  <span lang="ja" className="block truncate text-xs">{album.name}</span>
                  <span lang="ja" className="block truncate text-xs text-muted">{album.detail}</span>
                </button>
              ))}
            </div>
          </section>
        )}

        {playlists.length > 0 && (
          <section className="mt-4">
            <h2 className="border-b border-line font-semibold">Playlists</h2>
            <div className="mt-2 flex flex-wrap gap-2">
              {playlists.map((list) => (
                <button key={list.id} type="button" onClick={() => { show("playlists"); }} className={BUTTON}>
                  <span lang="ja">{list.name}</span>
                  <span className="text-muted">{list.count}</span>
                </button>
              ))}
            </div>
          </section>
        )}
      </div>
    </>
  );
}
