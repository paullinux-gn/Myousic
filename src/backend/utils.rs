// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::gio;
use gtk::glib;
use log::error;
use relm4::prelude::*;
use relm4::tokio;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::LazyLock;
use walkdir::WalkDir;

use crate::APP_ID;
use crate::AppModel;
use crate::app::AppMsg;
use crate::backend::track_info::TrackInfo;

static USER_STATE_PATH: LazyLock<PathBuf> = LazyLock::new(|| glib::user_state_dir().join(APP_ID));

pub fn write_json(vec: &Vec<PathBuf>, current_track: usize, position: f64) {
    let restore_playlist = USER_STATE_PATH.join("files_for_restore.json");
    let save_state = USER_STATE_PATH.join("saved_state.json");
    fs::create_dir_all(&*USER_STATE_PATH).ok();
    if let Ok(json) = serde_json::to_string(vec) {
        fs::write(restore_playlist, json).ok();
    }
    if let Ok(json) = serde_json::to_string(&(current_track, position)) {
        fs::write(save_state, json).ok();
    }
}

pub fn read_json() -> (Option<Vec<PathBuf>>, usize, f64) {
    let restore_playlist = USER_STATE_PATH.join("files_for_restore.json");
    let save_state = USER_STATE_PATH.join("saved_state.json");
    let vec: Option<Vec<PathBuf>> = fs::read_to_string(restore_playlist)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let (current_track, position): (usize, f64) = fs::read_to_string(save_state)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or((0, 0.0));
    (vec, current_track, position)
}

pub async fn open_paths(
    paths: Vec<PathBuf>,
    sender: ComponentSender<AppModel>,
    sort: bool,
    detail_scan: bool,
) -> Vec<Arc<TrackInfo>> {
    sender.input(AppMsg::Progress(0.0));

    if let Err(e) = sender.input_sender().send(AppMsg::Progress(0.0)) {
        error!("Failed to send Progress: {:?}", e);
    }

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
                        let (mime_type, _) = gio::content_type_guess(Some(p), None);
                        mime_type.starts_with("audio")
                            && !mime_type.ends_with("x-mpegurl")
                            && !mime_type.contains("midi")
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    })
    .await
    .unwrap();

    let total = received_paths.len();
    let mut items_backend = Vec::new();

    for (process, path) in received_paths.into_iter().enumerate() {
        let info = Arc::new(TrackInfo::new(&path, detail_scan));
        items_backend.push(info);
        let progress = (process + 1) as f64 / total as f64;
        if let Err(e) = sender.input_sender().send(AppMsg::Progress(progress)) {
            error!("Failed to send Progress: {:?}", e);
        }
    }

    // Sort tracks by tags
    if sort {
        items_backend.sort_by(|a, b| {
            a.disc_number()
                .cmp(&b.disc_number())
                .then(a.path().parent().cmp(&b.path().parent()))
                .then(a.track_number().cmp(&b.track_number()))
                .then(a.path().cmp(b.path()))
        });
        if let Err(e) = sender.input_sender().send(AppMsg::ProgressFinished) {
            error!("Failed to send ProgressFinished: {:?}", e);
        }
        return items_backend;
    }
    if let Err(e) = sender.input_sender().send(AppMsg::ProgressFinished) {
        error!("Failed to send ProgressFinished: {:?}", e);
    }

    items_backend
}
