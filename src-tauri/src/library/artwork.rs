//! Cover art: found in the tags or beside the file, cached as a thumbnail.

use image::ImageReader;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Cursor;
use std::path::{Path, PathBuf};

const THUMBNAIL: u32 = 400;
/// Larger pictures are ignored rather than decoded.
const MAX_BYTES: u64 = 20 * 1024 * 1024;
const MAX_DIMENSION: u32 = 10_000;
/// File names looked for beside the music, most preferred first.
const NAMES: [&str; 6] = [
    "cover.jpg",
    "folder.jpg",
    "front.jpg",
    "cover.png",
    "album.png",
    "folder.png",
];

/// The cover file in `directory`, matched without regard to case.
pub fn beside(directory: &Path) -> Option<PathBuf> {
    let found: Vec<(String, PathBuf)> = std::fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_ascii_lowercase();
            Some((name, e.path()))
        })
        .collect();
    NAMES.iter().find_map(|wanted| {
        let (_, path) = found.iter().find(|(name, _)| name == wanted)?;
        Some(path.clone())
    })
}

pub fn read_limited(path: &Path) -> Option<Vec<u8>> {
    let size = std::fs::metadata(path).ok()?.len();
    (size <= MAX_BYTES).then(|| std::fs::read(path).ok())?
}

/// Saves a thumbnail of `picture` under `cache` and returns its file name.
/// Pictures that cannot be decoded safely yield `None`.
pub fn store(cache: &Path, picture: &[u8]) -> Option<String> {
    if picture.len() as u64 > MAX_BYTES {
        return None;
    }
    let mut hasher = DefaultHasher::new();
    picture.hash(&mut hasher);
    let key = format!("{:016x}.jpg", hasher.finish());
    let target = cache.join(&key);
    if target.is_file() {
        return Some(key);
    }

    let mut reader = ImageReader::new(Cursor::new(picture))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_DIMENSION);
    limits.max_image_height = Some(MAX_DIMENSION);
    reader.limits(limits);
    let mut decoded = reader.decode().ok()?;
    if decoded.width() > THUMBNAIL || decoded.height() > THUMBNAIL {
        decoded = decoded.thumbnail(THUMBNAIL, THUMBNAIL);
    }
    std::fs::create_dir_all(cache).ok()?;
    decoded.to_rgb8().save(&target).ok()?;
    Some(key)
}
