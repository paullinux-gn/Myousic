use lofty::picture::PictureType;
use lofty::prelude::*;
use lofty::probe::Probe;
use std::path::PathBuf;

pub fn read_metadata(path: &PathBuf) -> (String, String, String, String, Option<Vec<u8>>) {
    // This function attempts to extract metadata (title, artist, album, duration) from an audio file using `lofty`.
    // If tags are missing or unreadable, it falls back to default placeholder values.
    // The duration is formatted as MM:SS.
    let tagged_file = Probe::open(path)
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
    let duration = {
        let secs = tagged_file.properties().duration().as_secs();
        format!("{:02}:{:02}", secs / 60, secs % 60)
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
    (title, artist, album, duration, cover_data)
}
