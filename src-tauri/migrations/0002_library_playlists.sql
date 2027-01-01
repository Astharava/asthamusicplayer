ALTER TABLE tracks ADD COLUMN added_at INTEGER NOT NULL DEFAULT 0;
-- The file was not found by the latest scan. The row is kept so that a drive
-- which comes back does not lose favourites or history.
ALTER TABLE tracks ADD COLUMN missing INTEGER NOT NULL DEFAULT 0;
ALTER TABLE tracks ADD COLUMN favorite INTEGER NOT NULL DEFAULT 0;
-- File name of the cached thumbnail in the artwork directory.
ALTER TABLE tracks ADD COLUMN artwork_key TEXT;

CREATE TABLE playlists (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

-- Entries name files by path, not by track id, so that they survive the file
-- going missing or its folder being removed from the library.
CREATE TABLE playlist_entries (
    id          INTEGER PRIMARY KEY,
    playlist_id INTEGER NOT NULL REFERENCES playlists (id) ON DELETE CASCADE,
    position    INTEGER NOT NULL,
    path        TEXT NOT NULL,
    title       TEXT NOT NULL,
    artist      TEXT,
    duration_ms INTEGER
) STRICT;

CREATE INDEX playlist_entries_order ON playlist_entries (playlist_id, position);

CREATE TABLE play_history (
    id        INTEGER PRIMARY KEY,
    path      TEXT NOT NULL,
    played_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

CREATE INDEX play_history_path ON play_history (path);
