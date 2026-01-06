use gtk::gdk::Texture;
use lofty::picture::PictureType;
use lofty::prelude::*;
use relm4::ComponentSender;
use std::path::PathBuf;

use crate::app::AppModel;
use crate::track_item::TrackItem;

pub fn read_track_metadata(path: &PathBuf, sender: ComponentSender<AppModel>) -> TrackItem {
    let tagged_file = match lofty::read_from_path(path) {
        Ok(f) => f,
        Err(_) => {
            return TrackItem {
                path: path.to_path_buf(),
                artist: None,
                title: None,
                album: None,
                lyrics: None,
                duration: 0,
                sender,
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

    TrackItem {
        path: path.to_path_buf(),
        title,
        artist,
        album,
        lyrics,
        duration,
        sender,
    }
}

// FIXME: Too slow function, not the best way to use cover from metadata
pub fn make_texture(path: &PathBuf) -> Option<Texture> {
    let tagged_file = match lofty::read_from_path(path) {
        Ok(f) => f,
        Err(_) => {
            return None;
        }
    };

    let mut cover_data: Option<Vec<u8>> = None;

    if let Some(tag) = tagged_file.primary_tag() {
        cover_data = tag
            .pictures()
            .iter()
            .find(|p| {
                matches!(
                    p.pic_type(),
                    PictureType::CoverFront | PictureType::CoverBack | PictureType::Other
                )
            })
            .map(|pic| pic.data().to_vec());
    } else {
        for tag in tagged_file.tags() {
            cover_data = tag
                .pictures()
                .iter()
                .find(|p| {
                    matches!(
                        p.pic_type(),
                        PictureType::CoverFront | PictureType::CoverBack | PictureType::Other
                    )
                })
                .map(|pic| pic.data().to_vec());
            if cover_data.is_some() {
                break;
            }
        }
    }

    cover_data.as_ref().and_then(|icon_data| {
        let bytes = gtk::glib::Bytes::from(&icon_data[..]);
        gtk::gdk::Texture::from_bytes(&bytes).ok()
    })
}
