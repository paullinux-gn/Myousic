use crate::app::AppModel;
use crate::app::AppModelWidgets;
use crate::app::AppMsg;
use crate::app::update_ui;
use crate::track_item::TrackItem;
use gst::glib;
use gst::prelude::ElementExtManual;
use gst_play::*;
use relm4::ComponentSender;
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

    pub fn initial_track(&mut self, model: &mut AppModel) {
        let uri = self.make_uri();
        self.player.set_uri(Some(&uri));
        model.set_position(0.0);
        model.set_play_pause("media-playback-start-symbolic");
    }

    pub fn toggle_play_pause(&mut self) {
        if self.is_playing() {
            self.player.pause();
        } else {
            self.player.play();
        }
    }

    pub fn track_next_previous(
        &mut self,
        model: &mut AppModel,
        next_previous: i32,
        widgets: &mut AppModelWidgets,
    ) {
        if self.current_track as i32 - next_previous < self.playlist.len() as i32 {
            let index_next_track = self.current_track as i32 - next_previous;
            if index_next_track >= 0 {
                self.current_track = index_next_track as usize;
                let next_track = &self.playlist[index_next_track as usize];
                update_ui(model, next_track, widgets);
                self.play_track();
            }
        }
    }

    //TODO: Implement repeat track
    pub fn signal_handler(&self, sender: &ComponentSender<AppModel>) {
        glib::clone!(
            #[strong(rename_to=player)]
            self.player,
            #[strong]
            sender,
            move || {
                std::thread::spawn(move || {
                    for msg in player.message_bus().iter_timed(gst::ClockTime::NONE) {
                        match PlayMessage::parse(&msg) {
                            Ok(PlayMessage::EndOfStream(_)) => {
                                println!("EOS");
                                sender.input(AppMsg::TrackNext);
                            }
                            Ok(PlayMessage::Error(_msg)) => {
                                println!("Error");
                            }
                            Ok(_) => (),
                            Err(_) => unreachable!(),
                        }
                    }
                });
            }
        )();
    }

    pub fn tick(&mut self, model: &mut AppModel) {
        if self.is_playing() {
            if !model.getting_position
                && let Some(position) = self.player.position()
            {
                model.position = position.seconds() as f64;
            }
            if let Some(duration) = self.player.duration() {
                model.duration = duration.seconds() as f64;
            }
        }
    }

    pub fn get_position(&self, model: &mut AppModel, position: f64) {
        model.position = position;
        let get_pos = gst::ClockTime::from_seconds(position as u64);

        self.player.seek(get_pos);
        model.getting_position = false;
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
