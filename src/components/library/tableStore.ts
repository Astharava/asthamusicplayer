import { create } from "zustand";
import { errorMessage, ipc } from "../../services/ipc";
import { useAppStore } from "../../stores/appStore";
import { COLUMNS } from "./columns";

const MIN_WIDTH = 40;
const MAX_WIDTH = 800;

interface TableState {
  hidden: string[];
  widths: Record<string, number>;
  hydrate: (saved: string | undefined) => void;
  toggle: (id: string) => void;
  resize: (id: string, width: number) => void;
  save: () => void;
}

const defaultHidden = () => COLUMNS.filter((c) => c.optional).map((c) => c.id);

/** Which columns the track table shows and how wide they are. */
export const useTableStore = create<TableState>((set, get) => ({
  hidden: defaultHidden(),
  widths: {},

  hydrate: (saved) => {
    if (!saved) return;
    try {
      const data = JSON.parse(saved) as Partial<Pick<TableState, "hidden" | "widths">>;
      const widths = Object.fromEntries(
        Object.entries(data.widths ?? {}).filter(([, w]) => Number.isFinite(w) && w >= MIN_WIDTH && w <= MAX_WIDTH),
      );
      set({ hidden: Array.isArray(data.hidden) ? data.hidden : defaultHidden(), widths });
    } catch {
      // A damaged layout is not worth an error; the defaults apply.
    }
  },

  toggle: (id) => {
    const hidden = get().hidden;
    const next = hidden.includes(id) ? hidden.filter((h) => h !== id) : [...hidden, id];
    // At least one column must remain.
    if (next.length >= COLUMNS.length) return;
    set({ hidden: next });
    get().save();
  },

  resize: (id, width) => {
    set({ widths: { ...get().widths, [id]: Math.round(Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, width))) } });
  },

  save: () => {
    const { hidden, widths } = get();
    ipc.setSetting("table.columns", JSON.stringify({ hidden, widths })).catch((error: unknown) => {
      useAppStore.getState().report(errorMessage(error));
    });
  },
}));
