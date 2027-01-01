import {
  ListOrdered, Pause, Play, Repeat, Repeat1, Shuffle, SkipBack, SkipForward, SlidersVertical, Square, Volume2, VolumeX,
} from "lucide-react";
import { useState } from "react";
import { useLayoutStore } from "../../stores/layoutStore";
import { useLibraryStore } from "../../stores/libraryStore";
import { usePlayerStore } from "../../stores/playerStore";
import type { RepeatMode } from "../../types/ipc";
import { formatDuration } from "../../utils/format";
import { Artwork } from "../common/Artwork";
import { IconButton } from "../common/IconButton";

const NEXT_REPEAT: Record<RepeatMode, RepeatMode> = { off: "all", all: "one", one: "off" };

export function PlaybackHeader() {
  const queueVisible = useLayoutStore((s) => s.queueVisible);
  const toggleQueue = useLayoutStore((s) => s.toggleQueue);
  const view = useLayoutStore((s) => s.view);
  const show = useLayoutStore((s) => s.show);
  const state = usePlayerStore((s) => s.state);
  const queued = usePlayerStore((s) => s.queue.length);
  const send = usePlayerStore((s) => s.send);
  const artworkKey = useLibraryStore((s) => s.tracks.find((t) => t.path === state.current?.path)?.artworkKey ?? null);
  // Where the seek handle is while being dragged.
  const [dragged, setDragged] = useState<number | null>(null);

  const { current, status } = state;
  const empty = !current && queued === 0;
  const unavailable = empty ? "add or open some music first" : undefined;
  const duration = state.durationMs ?? 0;
  const position = dragged ?? state.positionMs;
  const playing = status === "playing";

  const commitSeek = () => {
    if (dragged === null) return;
    setDragged(null);
    void send({ type: "seek", ms: dragged });
  };

  return (
    <header className="flex gap-3 border-b border-line bg-secondary p-2">
      <Artwork artworkKey={artworkKey} size={88} />
      <div className="flex min-w-0 flex-1 flex-col justify-between">
        <div className="min-w-0">
          <p lang="ja" className="truncate text-sm font-semibold" title={current?.title}>{current?.title ?? "No track loaded"}</p>
          <p lang="ja" className="truncate text-xs text-muted">
            {current ? `${current.artist ?? "Unknown artist"} · ${current.album ?? "Unknown album"}` : "No artist · No album"}
          </p>
        </div>
        <div className="flex items-center gap-2 text-xs text-muted tabular-nums">
          <span>{formatDuration(position)}</span>
          <input
            type="range"
            aria-label="Seek"
            disabled={status === "stopped" || duration === 0}
            min={0}
            max={duration}
            step={1000}
            value={Math.min(position, duration)}
            onChange={(event) => { setDragged(Number(event.target.value)); }}
            onPointerUp={commitSeek}
            onKeyUp={commitSeek}
            onBlur={commitSeek}
            className="min-w-0 flex-1 accent-accent-visible"
          />
          <span>{formatDuration(duration)}</span>
        </div>
        <div className="flex items-center gap-1">
          <IconButton label="Previous" icon={SkipBack} unavailable={unavailable} onClick={() => void send({ type: "previous" })} />
          <IconButton label={playing ? "Pause" : "Play"} icon={playing ? Pause : Play} unavailable={unavailable} onClick={() => void send({ type: "toggle" })} />
          <IconButton label="Stop" icon={Square} unavailable={unavailable} onClick={() => void send({ type: "stop" })} />
          <IconButton label="Next" icon={SkipForward} unavailable={unavailable} onClick={() => void send({ type: "next" })} />
          <span className="w-2" />
          <IconButton label="Shuffle" icon={Shuffle} pressed={state.shuffle} onClick={() => void send({ type: "setShuffle", shuffle: !state.shuffle })} />
          <IconButton
            label={`Repeat: ${state.repeat}`}
            icon={state.repeat === "one" ? Repeat1 : Repeat}
            pressed={state.repeat !== "off"}
            onClick={() => void send({ type: "setRepeat", repeat: NEXT_REPEAT[state.repeat] })}
          />
          <IconButton label="Queue" icon={ListOrdered} pressed={queueVisible} onClick={toggleQueue} />
          <IconButton label="Equalizer" icon={SlidersVertical} pressed={view === "equalizer"} onClick={() => { show("equalizer"); }} />
          <span className="ml-auto" />
          <IconButton label="Mute" icon={state.muted ? VolumeX : Volume2} pressed={state.muted} onClick={() => void send({ type: "setMuted", muted: !state.muted })} />
          <input
            type="range"
            aria-label="Volume"
            min={0}
            max={100}
            value={Math.round(state.volume * 100)}
            onChange={(event) => void send({ type: "setVolume", volume: Number(event.target.value) / 100 })}
            className="w-28 accent-accent-visible"
          />
        </div>
      </div>
    </header>
  );
}
