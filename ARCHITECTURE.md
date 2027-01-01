# Architecture

## Layers

```
React UI  ->  Zustand stores  ->  services/ipc.ts
                                       |  Tauri commands (JSON, UTF-8)
Rust      commands/  ->  database/repositories/  ->  SQLite
```

SQLite is the source of truth. Stores hold what the UI is showing.

## Layout of the code

| Path | Role |
|---|---|
| `src/app` | Root component and view switch |
| `src/components` | `layout`, `player`, `library`, `common` |
| `src/pages` | One file per distinct view |
| `src/stores` | App, settings, layout, library, player and UI state |
| `src/utils` | Colour derivation, formatting, search, EQ presets |
| `src-tauri/src/commands` | IPC handlers only |
| `src-tauri/src/audio` | Decoding, resampling, equalizer, engine, output |
| `src-tauri/src/playback` | Queue and player |
| `src-tauri/src/library` | Scanning, tags, artwork, watching, M3U |
| `src-tauri/src/database` | Connection, migrations, repositories |
| `src-tauri/src/errors` | `AppError`: log detail in, user sentence out |

## Decisions

| Decision | Reason |
|---|---|
| Tauri 2.13, not 3.0 | 3.0 is alpha; the brief specifies 2 |
| TypeScript 6.0, not 7 | `typescript-eslint` 8 supports below 6.1 |
| SQLx 0.9, `sqlite-bundled` | Same SQLite build on Windows and Linux |
| No router library | A handful of views; one store field is enough |
| In-window menu bar | Native menus cannot be themed dark consistently. Title bar and window buttons stay native |
| Menus list only working commands | Nothing in the interface is a placeholder |
| Capability grants per command | Least privilege; no `core:default`, filesystem or shell access |
| Database failure is not fatal | The window opens and explains the problem |

## Japanese text

- Noto Sans JP (variable, OFL 1.1) is bundled as one 4.2 MB WOFF2 file and read
  from disk; nothing is downloaded.
- It is deliberately not split by `unicode-range`. The chunked Fontsource
  package drew ﾞ and ﾟ blank after half-width katakana: base and mark sat in
  different chunks, and a character cluster is drawn from one face.
  `src/test/fonts.test.ts` guards this.
- Stack: bundled Noto Sans JP, then OS fonts. Only on Windows is `Segoe UI` put
  first (via `data-platform`): Linux fontconfig substitutes an unrelated font
  for the missing name. Latin looks
  native on Windows; Japanese looks the same everywhere.
- Characters outside the bundled font (Hangul, for example) use OS fonts.
- Metadata elements get `lang="ja"` so Han characters take Japanese forms.
  Phase 3 must decide how to tag non-Japanese CJK metadata.
- Help > Japanese text check sends samples through IPC and SQLite and compares.

## Accent colour

One stored value, `appearance.accent`. `accentTokens()` derives hover, muted,
selection, a text colour with at least 4.5:1 contrast, and `--accent-visible`,
lightened when needed to reach 3:1 on dark surfaces for focus and progress.
Components never name a colour.

With the default violet, black text has the higher contrast (4.96 against 4.23
for white), so filled accent controls use black.

## Database

Migrations are versioned and append-only. Before upgrading an existing database
it is copied to `library.backup-v<old>.db`. Foreign keys are on; WAL mode.

Data and logs live in the OS per-user app directories, outside the install
directory, so upgrades and uninstalls leave them alone.

Paths are stored as `TEXT`. A file name that is not valid UTF-8 is reported by
the scan and left out; it is never converted lossily.

## Audio engine

```
decoder thread: Symphonia -> resample (rubato) -> EQ
                      |  bounded lock-free ring buffer (rtrb, 250 ms)
CPAL callback:  pop samples -> volume -> device
player thread:  commands -> queue and engine; snapshots for the interface
```

The callback never blocks, allocates or locks; an underrun writes silence.
Volume is applied in the callback so changes are immediate. EQ runs before the
buffer, so slider changes are delayed by the buffer length.

## Interface

The track table draws only the visible rows. Ordering uses
`Intl.Collator("ja", { numeric: true })`. Search text is NFKC-normalised,
lower-cased and kana-folded in Rust and stored beside the original.

Lists are reordered with pointer events, because Tauri's file drag-and-drop
takes over HTML drag events on Windows.

The interface polls player and scan state rather than subscribing to events.
