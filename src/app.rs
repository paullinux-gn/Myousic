use gtk::gdk::Display;
use gtk::prelude::*;
use once_cell::sync::Lazy;
use relm4::abstractions::Toaster;
use relm4::prelude::*;
use relm4::typed_view::grid::TypedGridView;
use relm4::{ComponentParts, ComponentSender, adw, gtk::glib};
use relm4_components::open_dialog::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::audio::player_state::*;
use crate::metadata::make_texture;
use crate::open_files::*;
use crate::track_item::TrackItem;

static PLAYER_STATE: Lazy<Arc<Mutex<PlayerState>>> = Lazy::new(|| create_state(Vec::new()));

#[tracker::track]
#[derive(Debug)]
pub struct AppModel {
    #[tracker::no_eq]
    open_dialog_folder: Controller<OpenDialog>,
    #[tracker::no_eq]
    open_dialog_song: Controller<OpenDialog>,
    #[tracker::no_eq]
    tracks: TypedGridView<TrackItem, gtk::NoSelection>,
    #[tracker::no_eq]
    toaster: Toaster,
    label_title: String,
    label_artist: String,
    label_album: String,
    pub play_pause: &'static str,
    //FIXME: It's best not to use widgets in the AppModel
    popover: gtk::Popover,
    cover: gtk::Image,
    pub visible_main_stack_page: &'static str,
    pub position: f64,
    pub duration: f64,
    pub getting_position: bool,
    pub repeat_stage: bool,
    repeat_icon: &'static str,
    volume_value: f64,
    volume_icon: &'static str,
}

#[derive(Debug)]
pub enum AppMsg {
    OpenRequest,
    OpenResponse(PathBuf),
    OpenSong,
    AddSong(PathBuf),
    Ignore,
    TrackSelected(usize),
    TrackPlayPause,
    TrackNext,
    TrackPrevious,
    Tick,
    GetPosition(f64),
    RepeatTrack,
    ChangeVolume(f64),
    PlayNext(usize),
    ClearPlaylist,
}

#[derive(Debug)]
pub enum CommandMsg {
    OpenFiles(Vec<TrackItem>),
}

