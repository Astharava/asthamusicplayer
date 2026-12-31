import { Disc3, Folder, House, Library, ListMusic, Music, Tags, Users, type LucideIcon } from "lucide-react";
import { LIBRARY_VIEWS, useLayoutStore } from "../../stores/layoutStore";

const ICONS: Record<(typeof LIBRARY_VIEWS)[number]["id"], LucideIcon> = {
  home: House, all: Library, songs: Music, albums: Disc3,
  artists: Users, genres: Tags, folders: Folder, playlists: ListMusic,
};

export function Sidebar() {
  const view = useLayoutStore((s) => s.view);
  const collapsed = useLayoutStore((s) => s.sidebarCollapsed);
  const show = useLayoutStore((s) => s.show);
  return (
    <nav aria-label="Library" className={`shrink-0 overflow-y-auto border-r border-line bg-sidebar py-1 ${collapsed ? "w-10" : "w-44"}`}>
      {LIBRARY_VIEWS.map(({ id, label }) => {
        const Icon = ICONS[id];
        return (
          <button
            key={id}
            type="button"
            aria-label={label}
            title={label}
            aria-current={view === id ? "page" : undefined}
            onClick={() => { show(id); }}
            className="flex w-full items-center gap-2 border-l-2 border-transparent px-2.5 py-1 text-left whitespace-nowrap hover:bg-secondary aria-[current=page]:border-accent-visible aria-[current=page]:bg-selection"
          >
            <Icon size={15} aria-hidden className="shrink-0" />
            {!collapsed && <span>{label}</span>}
          </button>
        );
      })}
    </nav>
  );
}
