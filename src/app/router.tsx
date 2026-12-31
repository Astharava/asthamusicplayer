import { TrackTable } from "../components/library/TrackTable";
import { Home } from "../pages/Home";
import { Playlists } from "../pages/Playlists";
import { Settings } from "../pages/Settings";
import { TextCheck } from "../pages/TextCheck";
import { ViewHeading } from "../pages/ViewHeading";
import { LIBRARY_VIEWS, useLayoutStore } from "../stores/layoutStore";

export function Router() {
  const view = useLayoutStore((s) => s.view);
  switch (view) {
    case "home": return <Home />;
    case "playlists": return <Playlists />;
    case "settings": return <Settings />;
    case "textCheck": return <TextCheck />;
    default:
      return (
        <>
          <ViewHeading title={LIBRARY_VIEWS.find((v) => v.id === view)?.label ?? ""} />
          <TrackTable />
        </>
      );
  }
}