pub fn update_ui(model: &mut AppModel, track: &TrackItem) {
    model.set_label_title(track.title.to_string());
    model.set_label_artist(track.artist.to_string());
    model.set_label_album(track.album.to_string());
    model.set_duration(track.duration as f64);
    model.set_play_pause("media-playback-pause-symbolic");
    let texture = make_texture(&track.path);
    if let Some(texture) = texture {
        model.cover.set_paintable(Some(&texture));
    } else {
        model.cover.set_icon_name(Some("audio-x-generic-symbolic"));
    }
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
            #[local_ref]
            toast_overlay -> adw::ToastOverlay {
                #[name = "main_stack"]
                gtk::Stack {
                set_transition_type: gtk::StackTransitionType::Crossfade,
                add_child = &adw::ToolbarView {
                    add_top_bar = &adw::HeaderBar {
                        set_show_title: false,
                    },
                    adw::Clamp {
                        set_maximum_size: 450,
                        set_vexpand: true,
                        set_valign: gtk::Align::Fill,
                        adw::StatusPage {
                            set_margin_start: 12,
                            set_margin_end: 12,
                            set_title: "Vinyl",
                            set_description: Some("Simple Adwaita player, developed on relm4 and gst-rs"),
                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_halign: gtk::Align::Center,
                                set_homogeneous: true,
                                set_spacing: 12,
                                gtk::Button {
                                    // TODO: Add function this action
                                    set_label: "Restore playlist",
                                    set_css_classes: &["pill", "suggested-action"],
                                },
                                gtk::Button {
                                    set_label: "Open Folder",
                                    add_css_class: "pill",
                                    connect_clicked => AppMsg::OpenRequest,
                                },
                                gtk::Button {
                                    set_label: "Add Song",
                                    add_css_class: "pill",
                                    connect_clicked => AppMsg::OpenSong,
                                }
                            }
                        }
                    }
                } -> {
                    set_name: "initial_view"
                },

                #[watch]
                set_visible_child_name: model.visible_main_stack_page,

                add_child = &adw::OverlaySplitView {
                    #[wrap(Some)]
                    set_sidebar = &gtk::Box {
                        set_size_request: (350, 500),
                        set_orientation: gtk::Orientation::Vertical,
                        adw::ToolbarView {
                            add_top_bar = &adw::HeaderBar {
                                set_show_title: false,
                            },
                        },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_valign: gtk::Align::Center,
                        set_halign: gtk::Align::Fill,
                        set_hexpand: true,
                        set_vexpand: true,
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
                        gtk::Box {
                            set_halign: gtk::Align::Fill,
                            set_valign: gtk::Align::End,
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
                                gtk::Button {
                                    set_margin_end: 16,
                                    set_align: gtk::Align::Center,
                                    #[watch]
                                    set_icon_name: &model.repeat_icon,
                                    add_css_class: "flat",
                                    connect_clicked => AppMsg::RepeatTrack,
                                },
                                gtk::Button {
                                    set_margin_end: 12,
                                    set_align: gtk::Align::Center,
                                    add_css_class: "circular",
                                    set_icon_name: "media-skip-backward-symbolic",
                                    connect_clicked => AppMsg::TrackPrevious
                                },
                                gtk::Button {
                                    set_align: gtk::Align::Center,
                                    set_css_classes: &["suggested-action", "circular", "play-pause-button"],
                                    #[watch]
                                    set_icon_name: &model.play_pause,
                                    connect_clicked => AppMsg::TrackPlayPause

                                },
                                gtk::Button {
                                    set_margin_start: 12,
                                    set_align: gtk::Align::Center,
                                    add_css_class: "circular",
                                    set_icon_name: "media-skip-forward-symbolic",
                                    connect_clicked => AppMsg::TrackNext
                                },
                                gtk::MenuButton {
                                    set_margin_start: 16,
                                    set_align: gtk::Align::Center,
                                    #[watch]
                                    set_icon_name: &model.volume_icon,
                                    add_css_class: "flat",
                                    #[wrap(Some)]
                                    set_popover = &gtk::Popover {
                                        set_size_request: (50, 150),
                                        gtk::Scale {
                                            set_orientation: gtk::Orientation::Vertical,
                                            set_range: (0.0, 1.0),
                                            #[watch]
                                            set_value: model.volume_value,
                                            set_inverted: true,
                                            connect_change_value[sender] => move |_, _, value| {
                                                sender.input(AppMsg::ChangeVolume(value));
                                                gtk::glib::Propagation::Proceed
                                            },
                                        }
                                    }
                                }
                            }
                        },
                    },
                },
            },
                #[wrap(Some)]
                set_content = &adw::ToolbarView {
                    add_top_bar = &adw::HeaderBar {
                        set_show_title: false,
                        add_css_class: "menu",
                        pack_start = &gtk::MenuButton {
                            set_icon_name: "view-more-symbolic",
                            set_halign: gtk::Align::Start,
                            #[wrap(Some)]
                            #[name = "popover"]
                            set_popover = &gtk::Popover {
                                add_css_class: "menu",
                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_halign: gtk::Align::Fill,
                                    gtk::Button {
                                        add_css_class: "flat",
                                        connect_clicked => AppMsg::OpenRequest,
                                        gtk::Label {
                                            set_halign: gtk::Align::Start,
                                            set_label: "Add Folder",
                                            add_css_class: "small-title"
                                        },
                                    },
                                    gtk::Button {
                                        add_css_class: "flat",
                                        connect_clicked => AppMsg::OpenSong,
                                        gtk::Label {
                                            set_halign: gtk::Align::Start,
                                            set_label: "Add Song",
                                            add_css_class: "small-title"
                                        },
                                    },
                                    gtk::Button {
                                        add_css_class: "flat",
                                        connect_clicked => AppMsg::ClearPlaylist,
                                        gtk::Label {
                                            set_halign: gtk::Align::Start,
                                            set_label: "Clear",
                                            add_css_class: "small-title"
                                           },
                                        }
                                    },
                                },
                            },
                        },
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                            gtk::ScrolledWindow {
                                set_halign: gtk::Align::Fill,
                                set_vexpand: true,
                                set_hscrollbar_policy: gtk::PolicyType::Never,
                                set_vscrollbar_policy: gtk::PolicyType::Automatic,
                                set_propagate_natural_height: true,
                                #[local_ref]
                                tracks_view -> gtk::GridView {
                                    add_css_class: "track-list",
                                    set_single_click_activate: true,
                                },
                            }
                        },
                    },
                } -> {
                        set_name: "main_view"
                    }
                },
            }
        }
    }

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let provider = gtk::CssProvider::new();

        provider.load_from_string(include_str!("styles.css"));

        if let Some(display) = Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        let tracks: TypedGridView<TrackItem, gtk::NoSelection> = TypedGridView::new();

        let open_dialog_folder = OpenDialog::builder()
            .transient_for_native(&root)
            .launch(OpenDialogSettings {
                folder_mode: true,
                ..Default::default()
            })
            .forward(sender.input_sender(), |response| match response {
                OpenDialogResponse::Accept(path) => AppMsg::OpenResponse(path),
                OpenDialogResponse::Cancel => AppMsg::Ignore,
            });

        let open_dialog_song = {
            let audio_filter = gtk::FileFilter::new();
            audio_filter.set_name(Some("Audio Files"));

            [
                "audio/mpeg",
                "audio/wav",
                "audio/flac",
                "audio/ogg",
                "audio/aac",
                "audio/x-m4a",
            ]
            .into_iter()
            .for_each(|mime| audio_filter.add_mime_type(mime));

            OpenDialog::builder()
                .transient_for_native(&root)
                .launch(OpenDialogSettings {
                    filters: vec![audio_filter],
                    ..Default::default()
                })
                .forward(sender.input_sender(), |response| match response {
                    OpenDialogResponse::Accept(path) => AppMsg::AddSong(path),
                    OpenDialogResponse::Cancel => AppMsg::Ignore,
                })
        };

        gtk::glib::timeout_add_local(
            Duration::from_millis(100),
            glib::clone!(
                #[strong]
                sender,
                move || {
                    sender.input(AppMsg::Tick);
                    gtk::glib::ControlFlow::Continue
                }
            ),
        );

        let tracks_view = tracks.view.clone();

        let mut model = AppModel {
            open_dialog_folder,
            open_dialog_song,
            tracks,
            toaster: Toaster::default(),
            tracker: 0,
            label_album: "Album".to_string(),
            label_artist: "Artist".to_string(),
            label_title: "Title".to_string(),
            play_pause: "media-playback-start-symbolic",
            popover: gtk::Popover::new(),
            cover: gtk::Image::new(),
            visible_main_stack_page: "initial_view",
            position: 0.0,
            duration: 100.0,
            getting_position: false,
            repeat_stage: false,
            repeat_icon: "media-playlist-repeat-symbolic",
            volume_value: 1.0,
            volume_icon: "audio-volume-high-symbolic",
        };
        let toast_overlay = model.toaster.overlay_widget();
        let widgets = view_output!();
        model.cover = widgets.cover.clone();
        model.popover = widgets.popover.clone();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: AppMsg, sender: ComponentSender<Self>, _root: &Self::Root) {
        self.reset();
        match msg {
            AppMsg::OpenRequest => {
                self.open_dialog_folder.emit(OpenDialogMsg::Open);
                self.popover.set_visible(false);
            }
            AppMsg::OpenSong => {
                self.open_dialog_song.emit(OpenDialogMsg::Open);
                self.popover.set_visible(false);
            }
            AppMsg::OpenResponse(folder) => {
                sender.oneshot_command(glib::clone!(
                    #[strong]
                    sender,
                    async move {
                        let items = open_folder(folder, sender).await;
                        CommandMsg::OpenFiles(items)
                    }
                ));
            }
            AppMsg::AddSong(path) => {
                let item = open_track(path, sender);
                let mut state = PLAYER_STATE.lock().unwrap();
                if self.tracks.is_empty() {
                    state.playlist.push(item.clone());
                    self.tracks.append(item);
                    update_ui(self, &state.playlist[state.current_track]);
                    state.initial_track();
                    self.set_position(0.0);
                    self.set_play_pause("media-playback-start-symbolic");
                    self.set_visible_main_stack_page("main_view");
                } else {
                    state.playlist.push(item.clone());
                    self.tracks.append(item);
                }
                let toast = adw::Toast::builder()
                    .title("Added Song".to_string())
                    .timeout(2)
                    .build();
                self.toaster.add_toast(toast);
            }
            AppMsg::TrackSelected(index) => {
                let mut player_state = PLAYER_STATE.lock().unwrap();
                if player_state.current_track != index {
                    update_ui(self, &player_state.playlist[index]);
                    player_state.current_track = index;
                    player_state.play_track();
                }
            }
            AppMsg::TrackPlayPause => {
                let mut player_state = PLAYER_STATE.lock().unwrap();

                if player_state.is_playing() {
                    self.set_play_pause("media-playback-start-symbolic");
                } else {
                    self.set_play_pause("media-playback-pause-symbolic");
                }
                player_state.toggle_play_pause()
            }

            AppMsg::TrackNext => {
                let mut player_state = PLAYER_STATE.lock().unwrap();
                player_state.track_next_previous(self, -1);
            }
            AppMsg::TrackPrevious => {
                let mut player_state = PLAYER_STATE.lock().unwrap();
                player_state.track_next_previous(self, 1);
            }

            AppMsg::RepeatTrack => {
                if self.repeat_stage {
                    self.set_repeat_icon("media-playlist-repeat-symbolic");
                } else {
                    self.set_repeat_icon("media-playlist-repeat-song-symbolic");
                }
                self.set_repeat_stage(!self.repeat_stage);
            }
            AppMsg::Tick => {
                let mut player_state = PLAYER_STATE.lock().unwrap();
                player_state.tick(self, &sender);
            }
            AppMsg::ChangeVolume(value) => {
                self.volume_value = value;
                let player_state = PLAYER_STATE.lock().unwrap();
                player_state.player.set_volume(self.volume_value);
                if self.volume_value >= 0.8 {
                    self.set_volume_icon("audio-volume-high-symbolic");
                } else if self.volume_value >= 0.5 && self.volume_value < 0.8 {
                    self.set_volume_icon("audio-volume-medium-symbolic");
                } else if self.volume_value > 0.0 && self.volume_value < 0.5 {
                    self.set_volume_icon("audio-volume-low-symbolic");
                } else {
                    self.set_volume_icon("audio-volume-muted-symbolic");
                }
            }
            AppMsg::GetPosition(position) => {
                let player_state = PLAYER_STATE.lock().unwrap();
                player_state.get_position(self, position);
            }
            AppMsg::PlayNext(index) => {
                let mut player_state = PLAYER_STATE.lock().unwrap();
                let next_index = player_state.current_track + 1;
                let track_item = player_state.playlist[index].clone();
                player_state.playlist.insert(next_index, track_item);
                let toast = adw::Toast::builder()
                    .title("Added to Queue")
                    .timeout(2)
                    .build();
                self.toaster.add_toast(toast);
            }
            AppMsg::ClearPlaylist => {
                let mut player_state = PLAYER_STATE.lock().unwrap();
                self.popover.set_visible(false);
                player_state.clear();
                self.tracks.clear();
                self.set_visible_main_stack_page("initial_view");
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
                    self.set_visible_main_stack_page("main_view");

                    let mut state = PLAYER_STATE.lock().unwrap();
                    state.playlist.extend(items.clone());

                    let number = items.len();

                    if self.tracks.is_empty() {
                        update_ui(self, &state.playlist[state.current_track]);
                        state.initial_track();
                        self.set_position(0.0);
                        self.set_play_pause("media-playback-start-symbolic");
                    }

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
