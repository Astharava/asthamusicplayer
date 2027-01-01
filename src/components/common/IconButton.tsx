import type { LucideIcon } from "lucide-react";

interface Props {
  label: string;
  icon: LucideIcon;
  onClick?: () => void;
  pressed?: boolean;
  /** Why the control is unavailable; also disables it. */
  unavailable?: string | undefined;
}

export function IconButton({ label, icon: Icon, onClick, pressed, unavailable }: Props) {
  return (
    // The title sits on a wrapper because disabled buttons receive no hover.
    <span title={unavailable ? `${label}: ${unavailable}` : label} className="inline-flex">
      <button
        type="button"
        aria-label={label}
        aria-pressed={pressed}
        disabled={unavailable !== undefined}
        onClick={onClick}
        className="flex size-7 items-center justify-center border border-line bg-secondary enabled:hover:border-muted disabled:text-disabled aria-pressed:border-accent aria-pressed:bg-accent aria-pressed:text-accent-fg"
      >
        <Icon size={15} aria-hidden />
      </button>
    </span>
  );
}
