import { useTableStore } from "../components/library/tableStore";
import { useAppStore } from "../stores/appStore";
import { useLayoutStore } from "../stores/layoutStore";
import { useLibraryStore } from "../stores/libraryStore";
import { usePlayerStore } from "../stores/playerStore";
import { useSettingsStore } from "../stores/settingsStore";
import { useUiStore } from "../stores/uiStore";

export function resetStores() {
  useTableStore.setState(useTableStore.getInitialState(), true);
  useAppStore.setState(useAppStore.getInitialState(), true);
  useLayoutStore.setState(useLayoutStore.getInitialState(), true);
  useLibraryStore.setState(useLibraryStore.getInitialState(), true);
  usePlayerStore.setState(usePlayerStore.getInitialState(), true);
  useSettingsStore.setState(useSettingsStore.getInitialState(), true);
  useUiStore.setState(useUiStore.getInitialState(), true);
}
