use lofty::picture::PictureType;
use lofty::prelude::*;
use lofty::probe::Probe;
use std::borrow::Cow;
use std::path::PathBuf;

pub fn read_metadata(path: PathBuf) -> (String, String, String, String, Option<Vec<u8>>) {
    // TODO: Make this faster:D

    // This function attempts to extract metadata (title, artist, album, duration) from an audio file using `lofty`.
    // If tags are missing or unreadable, it falls back to default placeholder values.
    // The duration is formatted as MM:SS.
    let (title, artist, album, duration, cover_data) =
        match Probe::open(&path).and_then(|probe| probe.read()) {
            Ok(tagged_file) => {
                let tag = tagged_file
                    .primary_tag()
                    .or_else(|| tagged_file.first_tag());
                let title = tag
                    .and_then(|t| t.title())
                    .unwrap_or(Cow::Borrowed("None"))
                    .to_string();
                let artist = tag
                    .and_then(|t| t.artist())
                    .unwrap_or(Cow::Borrowed("None"))
                    .to_string();
                let album = tag
                    .and_then(|t| t.album())
                    .unwrap_or(Cow::Borrowed("None"))
                    .to_string();
                let duration = {
                    let secs = tagged_file.properties().duration().as_secs();
                    format!("{:02}:{:02}", secs / 60, secs % 60)
                };
                let cover_data = tag.and_then(|t| {
                    t.pictures()
                        .iter()
                        .find(|p| p.pic_type() == PictureType::CoverFront)
                        .map(|pic| pic.data().to_vec())
                });

                (title, artist, album, duration, cover_data)
            }
            Err(_) => (
                "None".to_string(),
                "None".to_string(),
                "None".to_string(),
                "--:--".to_string(),
                None,
            ),
        };
    (title, artist, album, duration, cover_data)
}
