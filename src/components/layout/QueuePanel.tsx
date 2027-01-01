import { ListPlus, Trash2, X } from "lucide-react";
import { useRef, useState, type PointerEvent } from "react";
import { saveQueue } from "../../app/actions";
import { useLayoutStore } from "../../stores/layoutStore";
import { usePlayerStore } from "../../stores/playerStore";
import { useUiStore } from "../../stores/uiStore";
import { IconButton } from "../common/IconButton";

export function QueuePanel() {
  const queue = usePlayerStore((s) => s.queue);
  const currentId = usePlayerStore((s) => s.state.current?.id);
  const send = usePlayerStore((s) => s.send);
  const width = useLayoutStore((s) => s.queueWidth);
  const [drag, setDrag] = useState<{ from: number; to: number } | null>(null);
  const dragging = useRef<{ from: number; to: number } | null>(null);

  const startDrag = (event: PointerEvent, index: number) => {
    if (event.button !== 0 || (event.target as HTMLElement).closest("button")) return;
    dragging.current = { from: index, to: index };
    const stop = () => {
      window.removeEventListener("pointerup", stop);
      const moved = dragging.current;
      dragging.current = null;
      setDrag(null);
      if (moved && moved.from !== moved.to) void send({ type: "moveEntry", from: moved.from, to: moved.to });
    };
    window.addEventListener("pointerup", stop);
  };

  const dragOver = (index: number) => {
    if (!dragging.current) return;
    dragging.current = { ...dragging.current, to: index };
    setDrag(dragging.current);
  };

  const startResize = (event: PointerEvent) => {
    event.preventDefault();
    const start = event.clientX;
    const { setQueueWidth, saveQueueWidth } = useLayoutStore.getState();
    const move = (e: globalThis.PointerEvent) => { setQueueWidth(width + start - e.clientX); };
    const stop = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", stop);
      saveQueueWidth();
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", stop);
  };

  return (
    <aside aria-label="Queue" className="relative flex shrink-0 flex-col border-l border-line bg-main" style={{ width }}>
      <span aria-hidden onPointerDown={startResize} className="absolute top-0 left-0 h-full w-1 cursor-col-resize hover:bg-accent-visible" />
      <div className="flex items-center gap-1 border-b border-line bg-toolbar px-2 py-0.5">
        <h2 className="mr-auto font-semibold">Queue</h2>
        <IconButton label="Save queue as playlist" icon={ListPlus} unavailable={queue.length ? undefined : "the queue is empty"} onClick={saveQueue} />
        <IconButton label="Clear queue" icon={Trash2} unavailable={queue.length ? undefined : "the queue is empty"} onClick={() => void send({ type: "clearQueue" })} />
      </div>
      {queue.length === 0 ? (
        <p className="px-2 py-2 text-muted">The queue is empty. Double-click a track to play.</p>
      ) : (
        <ul className="min-h-0 flex-1 overflow-auto">
          {queue.map((entry, index) => (
            <li
              key={entry.id}
              aria-current={entry.id === currentId ? "true" : undefined}
              onDoubleClick={() => void send({ type: "playEntry", id: entry.id })}
              onPointerDown={(event) => { startDrag(event, index); }}
              onPointerEnter={() => { dragOver(index); }}
              onContextMenu={(event) => {
                event.preventDefault();
                useUiStore.getState().openMenu(event.clientX, event.clientY, [
                  { label: "Play", run: () => void send({ type: "playEntry", id: entry.id }) },
                  ...(index > 0 ? [{ label: "Move up", run: () => void send({ type: "moveEntry", from: index, to: index - 1 }) }] : []),
                  ...(index < queue.length - 1 ? [{ label: "Move down", run: () => void send({ type: "moveEntry", from: index, to: index + 1 }) }] : []),
                  { label: "Remove from queue", run: () => void send({ type: "removeEntry", id: entry.id }) },
                ]);
              }}
              style={{ contentVisibility: "auto", containIntrinsicSize: "42px" }}
              className={`flex items-center gap-1 border-b border-line py-0.5 pr-1 pl-2 hover:bg-secondary aria-[current=true]:bg-selection ${drag?.to === index ? "outline outline-accent-visible" : ""}`}
            >
              <div className="min-w-0 flex-1">
                <p lang="ja" className="truncate" title={entry.title}>{entry.title}</p>
                <p lang="ja" className="truncate text-xs text-muted">{entry.artist ?? "Unknown artist"}</p>
              </div>
              <button
                type="button"
                aria-label={`Remove ${entry.title}`}
                title="Remove from queue"
                onClick={() => void send({ type: "removeEntry", id: entry.id })}
                className="p-1 text-muted hover:text-primary"
              >
                <X size={13} aria-hidden />
              </button>
            </li>
          ))}
        </ul>
      )}
    </aside>
  );
}
