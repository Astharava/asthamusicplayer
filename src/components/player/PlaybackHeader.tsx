import { Disc3, ListOrdered, Play, Repeat, Shuffle, SkipBack, SkipForward, Square, Volume2 } from "lucide-react";
import { useLayoutStore } from "../../stores/layoutStore";
import { IconButton } from "../common/IconButton";

const NOT_YET = "playback is not available in this version yet";

export function PlaybackHeader() {
  const queueVisible = useLayoutStore((s) => s.queueVisible);
  const toggleQueue = useLayoutStore((s) => s.toggleQueue);
  return (
    <header className="flex gap-3 border-b border-line bg-secondary p-2">
      <div role="img" aria-label="No artwork" className="flex size-22 shrink-0 items-center justify-center border border-line bg-window text-disabled">
        <Disc3 size={40} strokeWidth={1.25} aria-hidden />
      </div>
      <div className="flex min-w-0 flex-1 flex-col justify-between">
        <div className="min-w-0">
          <p className="truncate text-sm font-semibold">No track loaded</p>
          <p className="truncate text-xs text-muted">No artist · No album</p>
        </div>
        <div className="flex items-center gap-2 text-xs text-muted">
          <span>0:00</span>
          <input type="range" aria-label="Seek" disabled value={0} readOnly className="flex-1 accent-accent-visible" />
          <span>0:00</span>
        </div>
        <div className="flex items-center gap-1">
          <IconButton label="Previous" icon={SkipBack} unavailable={NOT_YET} />
          <IconButton label="Play" icon={Play} unavailable={NOT_YET} />
          <IconButton label="Stop" icon={Square} unavailable={NOT_YET} />
          <IconButton label="Next" icon={SkipForward} unavailable={NOT_YET} />
          <span className="w-2" />
          <IconButton label="Shuffle" icon={Shuffle} unavailable={NOT_YET} />
          <IconButton label="Repeat" icon={Repeat} unavailable={NOT_YET} />
          <IconButton label="Queue" icon={ListOrdered} pressed={queueVisible} onClick={toggleQueue} />
          <Volume2 size={15} aria-hidden className="ml-auto text-disabled" />
          <input type="range" aria-label="Volume" disabled value={100} readOnly className="w-28 accent-accent-visible" />
        </div>
      </div>
    </header>
  );
}
