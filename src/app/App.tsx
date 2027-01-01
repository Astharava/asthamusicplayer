import { useEffect } from "react";
import { ContextMenu } from "../components/common/ContextMenu";
import { Dialog } from "../components/common/Dialog";
import { MenuBar } from "../components/layout/MenuBar";
import { QueuePanel } from "../components/layout/QueuePanel";
import { Sidebar } from "../components/layout/Sidebar";
import { StatusBar } from "../components/layout/StatusBar";
import { PlaybackHeader } from "../components/player/PlaybackHeader";
import { useAppStore } from "../stores/appStore";
import { useLayoutStore } from "../stores/layoutStore";
import { useLibraryStore } from "../stores/libraryStore";
import { usePlayerStore } from "../stores/playerStore";
import { useSettingsStore } from "../stores/settingsStore";
import { Router } from "./router";
import { usePolling } from "./usePolling";
import { useShortcuts } from "./useShortcuts";

function Problems() {
  const appError = useAppStore((s) => s.error);
  const settingsError = useSettingsStore((s) => s.error);
  const layoutError = useLayoutStore((s) => s.error);
  const playerError = usePlayerStore((s) => (s.state.error && s.state.error.id !== s.dismissedError ? s.state.error.message : null));
  const error = appError ?? settingsError ?? layoutError ?? playerError;
  if (!error) return null;
  return (
    <div role="alert" className="flex items-start gap-2 border-b border-danger bg-secondary px-2 py-1">
      <span lang="ja" className="min-w-0 flex-1 break-words">{error}</span>
      <button
        type="button"
        onClick={() => {
          useAppStore.getState().dismiss();
          useSettingsStore.setState({ error: null });
          useLayoutStore.setState({ error: null });
          usePlayerStore.getState().dismissError();
        }}
        className="border border-line px-2 hover:border-muted"
      >
        Dismiss
      </button>
    </div>
  );
}

export function App() {
  const init = useAppStore((s) => s.init);
  const queueVisible = useLayoutStore((s) => s.queueVisible);
  const playing = usePlayerStore((s) => s.state.status === "playing");
  const scanning = useLibraryStore((s) => s.scan?.running === true);

  useEffect(() => {
    void (async () => {
      await init();
      await useLibraryStore.getState().reload();
      await usePlayerStore.getState().init();
    })();
  }, [init]);

  usePolling(() => usePlayerStore.getState().poll(), playing ? 250 : 1000);
  usePolling(() => useLibraryStore.getState().pollScan(), scanning ? 500 : 1500);
  useShortcuts();

  return (
    <div
      className="flex h-full flex-col"
      // The webview's own menu (Reload, Inspect) has no place in the application.
      onContextMenu={(event) => { if (!(event.target as HTMLElement).closest("input")) event.preventDefault(); }}
    >
      <MenuBar />
      <PlaybackHeader />
      <Problems />
      <div className="flex min-h-0 flex-1">
        <Sidebar />
        <main className="flex min-w-0 flex-1 flex-col bg-main">
          <Router />
        </main>
        {queueVisible && <QueuePanel />}
      </div>
      <StatusBar />
      <ContextMenu />
      <Dialog />
    </div>
  );
}
