use crate::audio::player_state::PlayerState;
use anyhow;
use gst::glib;

pub fn play_track(state: &mut PlayerState) -> anyhow::Result<()> {
    let music_file = &state.playlist[state.current_track];
    let path = &music_file.path;
    let uri = glib::filename_to_uri(path, None).unwrap().to_string();
    state.player.set_uri(Some(&uri));
    state.player.play();
    Ok(())
}

pub fn toggle_play_pause(state: &mut PlayerState) -> anyhow::Result<()> {
    if state.is_playing() {
        state.player.pause();
    } else {
        state.player.play();
    }
    Ok(())
}

pub fn initial_track(state: &mut PlayerState) -> anyhow::Result<()> {
    let music_file = &state.playlist[state.current_track];
    let path = &music_file.path;
    let uri = glib::filename_to_uri(path, None).unwrap().to_string();
    state.player.set_uri(Some(&uri));
    Ok(())
}
