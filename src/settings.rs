use std::{fs, path::PathBuf, sync::LazyLock};

use gtk::glib;
use serde::{Deserialize, Serialize};

use crate::{APP_ID, backend::gst_audio_effects::ReplayGainMode};

pub static USER_CONFIG_PATH: LazyLock<PathBuf> =
    LazyLock::new(|| glib::user_config_dir().join(APP_ID));

#[derive(Debug, Serialize, Deserialize, PartialEq, Default, Copy, Clone)]
pub struct Settings {
    pub separate_scan_covers: bool,
    pub replay_gain: ReplayGainMode,
    pub mono_mode: bool,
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
        let path = USER_CONFIG_PATH.join("settings.toml");

        if let Ok(toml_string) = toml::to_string_pretty(self) {
            fs::write(path, toml_string).ok();
        }
    }
}
