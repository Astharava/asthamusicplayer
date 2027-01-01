import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";
import { fakeBackend, track } from "../test/fakeBackend";
import { resetStores } from "../test/resetStores";
import { App } from "./App";

const TRACKS = [
  track(1, "かきつばた", { album: "初恋", trackNumber: 2 }),
  track(2, "あなた", { album: "初恋", trackNumber: 1 }),
  track(3, "ＡＢＣ", { artist: "Other", album: "Letters" }),
];
const FOLDER = { id: 1, path: "/music", trackCount: 3 };

const library = (more = {}) =>
  fakeBackend({ list_tracks: () => TRACKS, list_folders: () => [FOLDER], ...more });

const nav = () => screen.getByRole("navigation", { name: "Library" });
const open = async (view: string) => {
  await userEvent.click(within(nav()).getByRole("button", { name: view }));
};
const grid = () => screen.getByRole("grid", { name: "Tracks" });
const titles = () =>
  within(grid())
    .getAllByRole("row")
    .slice(1)
    .map((row) => within(row).getAllByRole("gridcell")[2]?.textContent);
const row = (title: string) => {
  const found = within(grid()).getByText(title, { selector: "[role=gridcell] span" }).closest("[role=row]");
  if (!(found instanceof HTMLElement)) throw new Error(`no row ${title}`);
  return found;
};
const show = async (view = "All Music") => {
  await open(view);
  await screen.findByRole("grid", { name: "Tracks" });
  await within(grid()).findAllByText("あなた");
};

describe("library", () => {
  beforeEach(resetStores);

  it("lists tracks with their tags, duration and format", async () => {
    library();
    render(<App />);
    await show();
    const cells = within(row("あなた")).getAllByRole("gridcell").map((c) => c.textContent);
    expect(cells).toEqual(["1", "あなた.flac", "あなた", "宇多田ヒカル", "初恋", "1:01", "FLAC", "900 kbps"]);
  });

  it("filters as you type, ignoring width and kana type", async () => {
    library();
    render(<App />);
    await show();
    await userEvent.type(screen.getByRole("searchbox"), "abc");
    expect(titles()).toEqual(["ＡＢＣ"]);
    await userEvent.clear(screen.getByRole("searchbox"));
    await userEvent.type(screen.getByRole("searchbox"), "ｱﾅﾀ");
    expect(titles()).toEqual(["あなた"]);
  });

  it("focuses the search box on Ctrl+F", async () => {
    library();
    render(<App />);
    await userEvent.keyboard("{Control>}f{/Control}");
    expect(screen.getByRole("searchbox")).toHaveFocus();
  });

  it("sorts by a column, then reverses", async () => {
    library();
    render(<App />);
    await show();
    const header = within(grid()).getByRole("columnheader", { name: "Title" });
    await userEvent.click(within(header).getByRole("button"));
    expect(titles()).toEqual(["ＡＢＣ", "あなた", "かきつばた"]);
    await userEvent.click(within(header).getByRole("button"));
    expect(titles()).toEqual(["かきつばた", "あなた", "ＡＢＣ"]);
    expect(header).toHaveAttribute("aria-sort", "descending");
  });

  it("plays the visible list from the row double-clicked", async () => {
    const backend = library();
    render(<App />);
    await show("Songs");
    expect(titles()).toEqual(["ＡＢＣ", "あなた", "かきつばた"]);
    await userEvent.dblClick(row("あなた"));
    expect(backend.requests()).toContainEqual({ type: "playTracks", ids: [3, 2, 1], start: 1 });
  });

  it("selects several rows and queues them from the context menu", async () => {
    const backend = library();
    render(<App />);
    await show("Songs");
    await userEvent.click(row("ＡＢＣ"));
    const user = userEvent.setup();
    await user.keyboard("{Shift>}");
    await user.click(row("かきつばた"));
    await user.keyboard("{/Shift}{Control>}");
    await user.click(row("あなた"));
    await user.keyboard("{/Control}");
    fireEvent.contextMenu(row("ＡＢＣ"));
    await userEvent.click(screen.getByRole("menuitem", { name: "Add to queue" }));
    expect(backend.requests()).toContainEqual({ type: "appendTracks", ids: [3, 1] });
  });

  it("moves with the arrow keys and plays with Enter", async () => {
    const backend = library();
    render(<App />);
    await show("Songs");
    await userEvent.click(row("ＡＢＣ"));
    await userEvent.keyboard("{ArrowDown}{ArrowDown}{ArrowUp}{Enter}");
    expect(row("あなた")).toHaveAttribute("aria-selected", "true");
    expect(backend.requests()).toContainEqual({ type: "playTracks", ids: [3, 2, 1], start: 1 });
  });

  it("marks a favourite from the context menu", async () => {
    const backend = library();
    render(<App />);
    await show();
    fireEvent.contextMenu(row("あなた"));
    await userEvent.click(screen.getByRole("menuitem", { name: "Add to favourites" }));
    expect(backend.argsOf("set_favorite")).toEqual([{ id: 2, favorite: true }]);
  });

  it("adds the selection to a playlist", async () => {
    const backend = library({ list_playlists: () => [{ id: 7, name: "お気に入り", count: 0 }] });
    render(<App />);
    await show();
    fireEvent.contextMenu(row("あなた"));
    await userEvent.click(screen.getByRole("menuitem", { name: "Add to “お気に入り”" }));
    expect(backend.argsOf("add_to_playlist")).toEqual([{ playlistId: 7, trackIds: [2] }]);
  });

  it("groups by album and opens one in track order", async () => {
    library();
    render(<App />);
    await open("Albums");
    await userEvent.click(await screen.findByRole("button", { name: /初恋/ }));
    expect(titles()).toEqual(["あなた", "かきつばた"]);
    await userEvent.click(screen.getByRole("button", { name: "All albums" }));
    expect(screen.getByRole("button", { name: /Letters/ })).toBeInTheDocument();
  });

  it("says when a file has gone missing", async () => {
    library({ list_tracks: () => [track(1, "あなた", { missing: true })] });
    render(<App />);
    await show();
    expect(row("あなた")).toHaveTextContent("missing");
  });

  it("offers to add a folder when the library is empty", async () => {
    const backend = fakeBackend();
    render(<App />);
    await userEvent.click(await screen.findByRole("button", { name: "Add music folder" }));
    expect(backend.argsOf("add_music_folder")).toHaveLength(1);
  });

  it("shows scan progress with a way to cancel", async () => {
    const backend = library({
      scan_status: () => ({ running: true, folder: "/music", done: 40, total: 90, last: null, revision: 1 }),
    });
    render(<App />);
    expect(await screen.findByText("Scanning 40 of 90")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Cancel scan" }));
    expect(backend.argsOf("cancel_scan")).toHaveLength(1);
  });

  it("asks before removing a folder from the library", async () => {
    const backend = library();
    render(<App />);
    await userEvent.click(screen.getByRole("menuitem", { name: "Tools" }));
    await userEvent.click(screen.getByRole("menuitem", { name: "Settings" }));
    await userEvent.click(await screen.findByRole("button", { name: "Remove /music" }));
    expect(backend.argsOf("remove_music_folder")).toHaveLength(0);
    await userEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Remove" }));
    expect(backend.argsOf("remove_music_folder")).toEqual([{ id: 1 }]);
  });
});
