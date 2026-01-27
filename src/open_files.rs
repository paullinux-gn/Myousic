use crate::AppModel;
use crate::audio::track_info::TrackInfo;
use crate::track_item::TrackItem;
use relm4::prelude::*;
use relm4::tokio;
use std::path::PathBuf;
use std::sync::Arc;
use walkdir::WalkDir;

pub async fn open_paths(
    paths: Vec<PathBuf>,
    sender: ComponentSender<AppModel>,
) -> (Vec<TrackItem>, Vec<Arc<TrackInfo>>) {
    let audio_extensions = ["mp3", "flac", "wav", "ogg", "m4a", "opus"];

    let received_paths = tokio::task::spawn_blocking(move || {
        paths
            .into_iter()
            .flat_map(|paths| {
                WalkDir::new(&paths)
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

    received_paths
        .into_iter()
        .map(|path| {
            let info = Arc::new(TrackInfo::new(&path));
            let item = TrackItem::new(sender.clone(), info.clone());
            (item, info)
        })
        .unzip()
}
