// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::backend::{
    cover_cache::CoverCache,
    lyrics::{get_id3v2_lyrics, get_lyrics, get_raw_lyrics, strip_timecodes},
};
use itertools::Itertools;
use lofty::{prelude::*, probe::Probe, tag::TagType};
use log::{error, warn};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct TrackInfo {
    path: PathBuf,
    artist: Option<String>,
    album: String,
    title: String,
    audio_extension: Option<String>,
    lyrics: Vec<(Option<f64>, String)>,
    disc_number: Option<u32>,
    track_number: Option<u32>,
    cover_uuid: Option<String>,
    raw_lyrics: String,
    duration: u64,
}

impl TrackInfo {
    fn default(path: &PathBuf) -> Self {
        TrackInfo {
            path: path.to_owned(),
            artist: Some("Invalid artist".to_string()),
            title: path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Invalid title")
                .to_string(),
            audio_extension: path
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string()),
            album: "Invalid album".to_string(),
            lyrics: vec![],
            raw_lyrics: String::new(),
            duration: 0,
            disc_number: None,
            track_number: None,
            cover_uuid: None,
        }
    }

    pub fn audio_extension(&self) -> &str {
        if let Some(extension) = &self.audio_extension {
            extension.as_ref()
        } else {
            "<none>"
        }
    }

    pub fn artist(&self) -> &str {
        if let Some(artist) = &self.artist
            && !artist.is_empty()
        {
            artist.as_ref()
        } else {
            "Unknown Artist"
        }
    }

    pub fn title(&self) -> &str {
        self.title.as_ref()
    }

    pub fn album(&self) -> &str {
        self.album.as_ref()
    }

    pub fn lyrics(&self) -> &Vec<(Option<f64>, String)> {
        &self.lyrics
    }

    pub fn raw_lyrics(&self) -> &str {
        self.raw_lyrics.as_ref()
    }

    pub fn duration(&self) -> u64 {
        self.duration
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn disc_number(&self) -> Option<u32> {
        self.disc_number
    }

    pub fn track_number(&self) -> Option<u32> {
        self.track_number
    }

    pub fn cover_uuid(&self) -> Option<&str> {
        self.cover_uuid.as_deref()
    }

    // Reference: https://gitlab.gnome.org/World/amberol/-/blob/main/src/audio/song.rs#L89
    pub fn new(path: &PathBuf, detail_scan: bool) -> Self {
        let file_probe = match Probe::open(path) {
            Ok(p) => p,
            Err(e) => {
                error!("Error to open file {:?}: {}", path, e);
                return TrackInfo::default(path);
            }
        };

        let tagged_file = match file_probe.guess_file_type() {
            Ok(t) => match t.read() {
                Ok(f) => f,
                Err(e) => {
                    error!("Error to read parsed file {:?}: {}", path, e);
                    return TrackInfo::default(path);
                }
            },
            Err(e) => {
                error!("Error to parse file type {:?}: {}", path, e);
                return TrackInfo::default(path);
            }
        };

        let mut cover_cache = CoverCache::global().lock().unwrap();

        let mut artist = None;
        let mut title = None;
        let mut album = None;
        let mut raw_lyrics = None;
        let mut track_number = None;
        let mut disc_number = None;
        let mut cover_uuid = None;
        let mut lyrics: Vec<(Option<f64>, String)> = vec![];

        if let Some(tag) = tagged_file.primary_tag() {
            artist = Some(tag.get_strings(ItemKey::TrackArtist).join(", "));
            title = tag.title().map(|s| s.to_string());
            album = tag.album().map(|s| s.to_string());
            if tag.tag_type() == TagType::Id3v2 {
                lyrics = get_id3v2_lyrics(path, tag)
            } else {
                raw_lyrics = get_raw_lyrics(path, tag);
            }
            track_number = tag.track();
            disc_number = tag.disk();
            cover_uuid = cover_cache.cover_art(path, tag, detail_scan);
        } else {
            for tag in tagged_file.tags() {
                artist = Some(tag.get_strings(ItemKey::TrackArtist).join(", "));
                title = tag.title().map(|s| s.to_string());
                album = tag.album().map(|s| s.to_string());
                if tag.tag_type() == TagType::Id3v2 {
                    lyrics = get_id3v2_lyrics(path, tag)
                } else {
                    raw_lyrics = get_raw_lyrics(path, tag);
                }
                track_number = tag.track();
                disc_number = tag.disk();
                cover_uuid = cover_cache.cover_art(path, tag, detail_scan);
            }
        }

        // Extract track number from file name
        if track_number.is_none() {
            track_number = Self::track_number_from_path(path);
        }

        // Extract disc number from parent folder
        if disc_number.is_none() {
            disc_number = Self::disc_number_from_path(path);
        }

        let return_title = title.unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Invalid title")
                .to_string()
        });

        let return_album = album.unwrap_or_else(|| {
            path.parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string()
        });

        let audio_extension = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string());

        let mut return_raw_lyrics = String::new();

        if lyrics.is_empty() {
            if let Some(raw_lyrics) = raw_lyrics {
                lyrics = get_lyrics(raw_lyrics.to_string());
                return_raw_lyrics = strip_timecodes(&lyrics, &raw_lyrics);
            } else {
                lyrics = vec![]
            }
        }

        // Handle wrong lyrics format, when the lyrics are written as one whole line
        if lyrics.len() == 1 {
            warn!("Wrong lyrics format for {:?}", path);
            lyrics = vec![];
            return_raw_lyrics = String::new();
        }

        let properties = lofty::prelude::AudioFile::properties(&tagged_file);
        let duration = properties.duration().as_secs();

        TrackInfo {
            path: path.to_path_buf(),
            title: return_title,
            artist,
            album: return_album,
            lyrics,
            audio_extension,
            raw_lyrics: return_raw_lyrics,
            duration,
            disc_number,
            track_number,
            cover_uuid,
        }
    }

    fn track_number_from_path(path: &Path) -> Option<u32> {
        let file_name = path.file_stem()?.to_str()?;

        let first_part = file_name.split(|c: char| !c.is_ascii_digit()).next()?;

        if first_part.is_empty() {
            None
        } else {
            first_part.parse::<u32>().ok()
        }
    }

    fn disc_number_from_path(path: &Path) -> Option<u32> {
        let parent = path.parent()?;
        let folder_name = parent.file_name()?.to_str()?;
        let lower = folder_name.to_lowercase();

        if lower.starts_with("cd") || lower.starts_with("disc") || lower.starts_with("disk") {
            let number_part = lower
                .split(|c: char| !c.is_ascii_digit())
                .find(|s| !s.is_empty())?;

            return number_part.parse::<u32>().ok();
        }

        None
    }
}
