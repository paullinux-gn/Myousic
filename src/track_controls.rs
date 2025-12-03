use gst::prelude::*;
use relm4::ComponentSender;
use std::sync::MutexGuard;

use crate::app::AppModel;
use crate::app::AppMsg;
use crate::app::update_ui;
use crate::audio::audio_backend::play_track;
use crate::audio::player_state::PlayerState;

// Here the function gets i32 number -1 or 1, where -1 is the previous track, 1 is the next track
pub fn track_next_previous(
    model: &mut AppModel,
    player_state: &mut MutexGuard<'_, PlayerState>,
    next_previous: i32,
) {
    if let Some(current) = player_state.current_track
        && current as i32 - next_previous < player_state.playlist.len() as i32
    {
        let index_next_track = current as i32 - next_previous as i32;
        if index_next_track >= 0 {
            player_state.current_track = Some(index_next_track as usize);
            let next_track = &player_state.playlist[index_next_track as usize];
            update_ui(model, &next_track);
            play_track(player_state).unwrap();
        }
    }
}

pub fn tick(
    model: &mut AppModel,
    player_state: &mut MutexGuard<'_, PlayerState>,
    sender: &ComponentSender<AppModel>,
) {
    if player_state.is_playing() {
        if !model.getting_position
            && let Some(position) = player_state.playbin.query_position::<gst::ClockTime>()
        {
            model.position = position.seconds() as f64;
        }
        if let Some(duration) = player_state.playbin.query_duration::<gst::ClockTime>() {
            model.duration = duration.seconds() as f64;

            if model.position >= model.duration && model.duration > 0.0 {
                if let Some(current) = player_state.current_track
                    && model.repeat_stage
                {
                    player_state.current_track = Some(current);
                    let current_track = &player_state.playlist[current];
                    update_ui(model, current_track);
                    play_track(player_state).unwrap();
                } else {
                    sender.input(AppMsg::TrackNext);
                }
            }
        }
    }
}

pub fn get_position(
    model: &mut AppModel,
    player_state: &MutexGuard<'_, PlayerState>,
    position: f64,
) {
    model.position = position;
    let get_pos = gst::ClockTime::from_seconds(position as u64);

    let _ = player_state
        .playbin
        .seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT, get_pos);
    model.getting_position = false;
}
