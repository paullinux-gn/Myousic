use gst::prelude::*;
use gtk::gio;
use gtk::prelude::*;
use once_cell::sync::Lazy;
use relm4::abstractions::Toaster;
use relm4::prelude::*;
use relm4::typed_view::grid::TypedGridView;
use relm4::{ComponentParts, ComponentSender, adw};
use relm4_components::open_dialog::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::audio::audio_backend::play_track;
use crate::audio::audio_backend::toggle_play_pause;
use crate::audio::player_state::PlayerState;
use crate::audio::player_state::create_state;
use crate::open_files::open_files;
use crate::track_item::TrackItem;

static PLAYER_STATE: Lazy<Arc<Mutex<PlayerState>>> = Lazy::new(|| create_state(Vec::new()));

#[tracker::track]
#[derive(Debug)]
pub struct AppModel {
    #[tracker::no_eq]
    open_dialog: Controller<OpenDialog>,
    #[tracker::no_eq]
    tracks: TypedGridView<TrackItem, gtk::NoSelection>,
    #[tracker::no_eq]
    toaster: Toaster,
    label_title: String,
    label_artist: String,
    label_album: String,
    play_pause: String,
    currently_playing: bool,
    cover: gtk::Image,
    position: f64,
    duration: f64,
    getting_position: bool,
    repeat_stage: bool,
    repeat_icon: String,
    volume_value: f64,
    volume_icon: String,
}

#[derive(Debug)]
pub enum AppMsg {
    OpenRequest,
    OpenResponse(PathBuf),
    Ignore,
    TrackSelected(TrackItem, usize),
    TrackPlayPause,
    TrackNext,
    TrackPrevious,
    Tick,
    GetPosition(f64),
    RepeatTrack,
    ChangeVolume(f64),
    PlayNext(TrackItem),
}

#[derive(Debug)]
pub enum CommandMsg {
    OpenFiles(Vec<TrackItem>),
}

#[relm4::component(pub)]
impl Component for AppModel {
    type Init = ();
    type Input = AppMsg;
    type Output = ();
    type CommandOutput = CommandMsg;

