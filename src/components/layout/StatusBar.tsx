import { attempt } from "../../app/actions";
import { ipc } from "../../services/ipc";
import { useAppStore } from "../../stores/appStore";
import { useLayoutStore } from "../../stores/layoutStore";
import { useLibraryStore } from "../../stores/libraryStore";
import { useUiStore } from "../../stores/uiStore";
import { formatDuration } from "../../utils/format";

/** Views whose contents the search box filters. */
const SEARCHABLE = ["all", "songs", "albums", "artists", "genres", "folders"];

export function StatusBar() {
  const status = useAppStore((s) => s.status);
  const stats = useAppStore((s) => s.stats);
  const scan = useLibraryStore((s) => s.scan);
  const query = useUiStore((s) => s.query);
  const setQuery = useUiStore((s) => s.setQuery);
  const backend = { connecting: "Starting…", ready: "Ready", error: "Database unavailable" }[status];

  const search = (value: string) => {
    setQuery(value);
    // Typing anywhere else shows the results.
    const { view, show } = useLayoutStore.getState();
    if (value.trim() && !SEARCHABLE.includes(view)) show("all");
  };

  return (
    <footer className="flex items-center gap-4 border-t border-line bg-toolbar px-2 py-0.5 text-xs text-muted">
      <span>{backend}</span>
      {stats && (
        <>
          <span>{stats.trackCount} tracks</span>
          <span>Total {formatDuration(stats.totalDurationMs)}</span>
        </>
      )}
      {scan?.running && (
        <span className="flex items-center gap-2">
          <span>{scan.total ? `Scanning ${scan.done} of ${scan.total}` : "Scanning…"}</span>
          <button type="button" onClick={() => void attempt(() => ipc.cancelScan())} className="border border-line bg-secondary px-2 hover:border-muted">
            Cancel scan
          </button>
        </span>
      )}
      <input
        id="quick-search"
        type="search"
        aria-label="Quick search"
        placeholder="Search (Ctrl+F)"
        value={query}
        onChange={(event) => { search(event.target.value); }}
        onKeyDown={(event) => { if (event.key === "Escape") search(""); }}
        className="ml-auto w-56 border border-line bg-window px-2 text-primary placeholder:text-muted"
      />
    </footer>
  );
}
