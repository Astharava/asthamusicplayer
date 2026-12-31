-- Text is stored exactly as read from the source (SQLite TEXT, UTF-8).
-- Columns ending in _search hold a separate normalised copy; originals are
-- never rewritten.

CREATE TABLE settings (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
) STRICT;

CREATE TABLE music_folders (
    id       INTEGER PRIMARY KEY,
    path     TEXT NOT NULL UNIQUE,
    added_at INTEGER NOT NULL DEFAULT (unixepoch())
) STRICT;

CREATE TABLE artists (
    id          INTEGER PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    name_search TEXT NOT NULL
) STRICT;

CREATE TABLE albums (
    id              INTEGER PRIMARY KEY,
    title           TEXT NOT NULL,
    title_search    TEXT NOT NULL,
    album_artist_id INTEGER REFERENCES artists (id) ON DELETE SET NULL
) STRICT;

-- NULL never equals NULL in a UNIQUE constraint, hence the expression index.
CREATE UNIQUE INDEX albums_identity ON albums (title, ifnull(album_artist_id, 0));

CREATE TABLE tracks (
    id               INTEGER PRIMARY KEY,
    folder_id        INTEGER NOT NULL REFERENCES music_folders (id) ON DELETE CASCADE,
    path             TEXT NOT NULL UNIQUE,
    file_name        TEXT NOT NULL,
    file_name_search TEXT NOT NULL,
    title            TEXT,
    title_search     TEXT,
    artist_id        INTEGER REFERENCES artists (id) ON DELETE SET NULL,
    album_id         INTEGER REFERENCES albums (id) ON DELETE SET NULL,
    genre            TEXT,
    year             INTEGER,
    track_number     INTEGER,
    disc_number      INTEGER,
    duration_ms      INTEGER CHECK (duration_ms >= 0),
    codec            TEXT,
    bitrate_kbps     INTEGER,
    sample_rate_hz   INTEGER,
    channels         INTEGER,
    file_size        INTEGER,
    modified_at      INTEGER
) STRICT;

CREATE INDEX tracks_folder ON tracks (folder_id);
CREATE INDEX tracks_artist ON tracks (artist_id);
CREATE INDEX tracks_album ON tracks (album_id);
CREATE INDEX tracks_title_search ON tracks (title_search);
