import { usePlayerStore } from "../stores/playerStore";
import { EQ_PRESETS, EQ_BANDS, presetName } from "../utils/eqPresets";
import { ViewHeading } from "./ViewHeading";

const db = (value: number) => `${value > 0 ? "+" : ""}${value} dB`;

function Slider({ label, value, onChange }: { label: string; value: number; onChange: (value: number) => void }) {
  return (
    <label className="grid grid-cols-[5rem_1fr_4rem] items-center gap-2">
      <span className="text-muted">{label}</span>
      <input
        type="range"
        aria-label={label}
        min={-12}
        max={12}
        step={0.5}
        value={value}
        onChange={(event) => { onChange(Number(event.target.value)); }}
        className="accent-accent-visible"
      />
      <span className="text-right tabular-nums">{db(value)}</span>
    </label>
  );
}

export function Equalizer() {
  const eq = usePlayerStore((s) => s.eq);
  const setEq = usePlayerStore((s) => s.setEq);
  const preset = presetName(eq.gainsDb);
  return (
    <>
      <ViewHeading title="Equalizer" />
      <div className="min-h-0 flex-1 overflow-auto p-3">
        <div className="flex max-w-xl flex-col gap-1">
          <div className="flex items-center gap-4">
            <label className="flex items-center gap-2">
              <input type="checkbox" checked={eq.enabled} onChange={(e) => { setEq({ ...eq, enabled: e.target.checked }); }} className="accent-accent-visible" />
              Equalizer enabled
            </label>
            <label className="ml-auto flex items-center gap-2">
              Preset
              <select
                value={preset}
                onChange={(e) => {
                  const gains = EQ_PRESETS[e.target.value];
                  if (gains) setEq({ ...eq, gainsDb: [...gains] });
                }}
                className="border border-line bg-secondary px-2 py-0.5"
              >
                {Object.keys(EQ_PRESETS).map((name) => <option key={name}>{name}</option>)}
                <option disabled={preset !== "Custom"}>Custom</option>
              </select>
            </label>
          </div>
          <div className="mt-2 border-b border-line pb-2">
            <Slider label="Preamp" value={eq.preampDb} onChange={(preampDb) => { setEq({ ...eq, preampDb }); }} />
          </div>
          {EQ_BANDS.map((band, index) => (
            <Slider
              key={band}
              label={band}
              value={eq.gainsDb[index] ?? 0}
              onChange={(value) => { setEq({ ...eq, gainsDb: eq.gainsDb.map((g, i) => (i === index ? value : g)) }); }}
            />
          ))}
          <button
            type="button"
            onClick={() => { setEq({ ...eq, preampDb: 0, gainsDb: eq.gainsDb.map(() => 0) }); }}
            className="mt-2 self-start border border-line bg-secondary px-3 py-1 hover:border-muted"
          >
            Reset to flat
          </button>
          <p className="text-muted">Changes are heard within a quarter of a second. Loud boosts are softened so they do not clip.</p>
        </div>
      </div>
    </>
  );
}
