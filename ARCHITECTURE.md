# Architecture

Sections marked *planned* describe intent. Nothing in them exists yet.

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
| `src/stores` | `appStore`, `settingsStore`, `layoutStore` |
| `src/utils` | Colour derivation, formatting, text-check samples |
| `src-tauri/src/commands` | IPC handlers only |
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
| Menus list only working commands | Edit, Playback and Library appear with their features |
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

Migration `0001` creates `settings`, `music_folders`, `artists`, `albums` and
`tracks`. Playlists, history, EQ presets and scan runs arrive with their phases.
Foreign keys are on; WAL mode.

Data and logs live in the OS per-user app directories, outside the install
directory, so upgrades and uninstalls leave them alone.

*Planned:* before applying a new migration to an existing database, copy it with
`VACUUM INTO` (ships with migration 0002, the first time there is something to
protect).

*Open for Phase 3:* `tracks.path` is `TEXT`. Linux file names need not be valid
UTF-8 (old Shift-JIS names, for instance). The scanner must report such files or
the column must change to bytes. It must never convert them lossily.

## Audio engine (planned, Phase 2)

```
decoder thread: Symphonia -> convert -> resample (rubato) -> EQ
                      |  bounded lock-free ring buffer (rtrb)
CPAL callback:  pop samples -> volume -> device
control:        commands -> channel -> engine; atomics for position and volume
```

The callback never blocks, allocates or locks; an underrun writes silence.
Volume is applied in the callback so changes are immediate. EQ runs before the
buffer, so slider changes are delayed by the buffer length; keep it short.

Checked in Phase 0: Symphonia 0.6.1, CPAL 0.18.2, Lofty 0.26.0, notify 9.0.1,
rtrb 0.4.1 and rubato 5.2.0 compile together on Linux. Their APIs have not been
exercised, and no format counts as supported until playback is tested.

## Frontend table (planned, Phase 4)

Virtualised rows, `Intl.Collator("ja", { numeric: true })` for ordering, and
NFKC-normalised search keys built in Rust.
