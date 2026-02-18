use gtk::glib;
use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;

static USER_DATA_PATH: LazyLock<PathBuf> =
    LazyLock::new(|| glib::user_data_dir().join("page.codeberg.M23Snezhok.Vinyl"));
static USER_STATE_PATH: LazyLock<PathBuf> =
    LazyLock::new(|| glib::user_state_dir().join("page.codeberg.M23Snezhok.Vinyl"));

pub fn write_json(vec: &Vec<PathBuf>, current_track: usize, position: f64) {
    let restore_playlist = USER_DATA_PATH.join("files_for_restore.json");
    let save_state = USER_STATE_PATH.join("saved_state.json");
    fs::create_dir_all(&*USER_DATA_PATH).ok();
    fs::create_dir_all(&*USER_STATE_PATH).ok();
    if let Ok(json) = serde_json::to_string(vec) {
        fs::write(restore_playlist, json).ok();
    }
    if let Ok(json) = serde_json::to_string(&(current_track, position)) {
        fs::write(save_state, json).ok();
    }
}

pub fn read_json() -> (Option<Vec<PathBuf>>, usize, f64) {
    let restore_playlist = USER_DATA_PATH.join("files_for_restore.json");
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
