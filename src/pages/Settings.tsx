import { useEffect, useRef, useState } from "react";
import { useAppStore } from "../stores/appStore";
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
        <About />
      </div>
    </>
  );
}
