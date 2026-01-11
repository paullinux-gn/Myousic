use crate::app::AppModel;
use crate::app::AppMsg;
use crate::track_item::TrackItem;
use gst::glib;
use gst::prelude::ElementExtManual;
use gst_play::*;
use relm4::ComponentSender;

#[derive(Debug)]
pub struct PlayerState {
    pub playlist: Vec<TrackItem>,
    pub current_track: usize,
    player: gst_play::Play,
}

impl PlayerState {
    pub fn new(playlist: Vec<TrackItem>, sender: &ComponentSender<AppModel>) -> Self {
        let player = {
            let player_state = gst_play::Play::default();
            let mut config = player_state.config();
            config.set_position_update_interval(100);
            player_state
        };

        let player_state = PlayerState {
            playlist,
            current_track: 0,
            player,
        };
        
        player_state.signal_handler(sender);

        player_state
    }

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

    pub fn initial_track(&mut self, sender: &ComponentSender<AppModel>) {
        let uri = self.make_uri();
        self.player.set_uri(Some(&uri));
        sender.input(AppMsg::UpdateUiInitialTrack(self.current_track));
    }

    pub fn toggle_play_pause(&mut self) {
        if self.is_playing() {
            self.player.pause();
        } else {
            self.player.play();
        }
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.player.set_volume(volume);
    }

    pub fn track_next_previous(&mut self, next_previous: i32, sender: &ComponentSender<AppModel>) {
        if self.current_track as i32 - next_previous < self.playlist.len() as i32 {
            let index_next_track = self.current_track as i32 - next_previous;
            if index_next_track >= 0 {
                let index_next = index_next_track as usize;
                self.current_track = index_next;
                sender.input(AppMsg::UpdateUiSimpleTrack(index_next));
                self.play_track();
            }
        }
    }

    fn signal_handler(&self, sender: &ComponentSender<AppModel>) {
        glib::clone!(
            #[strong(rename_to=bus)]
            self.player.message_bus(),
            #[strong]
            sender,
            move || {
                bus.set_sync_handler(move |_bus, msg| {
                    match PlayMessage::parse(msg) {
                        Ok(PlayMessage::EndOfStream(_)) => {
                            sender.input(AppMsg::RepeatOrNextTrack);
                        }
                        Ok(PlayMessage::PositionUpdated(position)) => {
                            if let Some(position) = position.position() {
                                // FIXME: Rare panic when app close
                                sender.input(AppMsg::UpdatePosition(position.seconds()));
                            }
                        }
                        Ok(PlayMessage::Error(_msg)) => {
                            sender.input(AppMsg::AdwToastBuild("Gst Error".into()));
                        }
                        Ok(_) => (),
                        Err(_) => unreachable!(),
                    }
                    gst::BusSyncReply::Drop
                });
            }
        )();
    }

    pub fn get_position(&self, position: f64) {
        let get_pos = gst::ClockTime::from_seconds(position as u64);
        self.player.seek(get_pos);
    }

    fn make_uri(&mut self) -> String {
        let music_file = &self.playlist[self.current_track];
        let path = &music_file.path;
        glib::filename_to_uri(path, None).unwrap().to_string()
    }
}
