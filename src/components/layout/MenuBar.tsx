import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { ipc } from "../../services/ipc";
import { useAppStore } from "../../stores/appStore";
import { useLayoutStore } from "../../stores/layoutStore";

interface MenuItem {
  label: string;
  run: () => void;
}

/** Only commands that work today are listed; menus grow with the features. */
function useMenus(): { label: string; items: MenuItem[] }[] {
  const { show, toggleSidebar, toggleQueue, restoreDefaults } = useLayoutStore.getState();
  return [
    { label: "File", items: [{ label: "Exit", run: () => void ipc.exitApp().catch(reportError) }] },
    {
      label: "View",
      items: [
        { label: "Toggle sidebar", run: toggleSidebar },
        { label: "Toggle queue panel", run: toggleQueue },
        { label: "Restore default layout", run: restoreDefaults },
      ],
    },
    { label: "Tools", items: [{ label: "Settings", run: () => { show("settings"); } }] },
    {
      label: "Help",
      items: [
        { label: "Japanese text check", run: () => { show("textCheck"); } },
        { label: "About", run: () => { show("settings"); } },
      ],
    },
  ];
}

const reportError = () => {
  useAppStore.setState({ error: "The application could not be closed from the menu. Use the window close button." });
};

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
