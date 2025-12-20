use crate::audio::player_state::PlayerState;
use anyhow;
use gst::prelude::*;

pub fn play_track(state: &mut PlayerState) -> anyhow::Result<()> {
    if let Some(index) = state.current_track {
        let music_file = &state.playlist[index];
        let path = &music_file.path;
        let uri = format!("file://{}", path.display());
        state.playbin.set_state(gst::State::Null)?;
        state.playbin.set_property("uri", &uri);
        state.playbin.set_state(gst::State::Playing)?;
    }
    Ok(())
}

pub fn toggle_play_pause(state: &mut PlayerState) -> anyhow::Result<()> {
    state.playbin.set_state(if state.is_playing() {
        gst::State::Paused
    } else {
        gst::State::Playing
    })?;
    Ok(())
}

pub fn initial_track(state: &mut PlayerState) -> anyhow::Result<()> {
    if let Some(index) = state.current_track {
        let music_file = &state.playlist[index];
        let path = &music_file.path;
        let uri = format!("file://{}", path.display());
        state.playbin.set_state(gst::State::Null)?;
        state.playbin.set_property("uri", &uri);
    }
    Ok(())
}
