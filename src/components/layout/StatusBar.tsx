import { useAppStore } from "../../stores/appStore";
import { formatDuration } from "../../utils/format";

export function StatusBar() {
  const status = useAppStore((s) => s.status);
  const info = useAppStore((s) => s.info);
  const stats = useAppStore((s) => s.stats);
  const backend = {
    connecting: "Starting…",
    ready: `Database ready (schema ${info?.schemaVersion ?? "?"})`,
    error: "Database unavailable",
  }[status];
  return (
    <footer className="flex items-center gap-4 border-t border-line bg-toolbar px-2 py-0.5 text-xs text-muted">
      <span>{backend}</span>
      {stats && (
        <>
          <span>{stats.trackCount} tracks</span>
          <span>Total {formatDuration(stats.totalDurationMs)}</span>
        </>
      )}
      <input
        type="search"
        disabled
        aria-label="Quick search"
        placeholder="Search is not available yet"
        className="ml-auto w-56 border border-line bg-window px-2 text-primary placeholder:text-disabled"
      />
    </footer>
  );
}
