import { useEffect, useRef, useState } from "react";
import { useUiStore, type DialogRequest } from "../../stores/uiStore";

const BUTTON = "border border-line bg-secondary px-3 py-1 hover:border-muted disabled:text-disabled";

function Body({ request, close }: { request: DialogRequest; close: () => void }) {
  const [name, setName] = useState(request.kind === "name" ? (request.initial ?? "") : "");
  const first = useRef<HTMLInputElement>(null);
  const cancel = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const before = document.activeElement;
    // A confirmation starts on the harmless button.
    (first.current ?? cancel.current)?.focus();
    return () => { if (before instanceof HTMLElement) before.focus(); };
  }, []);

  const ready = request.kind === "confirm" || name.trim() !== "";

  return (
    <form
      className="w-96 max-w-[90vw] border border-line bg-secondary p-3"
      onSubmit={(event) => {
        event.preventDefault();
        if (!ready) return;
        close();
        if (request.kind === "name") request.onSubmit(name.trim());
        else request.onSubmit();
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape") close();
        event.stopPropagation();
      }}
    >
      <h2 id="dialog-title" className="font-semibold">{request.title}</h2>
      {request.kind === "confirm" ? (
        <p className="my-2 break-words text-muted">{request.message}</p>
      ) : (
        <input
          ref={first}
          type="text"
          aria-labelledby="dialog-title"
          value={name}
          maxLength={200}
          onChange={(event) => { setName(event.target.value); }}
          className="my-2 w-full border border-line bg-window px-2 py-1"
        />
      )}
      <div className="flex justify-end gap-2">
        <button ref={cancel} type="button" className={BUTTON} onClick={close}>Cancel</button>
        <button type="submit" className={BUTTON} disabled={!ready}>{request.confirmLabel}</button>
      </div>
    </form>
  );
}

export function Dialog() {
  const request = useUiStore((s) => s.dialog);
  const close = useUiStore((s) => s.closeDialog);
  if (!request) return null;
  return (
    <div role="dialog" aria-modal="true" aria-labelledby="dialog-title" className="fixed inset-0 z-30 flex items-center justify-center bg-window">
      <Body key={request.title} request={request} close={close} />
    </div>
  );
}
