// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use ashpd::WindowIdentifier;
use ashpd::desktop::background::Background;
use gtk::gio;
use gtk::glib;
use gtk::prelude::{FileExt, GtkApplicationExt, WidgetExt};
use log::error;
use relm4::prelude::*;
use relm4::tokio;
use serde::Deserialize;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::LazyLock;
use walkdir::WalkDir;

use crate::APP_ID;
use crate::AppModel;
use crate::app::AppMsg;
use crate::app::RepeatStage;
use crate::backend::gst_audio_effects::ReplayGainMode;
use crate::backend::track_info::TrackInfo;
use crate::preferences::PreferencesModel;
use crate::preferences::PreferencesMsg;

static USER_STATE_PATH: LazyLock<PathBuf> = LazyLock::new(|| glib::user_state_dir().join(APP_ID));
pub(crate) static USER_CONFIG_PATH: LazyLock<PathBuf> =
    LazyLock::new(|| glib::user_config_dir().join(APP_ID));

#[derive(Debug, Serialize, Deserialize, PartialEq, Copy, Clone)]
pub struct Settings {
    pub separate_scan_covers: bool,
    pub replay_gain: ReplayGainMode,
    pub mono_mode: bool,
    pub background_playback: bool,
    pub default_previous_button_behavior: bool,
    #[serde(default)]
    pub auto_fetch_cover_art: bool,
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Copy, Clone)]
pub struct SavedState {
    pub shuffle: bool,
    pub repeat_stage: RepeatStage,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Copy, Clone)]
pub struct WindowSize {
    pub width: i32,
    pub height: i32,
}

impl Default for WindowSize {
    fn default() -> Self {
        Self {
            width: 750,
            height: 625,
        }
    }
}

impl WindowSize {
    pub fn load() -> Self {
        let path = USER_STATE_PATH.join("window.toml");

        let window_size: Self = fs::read_to_string(path)
            .ok()
            .and_then(|content| toml::from_str(&content).ok())
            .unwrap_or_default();

        if window_size.width < 360 || window_size.height < 625 {
            WindowSize::default()
        } else {
            window_size
        }
    }

    pub fn save(&self) {
        fs::create_dir_all(&*USER_STATE_PATH).ok();
        let path = USER_STATE_PATH.join("window.toml");

        if let Ok(toml_string) = toml::to_string_pretty(self) {
            fs::write(path, toml_string).ok();
        }
    }
}

