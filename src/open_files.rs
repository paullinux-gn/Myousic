use crate::AppModel;
use crate::audio::track_info::TrackInfo;
use crate::track_item::TrackItem;
use relm4::prelude::*;
use relm4::tokio;
use std::path::PathBuf;
use walkdir::WalkDir;

pub async fn open_folder(
    folders: Vec<PathBuf>,
    sender: ComponentSender<AppModel>,
) -> ( Vec<TrackItem>, Vec<TrackInfo> ) {
    let audio_extensions = ["mp3", "flac", "wav", "ogg", "m4a", "opus"];

    let paths = tokio::task::spawn_blocking(move || {
        folders
            .into_iter()
            .flat_map(|folder| {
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
            .collect::<Vec<_>>()
    })
    .await
    .unwrap();

    paths
        .into_iter()
        .map(|path| {
            let info = TrackInfo::new(&path);
            let item = TrackItem::new(sender.clone(), info.clone());
            (item, info)
        })
        .unzip()
}
