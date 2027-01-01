//! Tags and stream properties of one file.

use super::text::repair_shift_jis;
use lofty::file::{AudioFile, FileType, TaggedFile, TaggedFileExt};
use lofty::picture::PictureType;
use lofty::tag::{Accessor, ItemKey, Tag};
use std::path::Path;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Metadata {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub year: Option<i64>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub duration_ms: Option<i64>,
    pub bitrate_kbps: Option<i64>,
    pub sample_rate_hz: Option<i64>,
    pub channels: Option<i64>,
    /// The embedded cover, if any.
    pub picture: Option<Vec<u8>>,
}

/// Extensions the decoder is tested with.
pub const EXTENSIONS: [&str; 6] = ["mp3", "flac", "wav", "ogg", "m4a", "aac"];

pub fn is_supported(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.iter().any(|s| e.eq_ignore_ascii_case(s)))
}

/// Name of the format, as shown in the library.
pub fn codec_name(path: &Path) -> String {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "ogg" => "Vorbis".into(),
        "m4a" => "AAC".into(),
        other => other.to_ascii_uppercase(),
    }
}

pub fn read(path: &Path) -> Result<Metadata, String> {
    let file: TaggedFile = lofty::read_from_path(path).map_err(|e| e.to_string())?;
    let properties = file.properties();
    // An AAC stream has no container to hold a reliable length.
    let duration = (file.file_type() != FileType::Aac)
        .then(|| i64::try_from(properties.duration().as_millis()).ok())
        .flatten()
        .filter(|&d| d > 0);
    let mut metadata = Metadata {
        duration_ms: duration,
        bitrate_kbps: properties.audio_bitrate().map(i64::from),
        sample_rate_hz: properties.sample_rate().map(i64::from),
        channels: properties.channels().map(i64::from),
        ..Metadata::default()
    };
    // The format's native tag first, then any other (such as ID3v1).
    let primary = file.primary_tag_type();
    let mut tags: Vec<&Tag> = file.tags().iter().collect();
    tags.sort_by_key(|tag| tag.tag_type() != primary);
    for tag in tags {
        fill(&mut metadata, tag);
    }
    Ok(metadata)
}

fn fill(metadata: &mut Metadata, tag: &Tag) {
    let text = |value: Option<&str>| {
        value
            .map(|v| v.trim_matches(|c: char| c.is_whitespace() || c == '\0'))
            .filter(|v| !v.is_empty())
            .map(repair_shift_jis)
    };
    let set = |slot: &mut Option<String>, value: Option<String>| {
        if slot.is_none() {
            *slot = value;
        }
    };
    set(&mut metadata.title, text(tag.title().as_deref()));
    set(&mut metadata.artist, text(tag.artist().as_deref()));
    set(&mut metadata.album, text(tag.album().as_deref()));
    set(&mut metadata.genre, text(tag.genre().as_deref()));
    set(
        &mut metadata.album_artist,
        text(tag.get_string(ItemKey::AlbumArtist)),
    );
    let year = tag.date().map(|d| i64::from(d.year)).or_else(|| {
        [ItemKey::Year, ItemKey::RecordingDate]
            .into_iter()
            .filter_map(|key| tag.get_string(key))
            .find_map(|v| v.get(..4)?.parse().ok())
    });
    metadata.year = metadata.year.or(year.filter(|&y| y > 0));
    metadata.track_number = metadata.track_number.or(tag.track().map(i64::from));
    metadata.disc_number = metadata.disc_number.or(tag.disk().map(i64::from));
    if metadata.picture.is_none() {
        metadata.picture = tag
            .pictures()
            .iter()
            .find(|p| p.pic_type() == PictureType::CoverFront)
            .or_else(|| tag.pictures().first())
            .map(|p| p.data().to_vec());
    }
}
