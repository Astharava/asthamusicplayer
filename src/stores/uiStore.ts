import { create } from "zustand";

export interface MenuEntry {
  label: string;
  run: () => void;
}

export type DialogRequest =
  | { kind: "name"; title: string; confirmLabel: string; initial?: string; onSubmit: (name: string) => void }
  | { kind: "confirm"; title: string; message: string; confirmLabel: string; onSubmit: () => void };

interface UiState {
  query: string;
  contextMenu: { x: number; y: number; items: MenuEntry[] } | null;
  dialog: DialogRequest | null;
  setQuery: (query: string) => void;
  openMenu: (x: number, y: number, items: MenuEntry[]) => void;
  closeMenu: () => void;
  openDialog: (dialog: DialogRequest) => void;
  closeDialog: () => void;
}

export const useUiStore = create<UiState>((set) => ({
  query: "",
  contextMenu: null,
  dialog: null,
  setQuery: (query) => { set({ query }); },
  openMenu: (x, y, items) => { set({ contextMenu: { x, y, items } }); },
  closeMenu: () => { set({ contextMenu: null }); },
  openDialog: (dialog) => { set({ dialog, contextMenu: null }); },
  closeDialog: () => { set({ dialog: null }); },
}));
