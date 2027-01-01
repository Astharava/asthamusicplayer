import { useEffect } from "react";
import { usePlayerStore } from "../stores/playerStore";
import { useUiStore } from "../stores/uiStore";
import { newPlaylist, openFiles } from "./actions";

const SEEK_STEP_MS = 5000;

export function useShortcuts() {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || useUiStore.getState().dialog) return;
      const command = event.ctrlKey || event.metaKey;
      const key = event.key.toLowerCase();
      if (command && (key === "f" || key === "o" || key === "n")) {
        event.preventDefault();
        if (key === "f") document.getElementById("quick-search")?.focus();
        else if (key === "o") void openFiles();
        else newPlaylist();
        return;
      }
      // The other keys mean something else inside a control.
      if ((event.target as HTMLElement).closest("input, textarea, select, button, [role=menu]")) return;
      const { state, send } = usePlayerStore.getState();
      if (key === " ") void send({ type: "toggle" });
      else if (command && key === "arrowright") void send({ type: "next" });
      else if (command && key === "arrowleft") void send({ type: "previous" });
      else if (key === "arrowright") void send({ type: "seek", ms: state.positionMs + SEEK_STEP_MS });
      else if (key === "arrowleft") void send({ type: "seek", ms: Math.max(0, state.positionMs - SEEK_STEP_MS) });
      else return;
      event.preventDefault();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => { window.removeEventListener("keydown", onKeyDown); };
  }, []);
}
