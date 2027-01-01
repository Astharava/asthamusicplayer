import { Equalizer } from "../pages/Equalizer";
import { Home } from "../pages/Home";
import { LibraryPage } from "../pages/LibraryPage";
import { Playlists } from "../pages/Playlists";
import { Settings } from "../pages/Settings";
import { TextCheck } from "../pages/TextCheck";
import { useLayoutStore } from "../stores/layoutStore";

export function Router() {
  const view = useLayoutStore((s) => s.view);
  switch (view) {
    case "home": return <Home />;
    case "playlists": return <Playlists />;
    case "settings": return <Settings />;
    case "equalizer": return <Equalizer />;
    case "textCheck": return <TextCheck />;
    default: return <LibraryPage view={view} />;
  }
}
