// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::gdk_pixbuf::Pixbuf;
use gtk::{gdk::Texture, gio, glib, prelude::*};
use lofty::tag::{ItemValue, Tag};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
};

// A huge lines of code (with refactoring) borrowed from:
// https://gitlab.gnome.org/World/amberol/-/blob/main/src/audio/cover_cache.rs
// https://gitlab.gnome.org/World/amberol/-/blob/main/src/utils.rs

use crate::APP_ID;

static USER_CACHE_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| glib::user_cache_dir().join(APP_ID).join("covers"));

const COVER_SIZE: i32 = 192 * 2;

#[derive(Debug)]
pub struct CoverCache {
    texture_cache: HashMap<String, Texture>,
}

impl CoverCache {
    pub fn global() -> &'static Mutex<CoverCache> {
        static CACHE: OnceLock<Mutex<CoverCache>> = OnceLock::new();

        CACHE.get_or_init(|| {
            let c = CoverCache::new();
            Mutex::new(c)
        })
    }

    fn new() -> Self {
        CoverCache {
            texture_cache: HashMap::new(),
        }
    }

    fn cover_path(uuid: &str) -> PathBuf {
        USER_CACHE_DIR.join(format!("{uuid}.png"))
    }

    pub fn has_cover(uuid: &str) -> bool {
        Self::cover_path(uuid).is_file()
    }

    pub fn save_online(
        uuid: &str,
        bytes: &[u8],
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let pixbuf = load_cover_texture(&glib::Bytes::from(bytes)).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid cover image")
        })?;
        std::fs::create_dir_all(&*USER_CACHE_DIR)?;
        let png = pixbuf.save_to_bufferv("png", &[("compression", "9")])?;
        glib::file_set_contents(Self::cover_path(uuid), &png)?;
        Ok(())
    }

    pub fn get_texture(&mut self, uuid: &str) -> Option<Texture> {
        if let Some(texture) = self.texture_cache.get(uuid) {
            return Some(texture.clone());
        }

        let path = Self::cover_path(uuid);

        if !path.exists() {
            return None;
        }

        // Existing caches may still contain rectangular artwork.
        let pixbuf = square_cover(&Pixbuf::from_file(&path).ok()?)?;
        #[allow(deprecated)]
        let texture = Texture::for_pixbuf(&pixbuf);

        self.texture_cache.insert(uuid.to_string(), texture.clone());

        Some(texture)
    }

    // Cover for MPRIS
    pub fn get_cache_path(&self, uuid: &str) -> Option<PathBuf> {
        Some(Self::cover_path(uuid))
    }

    pub fn cover_art(&mut self, path: &Path, tag: &Tag, detail_scan: bool) -> Option<String> {
        let uuid = Self::generate_uuid(path, tag, detail_scan);

        let cache_path = Self::cover_path(&uuid);

        if cache_path.exists() {
            return Some(uuid);
        }

        let cover_bytes = self.load_cover_art(tag, path.parent())?;
        let pixbuf = load_cover_texture(&cover_bytes)?;

        std::fs::create_dir_all(&*USER_CACHE_DIR).ok()?;
        pixbuf
            .savev(&cache_path, "png", &[("compression", "9")])
            .ok()?;

        Some(uuid)
    }

    pub fn generate_uuid(path: &Path, tag: &Tag, detail_scan: bool) -> String {
        let mut hasher = Sha256::new();

        if !detail_scan {
            let mut album = None;
            let mut album_artist = None;
            let mut track_artist = None;

            fn get_text(value: &ItemValue) -> Option<String> {
                match value {
                    ItemValue::Text(s) => Some(s.to_string()),
                    _ => None,
                }
            }

            for item in tag.items() {
                match item.key() {
                    lofty::prelude::ItemKey::AlbumTitle => album = get_text(item.value()),
                    lofty::prelude::ItemKey::AlbumArtist => album_artist = get_text(item.value()),
                    lofty::prelude::ItemKey::TrackArtist => track_artist = get_text(item.value()),
                    _ => (),
                }
            }

            if let Some(album) = album {
                hasher.update(&album);
                if let Some(artist) = album_artist.or(track_artist) {
                    hasher.update(&artist);
                }
                if let Some(parent) = path.parent() {
                    hasher.update(parent.to_string_lossy().as_bytes());
                }
            } else {
                hasher.update(path.to_string_lossy().as_bytes());
            }
        } else {
            hasher.update(path.to_string_lossy().as_bytes());
        }

        hasher
            .finalize()
            .iter()
            .map(|byte| format!("{:02x}", byte))
            .collect::<String>()
    }

    fn load_cover_art(&self, tag: &Tag, path: Option<&Path>) -> Option<glib::Bytes> {
        if let Some(picture) = tag.get_picture_type(lofty::picture::PictureType::CoverFront) {
            return Some(glib::Bytes::from(picture.data()));
        } else {
            for picture in tag.pictures() {
                let cover_art = match picture.pic_type() {
                    lofty::picture::PictureType::Other => Some(glib::Bytes::from(picture.data())),
                    _ => None,
                };

                if cover_art.is_some() {
                    return cover_art;
                }
            }
        }

        fn get_covers(ext_covers: &Vec<String>, path: &Path) -> Option<glib::Bytes> {
            for name in ext_covers {
                let mut cover_file = PathBuf::from(path);
                cover_file.push(name);

                let file = gio::File::for_path(&cover_file);
                if let Ok(res) = file.load_bytes(None::<&gio::Cancellable>) {
                    return Some(res.0);
                }
            }
            None
        }

        if let Some(path) = path {
            let ext_cover_basename = ["Cover", "cover", "Folder", "folder", "front", "Front"];
            let ext_cover_ext = ["jpg", "png"];
            let ext_dir_basename = ["Artwork", "Covers", "artwork", "covers"];
            let ext_covers: Vec<String> = ext_cover_basename
                .iter()
                .flat_map(|&b| ext_cover_ext.iter().map(move |&e| format!("{}.{}", b, e)))
                .collect();

            for dir in ext_dir_basename {
                let mut dir_path = PathBuf::from(path);
                dir_path.push(dir);

                if dir_path.is_dir() {
                    return get_covers(&ext_covers, path);
                }
            }

            return get_covers(&ext_covers, path);
        }

        None
    }

    pub fn clear(&mut self) {
        self.texture_cache.clear();
    }
}

