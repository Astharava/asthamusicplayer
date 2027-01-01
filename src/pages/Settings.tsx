import { useEffect, useRef, useState } from "react";
import { addFolder, attempt, rescan } from "../app/actions";
import { ipc } from "../services/ipc";
import { useAppStore } from "../stores/appStore";
import { useLayoutStore } from "../stores/layoutStore";
import { useLibraryStore } from "../stores/libraryStore";
import { useUiStore } from "../stores/uiStore";
import { useSettingsStore } from "../stores/settingsStore";
import { ACCENT_PRESETS, DEFAULT_ACCENT, normalizeHex } from "../utils/color";
import { ViewHeading } from "./ViewHeading";

function Appearance() {
  const accent = useSettingsStore((s) => s.accent);
  const setAccent = useSettingsStore((s) => s.setAccent);
  const previewAccent = useSettingsStore((s) => s.previewAccent);
  const [draft, setDraft] = useState(accent);
  const [shown, setShown] = useState(accent);
  const picker = useRef<HTMLInputElement>(null);

  // Keep the text box in step when the accent changes elsewhere.
  if (shown !== accent) {
    setShown(accent);
    if (normalizeHex(draft) !== accent) setDraft(accent);
  }

  // React's onChange fires while dragging; the DOM "change" event fires once,
  // when the picker is dismissed. Preview on the first, save on the second.
  useEffect(() => {
    const element = picker.current;
    const commit = () => void setAccent(element?.value ?? "");
    element?.addEventListener("change", commit);
    return () => element?.removeEventListener("change", commit);
  }, [setAccent]);

  const commitDraft = () => {
    if (normalizeHex(draft) !== accent) void setAccent(draft);
  };

  return (
    <section aria-labelledby="appearance">
      <h2 id="appearance" className="font-semibold">Appearance</h2>
      <p className="text-muted">Accent colour</p>
      <div className="mt-1 flex flex-wrap gap-1">
        {ACCENT_PRESETS.map((preset) => (
          <button
            key={preset.name}
            type="button"
            aria-pressed={accent === preset.hex}
            onClick={() => void setAccent(preset.hex)}
            className="flex items-center gap-1.5 border border-line bg-secondary px-2 py-0.5 hover:border-muted aria-pressed:border-primary"
          >
            <span aria-hidden className="size-3" style={{ backgroundColor: preset.hex }} />
            {preset.name}
          </button>
        ))}
      </div>
      <div className="mt-2 flex items-center gap-2">
        <input
          ref={picker}
          type="color"
          aria-label="Colour picker"
          value={accent}
          onChange={(e) => { previewAccent(e.target.value); }}
          className="h-7 w-10 border border-line bg-secondary"
        />
        <input
          type="text"
          aria-label="Hex colour"
          value={draft}
          maxLength={7}
          spellCheck={false}
          onChange={(e) => {
            setDraft(e.target.value);
            // Apply as soon as a full six-digit value is typed.
            if (/^#?[0-9a-f]{6}$/i.test(e.target.value.trim())) void setAccent(e.target.value);
          }}
          onBlur={commitDraft}
          onKeyDown={(e) => { if (e.key === "Enter") commitDraft(); }}
          className="w-24 border border-line bg-window px-2 py-0.5"
        />
        <button type="button" onClick={() => void setAccent(DEFAULT_ACCENT)} className="border border-line bg-secondary px-2 py-0.5 hover:border-muted">
          Reset to default
        </button>
      </div>
      <p className="mt-2 flex items-center gap-2">
        <span className="bg-accent px-2 py-0.5 text-accent-fg">Active control</span>
        <span className="bg-selection px-2 py-0.5">選択された曲 Selected track</span>
        <span className="h-1.5 w-32 bg-line"><span className="block h-full w-2/3 bg-accent-visible" /></span>
      </p>
    </section>
  );
}

const BUTTON = "border border-line bg-secondary px-2 py-0.5 hover:border-muted";

function Library() {
  const folders = useLibraryStore((s) => s.folders);
  const scan = useLibraryStore((s) => s.scan);
  const show = useLayoutStore((s) => s.show);
  const last = scan?.last;

  const remove = (id: number, path: string) => {
    useUiStore.getState().openDialog({
      kind: "confirm",
      title: "Remove folder",
      message: `Remove “${path}” from the library? Your files are not deleted.`,
      confirmLabel: "Remove",
      onSubmit: () =>
        void attempt(async () => {
          await ipc.removeMusicFolder(id);
          await useLibraryStore.getState().reload();
        }),
    });
  };

  return (
    <section aria-labelledby="library" className="mt-4 border-t border-line pt-3">
      <h2 id="library" className="font-semibold">Library</h2>
      <p className="text-muted">Music folders are watched, so new files appear by themselves.</p>
      <ul className="my-1 max-w-2xl">
        {folders.map((folder) => (
          <li key={folder.id} className="flex items-center gap-2 border-b border-line py-1">
            <span lang="ja" className="min-w-0 flex-1 break-words select-text">{folder.path}</span>
            <span className="text-muted">{folder.trackCount} tracks</span>
            <button type="button" aria-label={`Remove ${folder.path}`} className={BUTTON} onClick={() => { remove(folder.id, folder.path); }}>Remove</button>
          </li>
        ))}
      </ul>
      <div className="flex gap-1">
        <button type="button" className={BUTTON} onClick={() => void addFolder()}>Add folder</button>
        <button type="button" className={BUTTON} disabled={folders.length === 0} onClick={() => void rescan()}>Rescan now</button>
        <button type="button" className={BUTTON} onClick={() => { show("equalizer"); }}>Open equalizer</button>
      </div>
      {last && (
        <div className="mt-2 text-muted">
          <p>Last scan: {last.added} added, {last.updated} updated, {last.missing} missing{last.cancelled ? " (cancelled)" : ""}.</p>
          {last.error && <p className="text-danger">{last.error}</p>}
          {last.unavailable.map((path) => <p key={path} className="text-danger">Not reachable: {path}</p>)}
          {last.failed.length > 0 && (
            <details>
              <summary>{last.failed.length} files had problems</summary>
              <ul className="select-text">{last.failed.map((line) => <li key={line} className="break-words">{line}</li>)}</ul>
            </details>
          )}
        </div>
      )}
    </section>
  );
}

function Shortcuts() {
  const keys = [
    ["Space", "Play or pause"],
    ["← →", "Seek 5 seconds"],
    ["Ctrl + ← →", "Previous or next track"],
    ["↑ ↓, Enter", "Move in the track list and play"],
    ["Ctrl + F", "Search"],
    ["Ctrl + O", "Open files"],
    ["Ctrl + N", "New playlist"],
  ];
  return (
    <section aria-labelledby="shortcuts" className="mt-4 border-t border-line pt-3">
      <h2 id="shortcuts" className="font-semibold">Keyboard</h2>
      <dl className="grid grid-cols-[10rem_1fr] gap-x-2">
        {keys.map(([key, what]) => (
          <div key={key} className="contents">
            <dt className="text-muted">{key}</dt>
            <dd>{what}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}

function About() {
  const info = useAppStore((s) => s.info);
  return (
    <section aria-labelledby="about" className="mt-4 border-t border-line pt-3">
      <h2 id="about" className="font-semibold">Application</h2>
      <dl className="grid grid-cols-[10rem_1fr] gap-x-2">
        <dt className="text-muted">Version</dt>
        <dd>{info?.version ?? "Unknown"}</dd>
        <dt className="text-muted">License</dt>
        <dd>MIT. Bundled font: Noto Sans JP, SIL Open Font License 1.1.</dd>
        <dt className="text-muted">Data directory</dt>
        <dd className="break-words select-text">{info?.dataDir ?? "Unknown"}</dd>
        <dt className="text-muted">Diagnostic logs</dt>
        <dd className="break-words select-text">{info?.logDir ?? "Unknown"}</dd>
      </dl>
    </section>
  );
}

export function Settings() {
  return (
    <>
      <ViewHeading title="Settings" />
      <div className="min-h-0 flex-1 overflow-auto p-3">
        <Appearance />
        <Library />
        <Shortcuts />
        <About />
      </div>
    </>
  );
}