impl SavedState {
    pub fn load() -> Self {
        let path = USER_STATE_PATH.join("saved_state.toml");

        fs::read_to_string(path)
            .ok()
            .and_then(|content| toml::from_str(&content).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        fs::create_dir_all(&*USER_STATE_PATH).ok();
        let path = USER_STATE_PATH.join("saved_state.toml");

        if let Ok(toml_string) = toml::to_string_pretty(self) {
            fs::write(path, toml_string).ok();
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = USER_CONFIG_PATH.join("settings.toml");

        fs::read_to_string(path)
            .ok()
            .and_then(|content| toml::from_str(&content).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        fs::create_dir_all(&*USER_CONFIG_PATH).ok();
        let path = USER_CONFIG_PATH.join("settings.toml");

        if let Ok(toml_string) = toml::to_string_pretty(self) {
            fs::write(path, toml_string).ok();
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            separate_scan_covers: false,
            replay_gain: ReplayGainMode::default(),
            mono_mode: false,
            background_playback: false,
            default_previous_button_behavior: true,
            auto_fetch_cover_art: false,
        }
    }
}

pub fn save_music_folders(paths: &[PathBuf]) {
    let folders = paths
        .iter()
        .map(|path| gio::File::for_path(path).uri())
        .collect::<Vec<_>>()
        .join("\n");

    if let Err(error) = fs::create_dir_all(&*USER_STATE_PATH) {
        log::warn!("Could not create the state directory for the last music folders: {error}");
    } else if let Err(error) = glib::file_set_contents(
        USER_STATE_PATH.join("music-folders.txt"),
        folders.as_bytes(),
    ) {
        log::warn!("Could not save the last music folders: {error}");
    }
}

pub fn load_music_folders() -> Option<Vec<PathBuf>> {
    let folders = fs::read_to_string(USER_STATE_PATH.join("music-folders.txt")).ok()?;
    Some(
        folders
            .lines()
            .filter_map(|uri| gio::File::for_uri(uri).path())
            .filter(|path| fs::read_dir(path).is_ok())
            .collect(),
    )
}

pub fn write_txt(vec: &[PathBuf], current_track: usize, position: f64) {
    let restore_playlist = USER_STATE_PATH.join("files_for_restore.txt");
    let save_state = USER_STATE_PATH.join("saved_state.txt");

    fs::create_dir_all(&*USER_STATE_PATH).ok();

    let playlist_content = vec
        .iter()
        .map(|p| p.to_string_lossy())
        .collect::<Vec<_>>()
        .join("\n");

    fs::write(restore_playlist, playlist_content).ok();

    let state_content = format!("{}\n{}", current_track, position);
    fs::write(save_state, state_content).ok();
}

pub fn read_txt() -> (Option<Vec<PathBuf>>, usize, f64) {
    // Remove old json files for restore, since v1.5.0 Vinyl use .txt files for restore playlist
    // See this for more info:
    // https://codeberg.org/M23Snezhok/Vinyl/issues/90
    let old_restore_playlist = USER_STATE_PATH.join("files_for_restore.json");
    let old_save_state = USER_STATE_PATH.join("saved_state.json");
    if old_restore_playlist.exists() {
        fs::remove_file(old_restore_playlist).ok();
    }
    if old_save_state.exists() {
        fs::remove_file(old_save_state).ok();
    }

    let restore_playlist = USER_STATE_PATH.join("files_for_restore.txt");
    let save_state = USER_STATE_PATH.join("saved_state.txt");

    let vec: Option<Vec<PathBuf>> = fs::read_to_string(restore_playlist).ok().map(|content| {
        content
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(PathBuf::from)
            .collect::<Vec<PathBuf>>()
    });

    let (current_track, position) = fs::read_to_string(save_state)
        .ok()
        .and_then(|content| {
            let mut lines = content.lines();
            let track = lines.next()?.parse::<usize>().ok()?;
            let pos = lines.next()?.parse::<f64>().ok()?;
            Some((track, pos))
        })
        .unwrap_or((0, 0.0));

    (vec, current_track, position)
}

pub async fn open_paths(
    paths: Vec<PathBuf>,
    sender: ComponentSender<AppModel>,
    sort: bool,
    detail_scan: bool,
) -> Vec<Arc<TrackInfo>> {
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

    for (process, mut path) in received_paths.into_iter().enumerate() {
        // Try to gest host path only for path from xdg-portal
        if path.starts_with("/run/") {
            path = match xattr::get(&path, "user.document-portal.host-path") {
                Ok(o) => match o {
                    Some(p) => match str::from_utf8(&p) {
                        Ok(s) => {
                            let host_path = PathBuf::from(s);
                            // Store host path only if app has access to read
                            if host_path.exists() { host_path } else { path }
                        }
                        Err(_) => path,
                    },
                    None => path,
                },
                Err(_) => path,
            };
        }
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
            (a.path().parent().cmp(&b.path().parent()))
                .then(a.disc_number().cmp(&b.disc_number()))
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

pub async fn portal_request_background(sender: ComponentSender<PreferencesModel>) {
    let app = relm4::main_application();
    let window = app.active_window();

    if let Some(window) = window {
        let root = window.native().unwrap();
        let identifier = WindowIdentifier::from_native(&root).await;

        let result = Background::request()
            .identifier(identifier)
            .reason("Myouzic needs to run in the background to play music")
            .send()
            .await;

        match result {
            Ok(_response) => {
                return sender.input(PreferencesMsg::BackgroundGranted);
            }
            Err(_err) => {
                return sender.input(PreferencesMsg::BackgroundDenied);
            }
        };
    }
    sender.input(PreferencesMsg::BackgroundDenied);
}
