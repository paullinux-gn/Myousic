use crate::app::AppModel;
use crate::app::AppMsg;
use crate::audio::playlist::Playlist;
use crate::track_item::TrackItem;
use gst::glib;
use gst::prelude::ElementExtManual;
use gst_play::*;
use relm4::ComponentSender;

#[derive(Debug)]
pub struct PlayerState {
    playlist: Playlist,
    player: gst_play::Play,
    sender: ComponentSender<AppModel>,
}

impl PlayerState {
    pub fn new(playlist: Vec<TrackItem>, sender: ComponentSender<AppModel>) -> Self {
        let player = {
            let player_state = gst_play::Play::default();
            let mut config = player_state.config();
            config.set_position_update_interval(100);
            player_state
        };

        let player_state = PlayerState {
            playlist: Playlist::new(playlist),
            player,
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
    }

    pub fn initial_track(&mut self) {
        let uri = self.make_uri();
        self.player.set_uri(Some(&uri));
        self.sender.input(AppMsg::UpdateUiInitialTrack);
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
        let music_file = &self.playlist.get_track();
        let path = &music_file.path;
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

    pub fn get_track(&self) -> &TrackItem {
        self.playlist.get_track()
    }

    pub fn push(&mut self, item: TrackItem) {
        self.playlist.main_list.push(item)
    }

    pub fn extend(&mut self, vec: Vec<TrackItem>) {
        self.playlist.main_list.extend(vec)
    }
}
