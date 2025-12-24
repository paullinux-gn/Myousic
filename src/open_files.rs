use crate::AppModel;
use crate::metadata::read_metadata;
use crate::track_item::TrackItem;
use rayon::prelude::*;
use relm4::prelude::*;
use relm4::tokio;
use std::path::PathBuf;
use walkdir::WalkDir;

pub async fn open_folder(folder: PathBuf, sender: ComponentSender<AppModel>) -> Vec<TrackItem> {
    let audio_extensions = ["mp3", "flac", "wav", "ogg", "m4a", "opus"];

    let paths = tokio::task::spawn_blocking(move || {
        WalkDir::new(&folder)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
            .map(|e| e.path().to_path_buf())
            .filter(|p| {
                p.extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| audio_extensions.contains(&ext.to_lowercase().as_str()))
                    .unwrap_or(false)
            })
            .collect::<Vec<_>>()
    })
    .await
    .unwrap();

    // FIXME: Too much CPU usage
    rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .unwrap()
        .install(|| {
            paths
                .into_par_iter()
                .map(|path| {
                    let (title, artist, album, duration) = read_metadata(&path);
                    TrackItem {
                        path,
                        title,
                        artist,
                        album,
                        duration,
                        sender: sender.clone(),
                    }
                })
                .collect()
        })
}

pub fn open_track(path: PathBuf, sender: ComponentSender<AppModel>) -> TrackItem {
    let (title, artist, album, duration) = read_metadata(&path);
    TrackItem {
        path,
        title,
        artist,
        album,
        duration,
        sender,
    }
}