fn load_cover_texture(buffer: &glib::Bytes) -> Option<Pixbuf> {
    let stream = gio::MemoryInputStream::from_bytes(buffer);
    let pixbuf = Pixbuf::from_stream(&stream, None::<&gio::Cancellable>).ok()?;
    square_cover(&pixbuf)
}

fn square_cover(pixbuf: &Pixbuf) -> Option<Pixbuf> {
    let width = pixbuf.width();
    let height = pixbuf.height();
    let side = width.min(height);
    if width == COVER_SIZE && height == COVER_SIZE {
        return Some(pixbuf.clone());
    }

    pixbuf
        .new_subpixbuf((width - side) / 2, (height - side) / 2, side, side)
        .scale_simple(
            COVER_SIZE,
            COVER_SIZE,
            gtk::gdk_pixbuf::InterpType::Bilinear,
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::gdk_pixbuf::Colorspace;

    #[test]
    fn rectangular_cover_fills_square_with_center_crop() {
        for (width, height) in [(12, 4), (4, 12)] {
            let artwork = Pixbuf::new(Colorspace::Rgb, true, 8, width, height).unwrap();
            artwork.fill(0xff0000ff);
            artwork
                .new_subpixbuf((width - 4) / 2, (height - 4) / 2, 4, 4)
                .fill(0x0000ffff);

            let square = square_cover(&artwork).unwrap();
            assert_eq!((square.width(), square.height()), (COVER_SIZE, COVER_SIZE));
            let pixels = square.read_pixel_bytes();
            let stride = square.rowstride() as usize;
            for row in pixels.chunks(stride) {
                for pixel in row[..COVER_SIZE as usize * 4].chunks_exact(4) {
                    assert_eq!(pixel, [0, 0, 255, 255]);
                }
            }
        }
    }
}
