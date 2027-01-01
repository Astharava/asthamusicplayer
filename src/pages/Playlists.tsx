import { ArrowDown, ArrowUp, X } from "lucide-react";
import { useEffect, useState } from "react";
import { attempt, importPlaylist, newPlaylist } from "../app/actions";
import { ipc } from "../services/ipc";
import { useLibraryStore } from "../stores/libraryStore";
import { usePlayerStore } from "../stores/playerStore";
import { useUiStore } from "../stores/uiStore";
import type { Playlist, PlaylistEntry } from "../types/ipc";
import { formatDuration } from "../utils/format";
import { ViewHeading } from "./ViewHeading";

const BUTTON = "border border-line bg-secondary px-2 py-0.5 hover:border-muted disabled:text-disabled";

function Entries({ list }: { list: Playlist }) {
  const generation = useLibraryStore((s) => s.generation);
  const [entries, setEntries] = useState<PlaylistEntry[]>([]);

  useEffect(() => {
    let current = true;
    void attempt(async () => {
      const found = await ipc.playlistEntries(list.id);
      if (current) setEntries(found);
    });
    return () => { current = false; };
  }, [list.id, generation]);

  const change = (work: () => Promise<unknown>) =>
    void attempt(async () => {
      await work();
      await useLibraryStore.getState().reloadPlaylists();
    });

  const play = (start: number) =>
    void attempt(async () => {
      await usePlayerStore.getState().apply(await ipc.playPlaylist(list.id, start));
    });

  return (
    <div className="flex min-w-0 flex-1 flex-col">
      <div className="flex flex-wrap items-center gap-1 border-b border-line px-2 py-1">
        <h2 lang="ja" className="mr-auto truncate font-semibold">{list.name}</h2>
        <button type="button" className={BUTTON} disabled={entries.length === 0} onClick={() => { play(0); }}>Play</button>
        <button
          type="button"
          className={BUTTON}
          onClick={() => {
            useUiStore.getState().openDialog({
              kind: "name",
              title: "Rename playlist",
              confirmLabel: "Rename",
              initial: list.name,
              onSubmit: (name) => { change(() => ipc.renamePlaylist(list.id, name)); },
            });
          }}
        >
          Rename
        </button>
        <button type="button" className={BUTTON} onClick={() => void attempt(() => ipc.exportPlaylist(list.id, list.name))}>Export</button>
        <button
          type="button"
          className={BUTTON}
          onClick={() => {
            useUiStore.getState().openDialog({
              kind: "confirm",
              title: "Delete playlist",
              message: `Delete “${list.name}”? The music files are not affected.`,
              confirmLabel: "Delete",
              onSubmit: () => { change(() => ipc.deletePlaylist(list.id)); },
            });
          }}
        >
          Delete
        </button>
      </div>
      <div className="min-h-0 flex-1 overflow-auto">
        {entries.length === 0 ? (
          <p className="p-3 text-muted">This playlist is empty. Right-click tracks in the library to add them.</p>
        ) : (
          <table className="w-full table-fixed border-collapse text-left">
            <colgroup><col className="w-12" /><col /><col className="w-2/6" /><col className="w-16" /><col className="w-24" /></colgroup>
            <tbody>
              {entries.map((entry, index) => (
                <tr key={entry.id} onDoubleClick={() => { play(index); }} className={`hover:bg-secondary ${entry.missing ? "text-disabled" : ""}`}>
                  <td className="px-2 text-muted">{index + 1}</td>
                  <td className="truncate px-2" title={entry.path}>
                    <span lang="ja">{entry.title}</span>
                    {entry.missing && <span className="ml-2 text-xs text-danger">missing</span>}
                  </td>
                  <td lang="ja" className="truncate px-2 text-muted">{entry.artist}</td>
                  <td className="px-2 text-muted">{entry.durationMs === null ? "" : formatDuration(entry.durationMs)}</td>
                  <td className="whitespace-nowrap">
                    <button type="button" aria-label={`Move ${entry.title} up`} title="Move up" disabled={index === 0} className="p-1 disabled:text-disabled" onClick={() => { change(() => ipc.moveInPlaylist(list.id, index, index - 1)); }}><ArrowUp size={13} aria-hidden /></button>
                    <button type="button" aria-label={`Move ${entry.title} down`} title="Move down" disabled={index === entries.length - 1} className="p-1 disabled:text-disabled" onClick={() => { change(() => ipc.moveInPlaylist(list.id, index, index + 1)); }}><ArrowDown size={13} aria-hidden /></button>
                    <button type="button" aria-label={`Remove ${entry.title}`} title="Remove from playlist" className="p-1" onClick={() => { change(() => ipc.removeFromPlaylist(list.id, entry.id)); }}><X size={13} aria-hidden /></button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}

export function Playlists() {
  const playlists = useLibraryStore((s) => s.playlists);
  const [chosen, setChosen] = useState<number | null>(null);
  const list = playlists.find((p) => p.id === chosen);
  return (
    <>
      <ViewHeading title="Playlists" />
      <div className="flex gap-1 border-b border-line px-2 py-1">
        <button type="button" className={BUTTON} onClick={() => { newPlaylist(); }}>New playlist</button>
        <button type="button" className={BUTTON} onClick={() => void importPlaylist()}>Import M3U</button>
      </div>
      {playlists.length === 0 ? (
        <p className="p-3 text-muted">No playlists yet.</p>
      ) : (
        <div className="flex min-h-0 flex-1">
          <ul className="w-52 shrink-0 overflow-auto border-r border-line">
            {playlists.map((p) => (
              <li key={p.id}>
                <button type="button" aria-current={p.id === chosen} onClick={() => { setChosen(p.id); }} className="flex w-full gap-2 px-2 py-1 text-left hover:bg-secondary aria-[current=true]:bg-selection">
                  <span lang="ja" className="min-w-0 flex-1 truncate" title={p.name}>{p.name}</span>
                  <span className="text-muted">{p.count}</span>
                </button>
              </li>
            ))}
          </ul>
          {list ? <Entries key={list.id} list={list} /> : <p className="p-3 text-muted">Choose a playlist.</p>}
        </div>
      )}
    </>
  );
}
