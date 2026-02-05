use crate::app::AppModel;
use crate::app::AppMsg;
use crate::audio::mpris::MprisController;
use crate::audio::playlist::Playlist;
use crate::audio::track_info::TrackInfo;
use gst::glib;
use gst::prelude::ElementExtManual;
use gst_play::*;
use relm4::ComponentSender;
use std::sync::Arc;

#[derive(Debug)]
pub struct PlayerState {
    playlist: Playlist,
    player: gst_play::Play,
    sender: ComponentSender<AppModel>,
    mpris: MprisController,
}

impl PlayerState {
    pub fn new(playlist: Vec<Arc<TrackInfo>>, sender: ComponentSender<AppModel>) -> Self {
        let player = {
            let player_state = gst_play::Play::default();
            let mut config = player_state.config();
            config.set_position_update_interval(100);
            player_state
        };

        let player_state = PlayerState {
            playlist: Playlist::new(playlist),
            player,
            mpris: MprisController::new(&sender),
            sender,
        };

        player_state.signal_handler();

        player_state
    }

    pub fn is_playing(&self) -> bool {
        self.player.pipeline().current_state() == gst::State::Playing
    }

    pub fn clear(&mut self) {
        self.player.stop();
        self.playlist = Playlist::new(Vec::new());
    }

    pub fn play_track(&mut self) {
        let uri = self.make_uri();
        self.player.set_uri(Some(&uri));
        self.player.play();
        self.mpris.set_playing();
    }

    pub fn initial_track(&mut self) {
        let uri = self.make_uri();
        self.player.set_uri(Some(&uri));
        self.mpris.set_paused();
        self.sender.input(AppMsg::UpdateUiInitialTrack);
    }

    pub fn toggle_play_pause(&mut self) {
        if self.is_playing() {
            self.pause();
        } else {
            self.play();
        }
    }

    pub fn play(&mut self) {
        self.player.play();
        self.mpris.set_playing();
    }

    pub fn pause(&mut self) {
        self.player.pause();
        self.mpris.set_paused();
    }

    pub fn stop(&mut self) {
        self.player.stop();
        self.mpris.set_stopped();
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.player.set_volume(volume);
    }

    pub fn track_next(&mut self) {
        self.playlist.track_next();
        self.sender.input(AppMsg::UpdateUiSimpleTrack);
        self.play_track();
    }

    pub fn track_previous(&mut self) {
        self.playlist.track_previous();
        self.sender.input(AppMsg::UpdateUiSimpleTrack);
        self.play_track();
    }
    fn signal_handler(&self) {
        glib::clone!(
            #[strong(rename_to=bus)]
            self.player.message_bus(),
            #[strong(rename_to=sender)]
            self.sender,
            move || {
                bus.set_sync_handler(move |_bus, msg| {
                    match PlayMessage::parse(msg) {
                        Ok(PlayMessage::EndOfStream(_)) => {
                            sender.input(AppMsg::RepeatOrNextTrack);
                        }
                        Ok(PlayMessage::PositionUpdated(position)) => {
                            if let Some(position) = position.position() {
                                //  I'm not sure if this is a good solution, but I have no idea how else to fix panic when app is closing
                                #[allow(clippy::absurd_extreme_comparisons)]
                                let _ = sender.input(AppMsg::UpdatePosition(position.seconds()));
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

    pub fn seek_position(&self, position: f64) {
        let get_pos = gst::ClockTime::from_seconds(position as u64);
        self.player.seek(get_pos);
        self.mpris.set_position(position as u64);
    }

    fn make_uri(&mut self) -> String {
        let music_file = &self.playlist.get_track();
        let path = &music_file.path();
        self.mpris.set_track(music_file);
        glib::filename_to_uri(path, None).unwrap().to_string()
    }

    pub fn set_current_track(&mut self, new_index: usize) {
        self.playlist.set_current_track(new_index);
    }

    pub fn current_track(&self) -> usize {
        self.playlist.current_track
    }

    pub fn len(&self) -> usize {
        self.playlist.main_list.len()
    }

    pub fn get_track(&self) -> &TrackInfo {
        self.playlist.get_track()
    }

    pub fn extend(&mut self, vec: Vec<Arc<TrackInfo>>) {
        self.playlist.main_list.extend(vec)
    }
}