    view! {
    adw::ApplicationWindow {
        set_default_width: 750,
        set_default_height: 600,
        adw::OverlaySplitView
        {
            #[wrap(Some)]
            set_sidebar = &gtk::Box
            {
                set_size_request: (350, 500),
                set_orientation: gtk::Orientation::Vertical,
                set_vexpand: true,
                set_hexpand: true,
                adw::ToolbarView{
                    add_top_bar = &adw::HeaderBar {
                        set_show_title: false,
                    },
                },

            gtk::Box {
                set_hexpand: true,
                set_vexpand: true,
                set_orientation: gtk::Orientation::Vertical,
                set_halign: gtk::Align::Fill,
                set_valign: gtk::Align::Center,
                set_margin_top: 32,
                gtk::Box {
                    #[name = "cover"]
                    gtk::Image {
                        add_css_class: "song-cover",
                        set_overflow: gtk::Overflow::Hidden,
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_pixel_size: 250,
                        set_margin_all: 16
                    }
                },

                gtk::Overlay {
                    set_hexpand: true,
                    gtk::Box {
                        set_halign: gtk::Align::Fill,
                        set_valign: gtk::Align::End,
                        set_vexpand: true,
                        set_hexpand: true,
                        set_orientation: gtk::Orientation::Vertical,
                        gtk::Label {
                            #[watch]
                            set_label: &model.label_title,
                            add_css_class: "large-label",
                            set_ellipsize: gtk::pango::EllipsizeMode::End,
                        },
                        gtk::Label {
                            #[watch]
                            set_label: &model.label_artist,
                            set_ellipsize: gtk::pango::EllipsizeMode::End,
                        },
                        gtk::Label {
                            #[watch]
                            set_label: &model.label_album,
                            set_ellipsize: gtk::pango::EllipsizeMode::End,
                        },
                        gtk::Scale {
                            set_orientation: gtk::Orientation::Horizontal,
                            set_hexpand: true,
                            set_margin_start: 24,
                            set_margin_end: 24,
                            set_margin_top: 24,
                            #[watch]
                            set_range: (0.0, model.duration),
                            #[watch]
                            set_value: model.position,
                            // FIXME: Stop play track without reason
                            // TODO: Seek to value after drag complete
                            connect_change_value[sender] => move |_, _, value| {
                                    sender.input(AppMsg::GetPosition(value));
                                    gtk::glib::Propagation::Stop
                            },
                        },
                        gtk::Box {
                            set_orientation: gtk::Orientation::Horizontal,
                            set_hexpand: true,
                            set_margin_bottom: 24,
                            gtk::Label {
                                set_margin_start: 24,
                                #[watch]
                                set_label: &format!("{:02}:{:02}", model.position as u32 / 60, model.position as u32  % 60),
                            },
                            gtk::Label {
                                set_halign: gtk::Align::End,
                                set_hexpand: true,
                                set_margin_end: 24,
                                #[watch]
                                set_label: &format!("{:02}:{:02}", model.duration as u32 / 60, model.duration as u32  % 60),
                            }
                        },

                        gtk::Box {
                            set_orientation: gtk::Orientation::Horizontal,
                            set_align: gtk::Align::Center,
                            set_margin_bottom: 24,
                            gtk::Button
                            {
                                set_align: gtk::Align::Center,
                                set_margin_end: 16,
                                #[watch]
                                set_icon_name: &model.repeat_icon,
                                add_css_class: "flat",
                                connect_clicked => AppMsg::RepeatTrack,
                            },
                            gtk::Button
                            {
                                set_margin_end: 12,
                                set_align: gtk::Align::Center,
                                add_css_class: "next-previous-button",
                                set_icon_name: "media-skip-backward-symbolic",
                                connect_clicked => AppMsg::TrackPrevious
                            },
                            gtk::Button
                            {
                                set_align: gtk::Align::Center,
                                add_css_class: "play-pause-button",
                                #[watch]
                                set_icon_name: &model.play_pause,
                                connect_clicked => AppMsg::TrackPlayPause

                            },
                            gtk::Button
                            {
                                set_margin_start: 12,
                                set_align: gtk::Align::Center,
                                add_css_class: "next-previous-button",
                                set_icon_name: "media-skip-forward-symbolic",
                                connect_clicked => AppMsg::TrackNext
                            },
                            gtk::MenuButton
                            {
                                set_margin_start: 16,
                                set_align: gtk::Align::Center,
                                #[watch]
                                set_icon_name: &model.volume_icon,
                                add_css_class: "flat",
                                set_popover: Some(&sound_popover)
                            }
                        }
                    },
                },
            },
        },
            #[wrap(Some)]
            set_content = &adw::ToolbarView {
                add_top_bar = &adw::HeaderBar {
                    set_halign: gtk::Align::Fill,
                    set_show_title: false,
                    pack_start = &gtk::Button {
                            set_icon_name: "folder-new-symbolic",
                            set_halign: gtk::Align::Start,
                            connect_clicked => AppMsg::OpenRequest,
                        }
                },
                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    #[local_ref]
                        toast_overlay -> adw::ToastOverlay {
                            gtk::ScrolledWindow {
                                set_halign: gtk::Align::Fill,
                                set_vexpand: true,
                                #[local_ref]
                                tracks_view -> gtk::GridView {
                                    set_vexpand: true,
                                    set_margin_start: 10,
                                    set_margin_end: 10,
                                    add_css_class: "track-list",
                                },
                            }
                        },
                    },
                },
            },
            #[name = "sound_popover"]
            gtk::Popover {
                set_vexpand: true,
                set_hexpand: true,
                set_halign: gtk::Align::Fill,
                set_valign: gtk::Align::Fill,
                set_size_request: (50, 150),
                gtk::Scale {
                    set_orientation: gtk::Orientation::Vertical,
                    set_valign: gtk::Align::Fill,
                    set_halign: gtk::Align::Fill,
                    set_range: (0.0, 1.0),
                    #[watch]
                    set_value: model.volume_value,
                    set_vexpand: true,
                    set_inverted: true,
                    connect_change_value[sender] => move |_, _, value| {
                            sender.input(AppMsg::ChangeVolume(value));
                            gtk::glib::Propagation::Proceed
                    },
                }
            }
        }
    }

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let provider = gtk::CssProvider::new();

        let path = std::env::current_dir().unwrap().join("src/styles.css");

        provider.load_from_file(&gio::File::for_path(path));

        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        let tracks: TypedGridView<TrackItem, gtk::NoSelection> = TypedGridView::new();

        let sender_clone = sender.clone();

        let open_dialog = OpenDialog::builder()
            .transient_for_native(&root)
            .launch(OpenDialogSettings {
                folder_mode: true,
                ..Default::default()
            })
            .forward(sender.input_sender(), |response| match response {
                OpenDialogResponse::Accept(path) => AppMsg::OpenResponse(path),
                OpenDialogResponse::Cancel => AppMsg::Ignore,
            });

        gtk::glib::timeout_add_local(Duration::from_millis(50), move || {
            sender_clone.input(AppMsg::Tick);
            gtk::glib::ControlFlow::Continue
        });

        let tracks_view = tracks.view.clone();

        let mut model = AppModel {
            open_dialog,
            tracks,
            toaster: Toaster::default(),
            tracker: 0,
            label_album: "Album".to_string(),
            label_artist: "Artist".to_string(),
            label_title: "Title".to_string(),
            play_pause: "media-playback-start-symbolic".to_string(),
            currently_playing: false,
            cover: gtk::Image::new(),
            position: 0.0,
            duration: 100.0,
            getting_position: false,
            repeat_stage: false,
            repeat_icon: "media-playlist-repeat-symbolic".to_string(),
            volume_value: 1.0,
            volume_icon: "audio-volume-high-symbolic".to_string(),
        };
        let toast_overlay = model.toaster.overlay_widget();
        let widgets = view_output!();
        model.cover = widgets.cover.clone();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: AppMsg, sender: ComponentSender<Self>, _root: &Self::Root) {
        self.reset();
        match msg {
            AppMsg::OpenRequest => {
                self.open_dialog.emit(OpenDialogMsg::Open);
            }
            AppMsg::OpenResponse(folder) => {
                let sender_clone = sender.clone();
                sender.oneshot_command(async move {
                    let items = open_files(folder, sender_clone).await;
                    CommandMsg::OpenFiles(items)
                });
            }
            AppMsg::TrackSelected(track_item, index) => {
                let mut player_state = PLAYER_STATE.lock().unwrap();
                if !(player_state.current_track == Some(index)) {
                    self.set_label_title(track_item.title);
                    self.set_label_artist(track_item.artist);
                    self.set_label_album(track_item.album);
                    self.set_play_pause("media-playback-pause-symbolic".to_string());
                    self.set_currently_playing(true);
                    if let Some(texture) = &track_item.texture {
                        self.cover.set_paintable(Some(texture));
                    } else {
                        self.cover.set_icon_name(Some("audio-x-generic-symbolic"));
                    }
                    self.cover.set_pixel_size(250);
                    player_state.current_track = Some(index);
                    play_track(&mut player_state).unwrap();
                }
            }
            AppMsg::TrackPlayPause => {
                let mut player_state = PLAYER_STATE.lock().unwrap();

                if self.currently_playing {
                    self.set_play_pause("media-playback-start-symbolic".to_string());
                } else {
                    self.set_play_pause("media-playback-pause-symbolic".to_string());
                }
                self.set_currently_playing(!self.currently_playing);
                if let Err(_) = toggle_play_pause(&mut player_state) {
                    return;
                }
            }

            AppMsg::TrackNext => {
                self.set_play_pause("media-playback-pause-symbolic".to_string());
                self.set_currently_playing(true);
                let mut player_state = PLAYER_STATE.lock().unwrap();
                if let Some(current) = player_state.current_track
                    && current + 1 < player_state.playlist.len()
                {
                    player_state.current_track = Some(current + 1);
                    let next_track = &player_state.playlist[current + 1];
                    self.set_label_title(next_track.title.to_string());
                    self.set_label_artist(next_track.artist.to_string());
                    self.set_label_album(next_track.album.to_string());
                    if let Some(texture) = &next_track.texture {
                        self.cover.set_paintable(Some(texture));
                    } else {
                        self.cover.set_icon_name(Some("audio-x-generic-symbolic"));
                    }
                    play_track(&mut player_state).unwrap();
                }
            }
            AppMsg::TrackPrevious => {
                self.set_play_pause("media-playback-pause-symbolic".to_string());
                self.set_currently_playing(true);
                let mut player_state = PLAYER_STATE.lock().unwrap();
                if let Some(current) = player_state.current_track
                    && current - 1 < player_state.playlist.len()
                {
                    player_state.current_track = Some(current - 1);
                    let previous_track = &player_state.playlist[current - 1];
                    self.set_label_title(previous_track.title.to_string());
                    self.set_label_artist(previous_track.artist.to_string());
                    self.set_label_album(previous_track.album.to_string());
                    if let Some(texture) = &previous_track.texture {
                        self.cover.set_paintable(Some(texture));
                    } else {
                        self.cover.set_icon_name(Some("audio-x-generic-symbolic"));
                    }
                    play_track(&mut player_state).unwrap();
                }
            }

            AppMsg::RepeatTrack => {
                if self.repeat_stage {
                    self.set_repeat_icon("media-playlist-repeat-symbolic".to_string());
                } else {
                    self.set_repeat_icon("media-playlist-repeat-song-symbolic".to_string());
                }
                self.set_repeat_stage(!self.repeat_stage);
            }
            AppMsg::Tick => {
                let mut player_state = PLAYER_STATE.lock().unwrap();

                if player_state.is_playing() {
                    if !self.getting_position
                        && let Some(position) =
                            player_state.playbin.query_position::<gst::ClockTime>()
                    {
                        self.position = position.seconds() as f64;
                    }
                    if let Some(duration) = player_state.playbin.query_duration::<gst::ClockTime>()
                    {
                        self.duration = duration.seconds() as f64;

                        // Auto-next track without gst lol:D
                        if self.position >= self.duration && self.duration > 0.0 {
                            if let Some(current) = player_state.current_track
                                && self.repeat_stage
                            {
                                player_state.current_track = Some(current);
                                let current_track = &player_state.playlist[current];
                                self.set_label_title(current_track.title.to_string());
                                self.set_label_artist(current_track.artist.to_string());
                                self.set_label_album(current_track.album.to_string());
                                play_track(&mut player_state).unwrap();
                            } else {
                                sender.input(AppMsg::TrackNext);
                            }
                        }
                    }
                }
            }
            AppMsg::ChangeVolume(value) => {
                self.volume_value = value;
                let player_state = PLAYER_STATE.lock().unwrap();
                player_state
                    .playbin
                    .set_property("volume", self.volume_value);
                if self.volume_value >= 0.8 {
                    self.set_volume_icon("audio-volume-high-symbolic".to_string());
                } else if self.volume_value >= 0.5 && self.volume_value < 0.8 {
                    self.set_volume_icon("audio-volume-medium-symbolic".to_string());
                } else if self.volume_value > 0.0 && self.volume_value < 0.5 {
                    self.set_volume_icon("audio-volume-low-symbolic".to_string());
                } else {
                    self.set_volume_icon("audio-volume-muted-symbolic".to_string());
                }
            }
            AppMsg::GetPosition(position) => {
                self.position = position;
                let player_state = PLAYER_STATE.lock().unwrap();
                let get_pos = gst::ClockTime::from_seconds(position as u64);

                let _ = player_state
                    .playbin
                    .seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT, get_pos);
                self.getting_position = false;
            }
            AppMsg::PlayNext(track_item) => {
                let mut player_state = PLAYER_STATE.lock().unwrap();
                if let Some(current_index) = player_state.current_track {
                    let next_index = current_index + 1;
                    player_state.playlist.insert(next_index, track_item);
                } else {
                    player_state.playlist.insert(0, track_item);
                }
            }
            AppMsg::Ignore => {}
        }
    }

    fn update_cmd(
        &mut self,
        message: CommandMsg,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            CommandMsg::OpenFiles(items) => {
                if items.is_empty() {
                    let toast = adw::Toast::builder()
                        .title("There are no tracks in the catalog")
                        .timeout(2)
                        .build();
                    self.toaster.add_toast(toast);
                } else {
                    self.tracks.clear();

                    let mut state = PLAYER_STATE.lock().unwrap();
                    state.playlist = items.clone();

                    let number = items.len();

                    for item in items.iter() {
                        self.tracks.append(item.clone());
                    }

                    let toast = adw::Toast::builder()
                        .title(format!("Added {} tracks", number))
                        .timeout(2)
                        .build();
                    self.toaster.add_toast(toast);
                }
            }
        }
    }
}
