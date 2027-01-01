import { ChevronDown, ChevronUp } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from "react";
import { addToPlaylist, newPlaylist, setFavorite } from "../../app/actions";
import { useLibraryStore } from "../../stores/libraryStore";
import { usePlayerStore } from "../../stores/playerStore";
import { useUiStore, type MenuEntry } from "../../stores/uiStore";
import type { Track } from "../../types/ipc";
import { compareText } from "../../utils/search";
import { COLUMNS, type Column } from "./columns";
import { useTableStore } from "./tableStore";

const ROW_HEIGHT = 26;
/** Rows drawn beyond the visible ones. */
const OVERSCAN = 12;
/** Used before the table has been measured. */
const ASSUMED_HEIGHT = 600;

export interface Sort {
  column: string;
  descending: boolean;
}

function sortTracks(tracks: Track[], sort: Sort | null): Track[] {
  const column = COLUMNS.find((c) => c.id === sort?.column);
  if (!sort || !column) return tracks;
  const direction = sort.descending ? -1 : 1;
  return [...tracks].sort((a, b) => {
    const left = column.value(a);
    const right = column.value(b);
    // Empty values stay at the bottom whichever way the column is sorted.
    if (left === null || right === null) return Number(left === null) - Number(right === null);
    const order = typeof left === "number" && typeof right === "number"
      ? left - right
      : compareText(String(left), String(right));
    return order * direction;
  });
}

interface Props {
  tracks: Track[];
  initialSort?: Sort;
  emptyText?: string;
}

