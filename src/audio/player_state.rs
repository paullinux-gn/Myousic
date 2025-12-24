use crate::track_item::TrackItem;
use gst::glib;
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

    pub fn play_track(&mut self) {
        let uri = self.make_uri();
        self.player.set_uri(Some(&uri));
        self.player.play();
    }

    pub fn initial_track(&mut self) {
        let uri = self.make_uri();
        self.player.set_uri(Some(&uri));
    }

    pub fn toggle_play_pause(&mut self) {
        if self.is_playing() {
            self.player.pause();
        } else {
            self.player.play();
        }
    }

    fn make_uri(&mut self) -> String {
        let music_file = &self.playlist[self.current_track];
        let path = &music_file.path;
        glib::filename_to_uri(path, None).unwrap().to_string()
    }
}

pub fn create_state(playlist: Vec<TrackItem>) -> Arc<Mutex<PlayerState>> {
    Arc::new(Mutex::new(PlayerState {
        playlist,
        current_track: 0,
        player: gst_play::Play::default(),
    }))
}
