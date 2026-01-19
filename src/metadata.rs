use gtk::gdk::Texture;
use lofty::picture::PictureType;
use lofty::prelude::*;
use std::path::PathBuf;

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
