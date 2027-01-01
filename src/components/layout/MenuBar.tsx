import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { addFolder, attempt, importPlaylist, newPlaylist, openFiles, rescan } from "../../app/actions";
import { ipc } from "../../services/ipc";
import { useLayoutStore } from "../../stores/layoutStore";
import { usePlayerStore } from "../../stores/playerStore";
import type { PlayerRequest } from "../../types/ipc";

interface MenuItem {
  label: string;
  run: () => void;
}

function useMenus(): { label: string; items: MenuItem[] }[] {
  const { show, toggleSidebar, toggleQueue, restoreDefaults } = useLayoutStore.getState();
  const send = (request: PlayerRequest) => () => void usePlayerStore.getState().send(request);
  const focusSearch = () => { document.getElementById("quick-search")?.focus(); };
  return [
    {
      label: "File",
      items: [
        { label: "Open files…", run: () => void openFiles() },
        { label: "Add music folder…", run: () => void addFolder() },
        { label: "Import playlist…", run: () => void importPlaylist() },
        { label: "Exit", run: () => void attempt(() => ipc.exitApp()) },
      ],
    },
    {
      label: "Edit",
      items: [
        { label: "Search", run: focusSearch },
        { label: "New playlist…", run: () => { newPlaylist(); } },
      ],
    },
    {
      label: "View",
      items: [
        { label: "Toggle sidebar", run: toggleSidebar },
        { label: "Toggle queue panel", run: toggleQueue },
        { label: "Restore default layout", run: restoreDefaults },
      ],
    },
    {
      label: "Playback",
      items: [
        { label: "Play or pause", run: send({ type: "toggle" }) },
        { label: "Stop", run: send({ type: "stop" }) },
        { label: "Previous track", run: send({ type: "previous" }) },
        { label: "Next track", run: send({ type: "next" }) },
      ],
    },
    { label: "Library", items: [{ label: "Rescan folders", run: () => void rescan() }] },
    {
      label: "Tools",
      items: [
        { label: "Equalizer", run: () => { show("equalizer"); } },
        { label: "Settings", run: () => { show("settings"); } },
      ],
    },
    {
      label: "Help",
      items: [
        { label: "Japanese text check", run: () => { show("textCheck"); } },
        { label: "About", run: () => { show("settings"); } },
      ],
    },
  ];
}

export function MenuBar() {
  const menus = useMenus();
  const [open, setOpen] = useState<number | null>(null);
  const bar = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (open === null) return;
    const close = (event: PointerEvent) => {
      if (!bar.current?.contains(event.target as Node)) setOpen(null);
    };
    document.addEventListener("pointerdown", close);
    bar.current?.querySelector<HTMLElement>('[role="menu"] [role="menuitem"]')?.focus();
    return () => { document.removeEventListener("pointerdown", close); };
  }, [open]);

  const trigger = (index: number) => bar.current?.querySelectorAll<HTMLElement>("[data-trigger]")[index];

  const onKeyDown = (event: KeyboardEvent, index: number) => {
    const move = (to: number) => {
      const next = (to + menus.length) % menus.length;
      trigger(next)?.focus();
      if (open !== null) setOpen(next);
    };
    const items = [...(bar.current?.querySelectorAll<HTMLElement>('[role="menu"] [role="menuitem"]') ?? [])];
    const at = items.indexOf(document.activeElement as HTMLElement);
    switch (event.key) {
      case "ArrowRight": move(index + 1); break;
      case "ArrowLeft": move(index - 1); break;
      case "ArrowDown":
        if (open === null) setOpen(index);
        else items[(at + 1) % items.length]?.focus();
        break;
      case "ArrowUp": items[(at <= 0 ? items.length : at) - 1]?.focus(); break;
      case "Escape": setOpen(null); trigger(index)?.focus(); break;
      default: return;
    }
    event.preventDefault();
    event.stopPropagation();
  };

  return (
    <div ref={bar} role="menubar" aria-label="Application" className="flex border-b border-line bg-toolbar px-1">
      {menus.map((menu, index) => (
        <div key={menu.label} className="relative" onKeyDown={(e) => { onKeyDown(e, index); }}>
          <button
            type="button"
            role="menuitem"
            data-trigger
            aria-haspopup="menu"
            aria-expanded={open === index}
            onClick={() => { setOpen(open === index ? null : index); }}
            onPointerEnter={() => { if (open !== null) setOpen(index); }}
            className="px-2 py-0.5 hover:bg-secondary aria-expanded:bg-secondary"
          >
            {menu.label}
          </button>
          {open === index && (
            <div role="menu" aria-label={menu.label} className="absolute top-full left-0 z-10 min-w-52 border border-line bg-secondary py-1">
              {menu.items.map((item) => (
                <button
                  key={item.label}
                  type="button"
                  role="menuitem"
                  tabIndex={-1}
                  onClick={() => { setOpen(null); item.run(); }}
                  className="block w-full px-3 py-1 text-left hover:bg-selection focus-visible:bg-selection"
                >
                  {item.label}
                </button>
              ))}
            </div>
          )}
        </div>
      ))}
    </div>
  );
}
