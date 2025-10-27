use crate::track_item::TrackItem;
use gst::prelude::*;
use std::sync::{Arc, Mutex};

pub struct PlayerState {
    pub playlist: Vec<TrackItem>,
    pub current_track: Option<usize>,
    pub playbin: gst::Element,
}

impl PlayerState {
    pub fn is_playing(&self) -> bool {
        self.playbin.current_state() == gst::State::Playing
    }
}

pub fn create_state(playlist: Vec<TrackItem>) -> Arc<Mutex<PlayerState>> {
    Arc::new(Mutex::new(PlayerState {
        playlist,
        current_track: None,
        playbin: gst::ElementFactory::make("playbin").build().unwrap(),
    }))
}
