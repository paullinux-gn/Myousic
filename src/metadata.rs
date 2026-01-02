use gtk::gdk::Texture;
use lofty::picture::PictureType;
use lofty::prelude::*;
use lofty::probe::Probe;
use relm4::ComponentSender;
use std::path::PathBuf;

use crate::app::AppModel;
use crate::track_item::TrackItem;

pub fn read_track_metadata(path: PathBuf, sender: ComponentSender<AppModel>) -> TrackItem {
    // This function attempts to extract metadata (title, artist, album, duration) from an audio file using `lofty`.
    // If tags are missing or unreadable, it falls back to default placeholder values.
    // The duration is formatted as MM:SS.
    let tagged_file = Probe::open(&path)
        .expect("ERROR: Bad path provided!")
        .read()
        .expect("ERROR: Failed to read file!");

    let tag = match tagged_file.primary_tag() {
        Some(primary_tag) => primary_tag,
        None => tagged_file.first_tag().expect("ERROR: No tags found!"),
    };

    let title = tag.title().as_deref().unwrap_or("None").to_string();
    let artist = tag.artist().as_deref().unwrap_or("None").to_string();
    let album = tag.album().as_deref().unwrap_or("None").to_string();
    let duration = tagged_file.properties().duration().as_secs();

    TrackItem {
        path,
        title,
        artist,
        album,
        duration,
        sender,
    }
}

// FIXME: Too slow function, not the best way to use cover from metadata
pub fn make_texture(path: &PathBuf) -> Option<Texture> {
    let tagged_file = Probe::open(path)
        .expect("ERROR: Bad path provided!")
        .read()
        .expect("ERROR: Failed to read file!");

    let tag = match tagged_file.primary_tag() {
        Some(primary_tag) => primary_tag,
        None => tagged_file.first_tag().expect("ERROR: No tags found!"),
    };

    let cover_data = tag
        .pictures()
        .iter()
        .find(|p| {
            matches!(
                p.pic_type(),
                PictureType::CoverFront | PictureType::CoverBack | PictureType::Other
            )
        })
        .map(|pic| pic.data().to_vec());

    cover_data.as_ref().and_then(|icon_data| {
        let bytes = gtk::glib::Bytes::from(&icon_data[..]);
        gtk::gdk::Texture::from_bytes(&bytes).ok()
    })
}
