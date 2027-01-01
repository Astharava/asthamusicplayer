import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";
import { entry, fakeBackend, playerState } from "../test/fakeBackend";
import { resetStores } from "../test/resetStores";
import { App } from "./App";

const playing = playerState({
  status: "playing",
  current: entry(1, "残酷な天使"),
  positionMs: 5_000,
  durationMs: 61_000,
  queueVersion: 1,
});

const player = (state = playing, more = {}) =>
  fakeBackend({
    player_state: () => state,
    player_command: () => state,
    player_queue: () => [entry(1, "残酷な天使"), entry(2, "君の記憶")],
    ...more,
  });

const header = () => screen.getByRole("banner");
const queue = () => screen.getByRole("complementary", { name: "Queue" });
const button = (name: string) => within(header()).getByRole("button", { name });
const started = async () => {
  await within(header()).findByText("残酷な天使");
};

describe("player", () => {
  beforeEach(resetStores);

  it("shows what is playing", async () => {
    player();
    render(<App />);
    await started();
    expect(header()).toHaveTextContent("宇多田ヒカル · 初恋");
    expect(header()).toHaveTextContent("0:05");
    expect(header()).toHaveTextContent("1:01");
    expect(button("Pause")).toBeEnabled();
  });

  it("sends each transport command", async () => {
    const backend = player();
    render(<App />);
    await started();
    for (const name of ["Pause", "Previous", "Next", "Stop", "Shuffle", "Repeat: off", "Mute"]) {
      await userEvent.click(button(name));
    }
    expect(backend.requests()).toEqual([
      { type: "toggle" },
      { type: "previous" },
      { type: "next" },
      { type: "stop" },
      { type: "setShuffle", shuffle: true },
      { type: "setRepeat", repeat: "all" },
      { type: "setMuted", muted: true },
    ]);
  });

  it("seeks and changes the volume from the sliders", async () => {
    const backend = player();
    render(<App />);
    await started();
    const seek = screen.getByRole("slider", { name: "Seek" });
    fireEvent.change(seek, { target: { value: "30000" } });
    fireEvent.pointerUp(seek);
    fireEvent.change(screen.getByRole("slider", { name: "Volume" }), { target: { value: "40" } });
    expect(backend.requests()).toEqual([
      { type: "seek", ms: 30_000 },
      { type: "setVolume", volume: 0.4 },
    ]);
  });

  it("disables what cannot be done with an empty queue", async () => {
    fakeBackend();
    render(<App />);
    await within(screen.getByRole("contentinfo")).findByText("0 tracks");
    for (const name of ["Previous", "Play", "Stop", "Next"]) expect(button(name)).toBeDisabled();
  });

  it("toggles with Space, but not while typing", async () => {
    const backend = player();
    render(<App />);
    await started();
    await userEvent.keyboard(" ");
    await userEvent.type(screen.getByRole("searchbox"), "a b");
    expect(backend.requests()).toEqual([{ type: "toggle" }]);
  });

  it("opens files with Ctrl+O", async () => {
    const backend = player();
    render(<App />);
    await userEvent.keyboard("{Control>}o{/Control}");
    expect(backend.argsOf("open_files")).toHaveLength(1);
  });

  it("shows a playback problem until it is dismissed", async () => {
    player({ ...playing, error: { id: 3, message: "Skipped “gone.mp3”." } });
    render(<App />);
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("Skipped “gone.mp3”.");
    await userEvent.click(within(alert).getByRole("button", { name: "Dismiss" }));
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("lists the queue, marks the current track and plays or removes others", async () => {
    const backend = player();
    render(<App />);
    const second = await within(queue()).findByText("君の記憶");
    expect(within(queue()).getByText("残酷な天使").closest("li")).toHaveAttribute("aria-current", "true");
    await userEvent.dblClick(second);
    await userEvent.click(within(queue()).getByRole("button", { name: "Remove 君の記憶" }));
    await userEvent.click(within(queue()).getByRole("button", { name: "Clear queue" }));
    expect(backend.requests()).toEqual([
      { type: "playEntry", id: 2 },
      { type: "removeEntry", id: 2 },
      { type: "clearQueue" },
    ]);
  });

  it("saves the queue as a playlist", async () => {
    const backend = player();
    render(<App />);
    await within(queue()).findByText("君の記憶");
    await userEvent.click(within(queue()).getByRole("button", { name: "Save queue as playlist" }));
    await userEvent.type(within(screen.getByRole("dialog")).getByRole("textbox"), "夜{Enter}");
    expect(backend.argsOf("save_queue_as_playlist")).toEqual([{ name: "夜" }]);
  });

  it("turns the equaliser on, moves a band and applies a preset", async () => {
    const backend = player();
    render(<App />);
    await userEvent.click(button("Equalizer"));
    await userEvent.click(await screen.findByRole("checkbox", { name: "Equalizer enabled" }));
    fireEvent.change(screen.getByRole("slider", { name: "1 kHz" }), { target: { value: "6" } });
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Preset" }), "Rock");
    const sent = backend.requests() as { type: string; settings: { enabled: boolean; gainsDb: number[] } }[];
    expect(sent.map((r) => r.type)).toEqual(["setEq", "setEq", "setEq"]);
    expect(sent[0]?.settings.enabled).toBe(true);
    expect(sent[1]?.settings.gainsDb[5]).toBe(6);
    expect(sent[2]?.settings.gainsDb.some((g) => g !== 0)).toBe(true);
  });
});

describe("playlists", () => {
  beforeEach(resetStores);

  const entries = [
    { id: 11, path: "/m/a.flac", title: "あなた", artist: null, durationMs: 61_000, trackId: 1, missing: false },
    { id: 12, path: "/m/b.flac", title: "消えた曲", artist: null, durationMs: null, trackId: null, missing: true },
  ];
  const lists = () =>
    fakeBackend({
      list_playlists: () => [{ id: 7, name: "お気に入り", count: 2 }],
      playlist_entries: () => entries,
    });
  const openPage = async () => {
    await userEvent.click(
      within(screen.getByRole("navigation", { name: "Library" })).getByRole("button", { name: "Playlists" }),
    );
    await userEvent.click(await screen.findByRole("button", { name: /お気に入り/ }));
    await screen.findByText("消えた曲");
  };

  it("creates one with Ctrl+N", async () => {
    const backend = fakeBackend();
    render(<App />);
    await userEvent.keyboard("{Control>}n{/Control}");
    await userEvent.type(within(screen.getByRole("dialog")).getByRole("textbox"), "朝の曲");
    await userEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Create" }));
    expect(backend.argsOf("create_playlist")).toEqual([{ name: "朝の曲" }]);
  });

  it("shows entries, including missing files, and plays from one", async () => {
    const backend = lists();
    render(<App />);
    await openPage();
    expect(screen.getByText("消えた曲").closest("tr")).toHaveTextContent("missing");
    await userEvent.dblClick(screen.getByText("あなた"));
    expect(backend.argsOf("play_playlist")).toEqual([{ playlistId: 7, start: 0 }]);
  });

  it("reorders, removes, exports and deletes with confirmation", async () => {
    const backend = lists();
    render(<App />);
    await openPage();
    await userEvent.click(screen.getByRole("button", { name: "Move 消えた曲 up" }));
    await userEvent.click(screen.getByRole("button", { name: "Remove 消えた曲" }));
    await userEvent.click(screen.getByRole("button", { name: "Export" }));
    await userEvent.click(screen.getByRole("button", { name: "Delete" }));
    expect(backend.argsOf("delete_playlist")).toHaveLength(0);
    await userEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Delete" }));
    expect(backend.argsOf("move_in_playlist")).toEqual([{ playlistId: 7, from: 1, to: 0 }]);
    expect(backend.argsOf("remove_from_playlist")).toEqual([{ playlistId: 7, entryId: 12 }]);
    expect(backend.argsOf("export_playlist")).toEqual([{ playlistId: 7, name: "お気に入り" }]);
    expect(backend.argsOf("delete_playlist")).toEqual([{ playlistId: 7 }]);
  });
});
