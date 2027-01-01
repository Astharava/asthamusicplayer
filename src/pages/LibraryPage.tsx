import { GroupView } from "../components/library/GroupView";
import { TrackTable } from "../components/library/TrackTable";
import { libraryOrder, type GroupKind } from "../components/library/groups";
import { useLibraryStore } from "../stores/libraryStore";
import { useUiStore } from "../stores/uiStore";
import { matches } from "../utils/search";
import { LIBRARY_VIEWS } from "../stores/layoutStore";
import { ViewHeading } from "./ViewHeading";

export function LibraryPage({ view }: { view: "all" | "songs" | GroupKind }) {
  const tracks = useLibraryStore((s) => s.tracks);
  const query = useUiStore((s) => s.query);
  const found = query.trim() ? tracks.filter((t) => matches(t.search, query)) : tracks;
  const title = LIBRARY_VIEWS.find((v) => v.id === view)?.label ?? "";
  const emptyText = tracks.length === 0 ? "No tracks indexed." : "Nothing matches the search.";

  return (
    <>
      <ViewHeading title={title} />
      {view === "all" ? (
        <TrackTable key="all" tracks={[...found].sort(libraryOrder)} emptyText={emptyText} />
      ) : view === "songs" ? (
        <TrackTable key="songs" tracks={found} initialSort={{ column: "title", descending: false }} emptyText={emptyText} />
      ) : (
        <GroupView key={view} kind={view} tracks={found} />
      )}
    </>
  );
}
