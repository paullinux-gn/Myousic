use std::{fs, path::PathBuf, sync::LazyLock};

use gtk::glib;
use serde::{Deserialize, Serialize};

use crate::APP_ID;

pub static USER_CONFIG_PATH: LazyLock<PathBuf> =
    LazyLock::new(|| glib::user_config_dir().join(APP_ID));

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub separate_scan_covers: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            separate_scan_covers: false,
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
        let path = USER_CONFIG_PATH.join("settings.toml");

        if let Ok(toml_string) = toml::to_string_pretty(self) {
            fs::write(path, toml_string).ok();
        }
    }
}
