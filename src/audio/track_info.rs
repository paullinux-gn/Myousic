use lofty::prelude::*;
use lrc::Lyrics;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct TrackInfo {
    path: PathBuf,
    artist: Option<String>,
    album: Option<String>,
    title: String,
    lyrics: Vec<(Option<f64>, String)>,
    duration: u64,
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
        if let Some(album) = &self.album {
            album.as_ref()
        } else {
            "Unknown Album"
        }
    }

    pub fn lyrics(&self) -> &Vec<(Option<f64>, String)> {
        &self.lyrics
    }

    pub fn duration(&self) -> u64 {
        self.duration
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn new(path: &PathBuf) -> Self {
        let tagged_file = match lofty::read_from_path(path) {
            Ok(f) => f,
            Err(_) => {
                return TrackInfo {
                    path: path.to_path_buf(),
                    artist: None,
                    title: path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Unknown")
                        .to_string(),
                    album: None,
                    lyrics: vec![],
                    duration: 0,
                };
            }
        };

        let mut artist = None;
        let mut title = None;
        let mut album = None;
        let mut raw_lyrics = None;

        if let Some(tag) = tagged_file.primary_tag() {
            artist = tag.artist().map(|s| s.to_string());
            title = tag.title().map(|s| s.to_string());
            album = tag.album().map(|s| s.to_string());
            let plain_text = tag.get_string(&ItemKey::Lyrics).map(|s| s.to_string());
            if let Some(plain_text) = plain_text {
                raw_lyrics = Self::from_string(plain_text);
            }
        } else {
            for tag in tagged_file.tags() {
                artist = tag.artist().map(|s| s.to_string());
                title = tag.title().map(|s| s.to_string());
                album = tag.album().map(|s| s.to_string());
                let plain_text = tag.get_string(&ItemKey::Lyrics).map(|s| s.to_string());
                if let Some(plain_text) = plain_text {
                    raw_lyrics = Self::from_string(plain_text);
                }
            }
        }
        let return_title = title.unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown")
                .to_string()
        });
        let lyrics = Self::lyrics_to_vec(raw_lyrics);
        let properties = lofty::prelude::AudioFile::properties(&tagged_file);
        let duration = properties.duration().as_secs();

        TrackInfo {
            path: path.to_path_buf(),
            title: return_title,
            artist,
            album,
            lyrics,
            duration,
        }
    }

    fn lyrics_to_vec(lyrics: Option<Lyrics>) -> Vec<(Option<f64>, String)> {
        if let Some(lyrics) = lyrics {
            let timed_lines = lyrics.get_timed_lines();

            if !timed_lines.is_empty() {
                return timed_lines
                    .iter()
                    .map(|(time_tag, line)| {
                        let seconds = time_tag.get_timestamp() as f64 / 1000.0;
                        (Some(seconds), line.clone())
                    })
                    .collect();
            } else {
                return lyrics
                    .get_lines()
                    .iter()
                    .filter(|line| !line.is_empty())
                    .map(|line| (None, line.clone()))
                    .collect();
            }
        }
        vec![]
    }

    pub fn from_string(raw: String) -> Option<Lyrics> {
        Lyrics::from_str(&raw).ok()
    }
}
