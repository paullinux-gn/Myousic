use crate::track_item::TrackItem;
use gst::prelude::ElementExtManual;
use gst_play::*;
use std::sync::{Arc, Mutex};

pub struct PlayerState {
    pub playlist: Vec<TrackItem>,
    pub current_track: usize,
    pub player: gst_play::Play,
}

impl PlayerState {
    pub fn is_playing(&self) -> bool {
        self.player.pipeline().current_state() == gst::State::Playing
    }

    pub fn clear(&mut self) {
        self.player.stop();
        self.playlist = Default::default();
        self.current_track = Default::default()
    }
}

pub fn create_state(playlist: Vec<TrackItem>) -> Arc<Mutex<PlayerState>> {
    Arc::new(Mutex::new(PlayerState {
        playlist,
        current_track: 0,
        player: gst_play::Play::default(),
    }))
}