export function TrackTable({ tracks, initialSort, emptyText = "No tracks indexed." }: Props) {
  const hidden = useTableStore((s) => s.hidden);
  const widths = useTableStore((s) => s.widths);
  const playingPath = usePlayerStore((s) => s.state.current?.path);
  const [sort, setSort] = useState<Sort | null>(initialSort ?? null);
  const [selected, setSelected] = useState<ReadonlySet<number>>(new Set());
  const [cursor, setCursor] = useState<number | null>(null);
  const [anchor, setAnchor] = useState<number | null>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [height, setHeight] = useState(ASSUMED_HEIGHT);
  const scroller = useRef<HTMLDivElement>(null);
  const table = useRef<HTMLTableElement>(null);

  useEffect(() => {
    const element = scroller.current;
    if (!element) return;
    const measure = () => { setHeight(element.clientHeight || ASSUMED_HEIGHT); };
    measure();
    window.addEventListener("resize", measure);
    return () => { window.removeEventListener("resize", measure); };
  }, []);

  const rows = sortTracks(tracks, sort);
  const columns = COLUMNS.filter((c) => !hidden.includes(c.id));
  const widthOf = (column: Column) => widths[column.id] ?? column.width;

  const first = Math.max(0, Math.min(Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN, rows.length - 1));
  const last = Math.min(rows.length, first + Math.ceil(height / ROW_HEIGHT) + OVERSCAN * 2);

  const play = (index: number) => {
    void usePlayerStore.getState().send({ type: "playTracks", ids: rows.map((t) => t.id), start: index });
  };

  /** Selected tracks in the order shown. */
  const chosen = (ids: ReadonlySet<number>) => rows.filter((t) => ids.has(t.id)).map((t) => t.id);

  const select = (index: number, extend: boolean, toggle: boolean) => {
    const track = rows[index];
    if (!track) return;
    const from = rows.findIndex((t) => t.id === anchor);
    if (extend && from >= 0) {
      const [low, high] = from < index ? [from, index] : [index, from];
      setSelected(new Set(rows.slice(low, high + 1).map((t) => t.id)));
    } else if (toggle) {
      const next = new Set(selected);
      if (!next.delete(track.id)) next.add(track.id);
      setSelected(next);
      setAnchor(track.id);
    } else {
      setSelected(new Set([track.id]));
      setAnchor(track.id);
    }
    setCursor(track.id);
  };

  const reveal = (index: number) => {
    const element = scroller.current;
    if (!element) return;
    const head = ROW_HEIGHT;
    const top = index * ROW_HEIGHT;
    if (top < element.scrollTop) element.scrollTop = top;
    else if (top + ROW_HEIGHT + head > element.scrollTop + height) element.scrollTop = top + ROW_HEIGHT + head - height;
  };

  const contextMenu = (event: MouseEvent, track: Track) => {
    event.preventDefault();
    const ids = selected.has(track.id) ? chosen(selected) : [track.id];
    if (!selected.has(track.id)) select(rows.indexOf(track), false, false);
    const send = usePlayerStore.getState().send;
    const items: MenuEntry[] = [
      { label: "Play", run: () => { play(rows.indexOf(track)); } },
      { label: "Play next", run: () => void send({ type: "playNextTracks", ids }) },
      { label: "Add to queue", run: () => void send({ type: "appendTracks", ids }) },
      {
        label: track.favorite ? "Remove from favourites" : "Add to favourites",
        run: () => void setFavorite(ids, !track.favorite),
      },
      ...useLibraryStore.getState().playlists.map((list) => ({
        label: `Add to “${list.name}”`,
        run: () => void addToPlaylist(list.id, ids),
      })),
      { label: "New playlist with selection…", run: () => { newPlaylist(ids); } },
    ];
    useUiStore.getState().openMenu(event.clientX, event.clientY, items);
  };

  const columnMenu = (event: MouseEvent) => {
    event.preventDefault();
    const { toggle } = useTableStore.getState();
    useUiStore.getState().openMenu(
      event.clientX,
      event.clientY,
      COLUMNS.map((c) => ({
        label: `${hidden.includes(c.id) ? "Show" : "Hide"} ${c.label}`,
        run: () => { toggle(c.id); },
      })),
    );
  };

  const startResize = (event: PointerEvent, column: Column) => {
    event.preventDefault();
    const start = event.clientX;
    const width = widthOf(column);
    const { resize, save } = useTableStore.getState();
    const move = (e: globalThis.PointerEvent) => { resize(column.id, width + e.clientX - start); };
    const stop = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", stop);
      save();
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", stop);
  };

  const onKeyDown = (event: KeyboardEvent) => {
    if ((event.target as HTMLElement).closest("thead")) return;
    const at = rows.findIndex((t) => t.id === cursor);
    const page = Math.max(1, Math.floor(height / ROW_HEIGHT) - 2);
    const steps: Record<string, number> = {
      ArrowUp: at - 1,
      ArrowDown: at + 1,
      PageUp: at - page,
      PageDown: at + page,
      Home: 0,
      End: rows.length - 1,
    };
    const step = steps[event.key];
    if (step !== undefined) {
      const next = Math.max(0, Math.min(rows.length - 1, step));
      select(next, event.shiftKey, false);
      reveal(next);
    } else if (event.key === "Enter" && at >= 0) {
      play(at);
    } else if (event.key === "a" && (event.ctrlKey || event.metaKey)) {
      setSelected(new Set(rows.map((t) => t.id)));
    } else if (event.key === "Escape") {
      setSelected(new Set());
    } else {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
  };

  return (
    <div
      ref={scroller}
      className="min-h-0 flex-1 overflow-auto"
      onScroll={(event) => { setScrollTop(event.currentTarget.scrollTop); }}
    >
      <table
        ref={table}
        role="grid"
        aria-label="Tracks"
        aria-multiselectable="true"
        aria-rowcount={rows.length + 1}
        tabIndex={0}
        onKeyDown={onKeyDown}
        className="min-w-full cursor-default table-fixed border-collapse text-left select-none"
        style={{ width: columns.reduce((sum, c) => sum + widthOf(c), 0) }}
      >
        <colgroup>
          {columns.map((c) => <col key={c.id} style={{ width: widthOf(c) }} />)}
        </colgroup>
        <thead className="sticky top-0 bg-toolbar text-xs text-muted">
          <tr role="row" onContextMenu={columnMenu}>
            {columns.map((c) => (
              <th
                key={c.id}
                scope="col"
                aria-sort={sort?.column === c.id ? (sort.descending ? "descending" : "ascending") : undefined}
                className="relative border-r border-b border-line p-0 font-semibold"
              >
                <button
                  type="button"
                  onClick={() => { setSort({ column: c.id, descending: sort?.column === c.id && !sort.descending }); }}
                  className="block w-full truncate px-2 py-1 text-left hover:text-primary"
                >
                  {c.label}
                  {sort?.column === c.id &&
                    (sort.descending ? <ChevronDown size={12} className="ml-1 inline" aria-hidden /> : <ChevronUp size={12} className="ml-1 inline" aria-hidden />)}
                </button>
                <span
                  aria-hidden
                  onPointerDown={(event) => { startResize(event, c); }}
                  className="absolute top-0 right-0 h-full w-1.5 cursor-col-resize hover:bg-accent-visible"
                />
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.length === 0 && (
            <tr role="row">
              <td role="gridcell" colSpan={columns.length} className="px-2 py-2 text-muted">{emptyText}</td>
            </tr>
          )}
          {first > 0 && <tr aria-hidden style={{ height: first * ROW_HEIGHT }} />}
          {rows.slice(first, last).map((track, offset) => (
            <tr
              key={track.id}
              role="row"
              aria-rowindex={first + offset + 2}
              aria-selected={selected.has(track.id)}
              onClick={(event) => {
                table.current?.focus({ preventScroll: true });
                select(first + offset, event.shiftKey, event.ctrlKey || event.metaKey);
              }}
              onDoubleClick={() => { play(first + offset); }}
              onContextMenu={(event) => { contextMenu(event, track); }}
              className={`hover:bg-secondary aria-selected:bg-selection ${track.missing ? "text-disabled" : ""}`}
              style={{ height: ROW_HEIGHT }}
            >
              {columns.map((c) => (
                <td
                  key={c.id}
                  role="gridcell"
                  className={`truncate px-2 ${playingPath === track.path && c.id === "title" ? "text-accent-visible" : ""}`}
                  title={c.text(track)}
                >
                  <span lang="ja">{c.text(track)}</span>
                  {c.id === "title" && track.missing && <span className="ml-2 text-xs text-danger">missing</span>}
                </td>
              ))}
            </tr>
          ))}
          {last < rows.length && <tr aria-hidden style={{ height: (rows.length - last) * ROW_HEIGHT }} />}
        </tbody>
      </table>
    </div>
  );
}
