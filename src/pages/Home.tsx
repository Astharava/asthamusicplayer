import { FolderPlus } from "lucide-react";
import { useAppStore } from "../stores/appStore";
import { formatDuration } from "../utils/format";
import { ViewHeading } from "./ViewHeading";

export function Home() {
  const stats = useAppStore((s) => s.stats);
  return (
    <>
      <ViewHeading title="Home" />
      <div className="min-h-0 flex-1 overflow-auto p-3">
        <h2 className="font-semibold">Your library is empty</h2>
        <p className="text-muted">Your music stays on this computer. Adding folders is not available in this version yet.</p>
        <button type="button" disabled className="mt-2 flex items-center gap-2 border border-line bg-secondary px-3 py-1 text-disabled">
          <FolderPlus size={15} aria-hidden />
          Add music folder
        </button>
        {stats && (
          <dl className="mt-4 grid w-64 grid-cols-2 border-t border-line pt-2">
            <dt className="text-muted">Tracks</dt>
            <dd>{stats.trackCount}</dd>
            <dt className="text-muted">Total duration</dt>
            <dd>{formatDuration(stats.totalDurationMs)}</dd>
          </dl>
        )}
      </div>
    </>
  );
}
