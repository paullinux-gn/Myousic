use lofty::prelude::*;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct TrackInfo {
    path: PathBuf,
    artist: Option<String>,
    album: Option<String>,
    title: Option<String>,
    lyrics: Option<String>,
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
        if let Some(title) = &self.title {
            title.as_ref()
        } else {
            "Unknown Title"
        }
    }

    pub fn album(&self) -> &str {
        if let Some(album) = &self.album {
            album.as_ref()
        } else {
            "Unknown Album"
        }
    }

    pub fn lyrics(&self) -> &str {
        if let Some(lyrics) = &self.lyrics {
            lyrics.as_ref()
        } else {
            "No lyrics available"
        }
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
                    title: None,
                    album: None,
                    lyrics: None,
                    duration: 0,
                };
            }
        };

        let mut artist = None;
        let mut title = None;
        let mut album = None;
        let mut lyrics = None;

        if let Some(tag) = tagged_file.primary_tag() {
            artist = tag.artist().map(|s| s.to_string());
            title = tag.title().map(|s| s.to_string());
            album = tag.album().map(|s| s.to_string());
            lyrics = tag.get_string(&ItemKey::Lyrics).map(|s| s.to_string());
        } else {
            for tag in tagged_file.tags() {
                artist = tag.artist().map(|s| s.to_string());
                title = tag.title().map(|s| s.to_string());
                album = tag.album().map(|s| s.to_string());
                lyrics = tag.get_string(&ItemKey::Lyrics).map(|s| s.to_string());
            }
        }

        let properties = lofty::prelude::AudioFile::properties(&tagged_file);
        let duration = properties.duration().as_secs();

        TrackInfo {
            path: path.to_path_buf(),
            title,
            artist,
            album,
            lyrics,
            duration,
        }
    }
}
