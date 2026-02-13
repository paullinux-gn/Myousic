use crate::AppModel;
use crate::app::AppMsg;
use crate::audio::track_info::TrackInfo;
use crate::track_item::TrackItem;
use gtk::glib;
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

    sender.input(AppMsg::Progress(0.0));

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

    let total = received_paths.len();
    let mut items_front = Vec::new();
    let mut items_backend = Vec::new();

    for (process, path) in received_paths.into_iter().enumerate() {
        let info = Arc::new(TrackInfo::new(&path));
        let item = glib::clone!(
            #[strong]
            sender,
            #[strong]
            info,
            move || TrackItem::new(sender, info)
        )();
        items_front.push(item);
        items_backend.push(info);
        let progress = (process + 1) as f64 / total as f64;
        sender.input(AppMsg::Progress(progress));
    }

    // Sort tracks by tags
    let mut combined: Vec<(TrackItem, Arc<TrackInfo>)> = items_front
        .into_iter()
        .zip(items_backend.into_iter())
        .collect();

    combined.sort_by(|(_, a), (_, b)| {
        a.album()
            .cmp(&b.album())
            .then(a.disc_number().cmp(&b.disc_number()))
            .then(a.track_number().cmp(&b.track_number()))
            .then(a.path().cmp(&b.path()))
    });

    let (items_front, items_backend): (Vec<TrackItem>, Vec<Arc<TrackInfo>>) =
        combined.into_iter().unzip();

    sender.input(AppMsg::ProgressFinished);

    (items_front, items_backend)
}
