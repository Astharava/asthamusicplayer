//! M3U and M3U8 playlists.

use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub path: String,
    pub title: Option<String>,
    pub duration_ms: Option<i64>,
}

/// Reads a playlist found in `base`. Web addresses are skipped; files that do
/// not exist are kept, so that nothing is lost silently.
pub fn parse(bytes: &[u8], base: &Path) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut info = None;
    for line in decode(bytes).lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("#EXTINF:") {
            info = Some(rest.to_string());
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (seconds, title) = match info.take() {
            Some(info) => match info.split_once(',') {
                Some((s, t)) => (s.trim().parse::<i64>().ok(), Some(t.trim().to_string())),
                None => (info.trim().parse().ok(), None),
            },
            None => (None, None),
        };
        if let Some(path) = resolve(line, base) {
            entries.push(Entry {
                path,
                title: title.filter(|t| !t.is_empty()),
                duration_ms: seconds.filter(|&s| s > 0).map(|s| s * 1000),
            });
        }
    }
    entries
}

/// Writes UTF-8. Files under `base` are stored relative to it.
pub fn write(entries: &[Entry], base: &Path) -> String {
    let mut text = String::from("#EXTM3U\n");
    for entry in entries {
        if let Some(title) = &entry.title {
            let seconds = entry.duration_ms.map_or(-1, |ms| ms / 1000);
            let title = title.replace(['\r', '\n'], " ");
            text.push_str(&format!("#EXTINF:{seconds},{title}\n"));
        }
        let path = Path::new(&entry.path);
        let shown = path
            .strip_prefix(base)
            .ok()
            .and_then(Path::to_str)
            .unwrap_or(&entry.path);
        text.push_str(shown);
        text.push('\n');
    }
    text
}

/// UTF-8 if valid; otherwise Shift-JIS, which Japanese Windows programs write.
fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => encoding_rs::SHIFT_JIS.decode(bytes).0.into_owned(),
    }
}

fn resolve(line: &str, base: &Path) -> Option<String> {
    let text = if let Some(url) = line.strip_prefix("file://") {
        let decoded = percent_decode(url)?;
        // "file:///C:/x" leaves a slash before the drive letter.
        match decoded.as_bytes() {
            [b'/', drive, b':', ..] if drive.is_ascii_alphabetic() => decoded[1..].to_string(),
            _ => decoded,
        }
    } else if line.contains("://") {
        return None;
    } else if cfg!(windows) {
        line.replace('/', "\\")
    } else {
        line.replace('\\', "/")
    };
    let joined = base.join(text);
    // Resolve "." and ".." without requiring the file to exist.
    let mut clean = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                clean.pop();
            }
            other => clean.push(other),
        }
    }
    clean.to_str().map(str::to_string)
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(code) = text.get(i + 1..i + 3)
            && let Ok(byte) = u8::from_str_radix(code, 16)
        {
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}
