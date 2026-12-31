import { useEffect, useState } from "react";
import { errorMessage, ipc } from "../services/ipc";
import { TEXT_SAMPLES } from "../utils/textSamples";
import { ViewHeading } from "./ViewHeading";

const FONT = '13px "Noto Sans JP Bundled"';

/** Lets a user confirm on their own machine that Japanese text survives and renders. */
export function TextCheck() {
  const [returned, setReturned] = useState<string[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  // document.fonts is missing in some environments (tests).
  const [font, setFont] = useState(() => ("fonts" in document ? "checking" : "unknown"));

  useEffect(() => {
    const samples = TEXT_SAMPLES.map((s) => s.text);
    ipc.unicodeRoundtrip(samples).then(setReturned, (e: unknown) => { setError(errorMessage(e)); });
    if (!("fonts" in document)) return;
    document.fonts.load(FONT, samples.join("")).then(
      (faces) => { setFont(faces.length > 0 ? "loaded" : "not loaded"); },
      () => { setFont("not loaded"); },
    );
  }, []);

  const unchanged = returned?.filter((text, i) => text === TEXT_SAMPLES[i]?.text).length;

  return (
    <>
      <ViewHeading title="Japanese text check" />
      <div className="min-h-0 flex-1 overflow-auto p-3">
        <p className="text-muted">
          Test strings, not library content. Each is sent to Rust, stored in SQLite and read back.
        </p>
        <p>
          {error ?? (unchanged === undefined ? "Checking…" : `${unchanged} of ${TEXT_SAMPLES.length} unchanged`)}
          <span className="ml-4 text-muted">Bundled font: {font}</span>
        </p>
        <table className="mt-2 w-full border-collapse text-left">
          <tbody>
            {TEXT_SAMPLES.map((sample, i) => (
              <tr key={sample.label} className="border-b border-line">
                <th scope="row" className="w-52 py-1 pr-2 align-top text-xs font-normal text-muted">{sample.label}</th>
                <td data-testid={`sample-${sample.label}`} lang="ja" className="py-1 pr-2">{sample.text}</td>
                <td className="w-24 py-1 align-top text-xs">
                  {returned === null ? "" : returned[i] === sample.text ? "Unchanged" : <span className="text-danger">Changed</span>}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </>
  );
}
