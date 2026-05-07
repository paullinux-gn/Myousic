use crate::backend::cover_cache::CoverCache;
use itertools::Itertools;
use lofty::{
    config::ParseOptions,
    id3::v2::{Frame, FrameFlags, FrameId, SynchronizedTextFrame},
    mpeg::MpegFile,
    prelude::*,
    probe::Probe,
    tag::{Tag, TagType},
};
use log::error;
use lyrx::Lyrics;
use std::{
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct TrackInfo {
    path: PathBuf,
    artist: Option<String>,
    album: String,
    title: String,
    lyrics: Vec<(Option<f64>, String)>,
    disc_number: Option<u32>,
    track_number: Option<u32>,
    cover_uuid: Option<String>,
    raw_lyrics: String,
    duration: u64,
}

impl Default for TrackInfo {
    fn default() -> Self {
        TrackInfo {
            path: PathBuf::new(),
            artist: Some("Invalid artist".to_string()),
            title: "Invalid title".to_string(),
            album: "Invalid album".to_string(),
            lyrics: vec![],
            raw_lyrics: String::new(),
            duration: 0,
            disc_number: None,
            track_number: None,
            cover_uuid: None,
        }
    }
}
impl TrackInfo {
    pub fn artist(&self) -> &str {
        if let Some(artist) = &self.artist {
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
                return TrackInfo::default();
            }
        };

        let tagged_file = match file_probe.guess_file_type() {
            Ok(t) => match t.read() {
                Ok(f) => f,
                Err(e) => {
                    error!("Error to read parsed file {:?}: {}", path, e);
                    return TrackInfo::default();
                }
            },
            Err(e) => {
                error!("Error to parse file type {:?}: {}", path, e);
                return TrackInfo::default();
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
                lyrics = Self::get_id3v2_lyrics(path, tag)
            } else {
                raw_lyrics = Self::get_raw_lyrics(path, tag);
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
                    lyrics = Self::get_id3v2_lyrics(path, tag)
                } else {
                    raw_lyrics = Self::get_raw_lyrics(path, tag);
                }
                track_number = tag.track();
                disc_number = tag.disk();
                cover_uuid = cover_cache.cover_art(path, tag, detail_scan);
            }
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

        let mut return_raw_lyrics = String::new();

        if lyrics.is_empty() {
            if let Some(raw_lyrics) = raw_lyrics {
                lyrics = Self::get_lyrics(raw_lyrics.to_string());
                return_raw_lyrics = raw_lyrics;
            } else {
                lyrics = vec![]
            }
        }

        let properties = lofty::prelude::AudioFile::properties(&tagged_file);
        let duration = properties.duration().as_secs();

        TrackInfo {
            path: path.to_path_buf(),
            title: return_title,
            artist,
            album: return_album,
            lyrics,
            raw_lyrics: return_raw_lyrics,
            duration,
            disc_number,
            track_number,
            cover_uuid,
        }
    }

    fn lyrics_in_folder(path: &Path) -> Option<String> {
        let lrc_path = path.with_extension("lrc");
        let txt_path = path.with_extension("txt");
        if lrc_path.exists() {
            fs::read_to_string(&lrc_path).ok()
        } else if txt_path.exists() {
            fs::read_to_string(&txt_path).ok()
        } else {
            None
        }
    }

    fn get_id3v2_lyrics(path: &Path, tag: &Tag) -> Vec<(Option<f64>, String)> {
        let lyrics: Option<String>;
        lyrics = Self::lyrics_in_folder(path);

        fn get_unsync_lyrics(tag: &Tag) -> Vec<(Option<f64>, String)> {
            let raw_lyrics = tag.get_string(ItemKey::UnsyncLyrics).map(|s| s.to_string());
            if let Some(raw_lyrics) = raw_lyrics
                && !raw_lyrics.is_empty()
            {
                return TrackInfo::get_lyrics(raw_lyrics);
            } else {
                return vec![];
            }
        }

        if lyrics.is_none() {
            // Use unwrap(); here because if lofty opened the file with Probe
            // It will open with OpenOptions and MpegFile::read_from without problems
            let mut file = OpenOptions::new()
                .read(true)
                .write(false)
                .open(path)
                .unwrap();
            let mp3_file = MpegFile::read_from(&mut file, ParseOptions::new()).unwrap();
            if let Some(id3v2) = mp3_file.id3v2() {
                if let Some(frame) = id3v2.get(&FrameId::new("SYLT").unwrap()) {
                    match frame {
                        Frame::Binary(binary_frame) => {
                            let data = &binary_frame.data;
                            let mut sylt_frame: Option<SynchronizedTextFrame> = None;

                            match SynchronizedTextFrame::parse(&data, FrameFlags::default()) {
                                Ok(synchronized_text_frame) => {
                                    sylt_frame = Some(synchronized_text_frame)
                                }
                                Err(e) => error!("Failed to parse SynchronizedTextFrame {:?}", e),
                            }

                            if let Some(sylt_frame) = sylt_frame {
                                let result: Vec<(Option<f64>, String)> = sylt_frame
                                    .content
                                    .into_iter()
                                    .map(|(timestamp, text)| {
                                        let seconds = timestamp as f64 / 1000.0;
                                        (Some(seconds), text.trim().to_string())
                                    })
                                    .collect();
                                return result;
                            } else {
                                return get_unsync_lyrics(tag);
                            }
                        }
                        _ => {
                            return get_unsync_lyrics(tag);
                        }
                    }
                }
            }
        }
        return get_unsync_lyrics(tag);
    }

    fn get_raw_lyrics(path: &Path, tag: &Tag) -> Option<String> {
        let mut lyrics: Option<String>;
        lyrics = Self::lyrics_in_folder(path);

        if lyrics.is_none() {
            lyrics = tag.get_string(ItemKey::Lyrics).map(|s| s.to_string())
        }
        lyrics
    }

    fn get_lyrics(raw: String) -> Vec<(Option<f64>, String)> {
        let lyrics = Lyrics::from_str(&raw).ok();
        if let Some(lyrics) = lyrics {
            return lyrics.to_vec();
        }
        vec![]
    }
}
