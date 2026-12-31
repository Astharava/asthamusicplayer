import { useEffect } from "react";
import { MenuBar } from "../components/layout/MenuBar";
import { QueuePanel } from "../components/layout/QueuePanel";
import { Sidebar } from "../components/layout/Sidebar";
import { StatusBar } from "../components/layout/StatusBar";
import { PlaybackHeader } from "../components/player/PlaybackHeader";
import { useAppStore } from "../stores/appStore";
import { useLayoutStore } from "../stores/layoutStore";
import { useSettingsStore } from "../stores/settingsStore";
import { Router } from "./router";

export function App() {
  const init = useAppStore((s) => s.init);
  const appError = useAppStore((s) => s.error);
  const settingsError = useSettingsStore((s) => s.error);
  const layoutError = useLayoutStore((s) => s.error);
  const queueVisible = useLayoutStore((s) => s.queueVisible);
  const error = appError ?? settingsError ?? layoutError;

  useEffect(() => {
    void init();
  }, [init]);

  return (
    <div className="flex h-full flex-col">
      <MenuBar />
      <PlaybackHeader />
      {error && (
        <div role="alert" className="border-b border-danger bg-secondary px-2 py-1">
          {error}
        </div>
      )}
      <div className="flex min-h-0 flex-1">
        <Sidebar />
        <main className="flex min-w-0 flex-1 flex-col bg-main">
          <Router />
        </main>
        {queueVisible && <QueuePanel />}
      </div>
      <StatusBar />
    </div>
  );
}
