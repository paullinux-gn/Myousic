use gtk::glib::GString;
use gtk::prelude::*;
use rand::prelude::*;
use relm4::abstractions::Toaster;
use relm4::actions::*;
use relm4::adw::prelude::*;
use relm4::prelude::*;
use relm4::typed_view::grid::TypedGridView;
use relm4::typed_view::list::TypedListView;
use relm4::{ComponentParts, ComponentSender, adw, gtk::gdk, gtk::glib};
use relm4_components::open_dialog::*;
use std::path::PathBuf;
use std::sync::Arc;

use crate::about::About;
use crate::audio::player_state::PlayerState;
use crate::audio::track_info::TrackInfo;
use crate::audio::utils::{open_paths, read_json, write_json};
use crate::cover::make_texture;
use crate::lyrics_item::LyricsItem;
use crate::track_item::TrackItem;

#[tracker::track]
#[derive(Debug)]
pub struct AppModel {
    #[tracker::no_eq]
    open_dialog_folder: Controller<OpenDialogMulti>,
    #[tracker::no_eq]
    open_dialog_song: Controller<OpenDialogMulti>,
    #[tracker::no_eq]
    tracks: TypedGridView<TrackItem, gtk::NoSelection>,
    #[tracker::no_eq]
    lyrics: TypedListView<LyricsItem, gtk::NoSelection>,
    #[tracker::no_eq]
    toaster: Toaster,
    #[tracker::no_eq]
    vec_for_restore: Vec<PathBuf>,
    #[tracker::no_eq]
    player_state: PlayerState,
    play_pause: &'static str,
    position: f64,
    duration: f64,
    getting_position: bool,
    repeat_stage: RepeatStage,
    repeat_icon: &'static str,
    is_shuffle: bool,
    volume_value: f64,
    volume_icon: &'static str,
    getting_volume: bool,
    is_drag: bool,
    visible_sidebar: bool,
}

#[derive(Debug, PartialEq)]
enum RepeatStage {
    RepeatTrack,
    RepeatPlaylist,
    NotRepeat,
}

#[derive(Debug)]
pub enum AppMsg {
    OpenRequest,
    OpenResponse(Vec<PathBuf>, bool),
    OpenSong,
    Play,
    Stop,
    Pause,
    Ignore,
    Quit,
    Clear,
    TrackSelected(usize),
    TrackPlayPause,
    TrackNext,
    TrackPrevious,
    StartGetPosition,
    EndGetPosition(f64),
    GetPosition(f64),
    SeekPositonLyrics(f64),
    RepeatTrack,
    ChangeVolume(f64),
    ChangeVolumeScale(f64),
    StartChangeVolume,
    EndChangeVolume,
    ChangeVolumeIcon,
    ClearPlaylist,
    CheckRepeatStage,
    UpdateMusicBox,
    UpdateUiInitialTrack,
    UpdateUiSimpleTrack,
    UpdatePosition(u64),
    AdwToastBuild(GString),
    AdwToastTrackBuild(GString, usize),
    ShufflePlaylist,
    RestorePlaylist,
    OpenFiles(Vec<TrackItem>, Vec<Arc<TrackInfo>>),
    Progress(f64),
    ProgressFinished,
    DragEnter,
    DragLeave,
    ShowHideSidebar,
    SetSidebarVisible(bool),
}

#[derive(Debug)]
pub enum CommandMsg {
    AddFiles(Vec<TrackItem>, Vec<Arc<TrackInfo>>),
    RestoreFiles(Vec<TrackItem>, Vec<Arc<TrackInfo>>),
}

#[relm4::component(pub)]
impl Component for AppModel {
    type Init = ();
    type Input = AppMsg;
    type Output = ();
    type CommandOutput = CommandMsg;

    view! {
        #[name(main_window)]
        adw::ApplicationWindow {
            set_default_size: (750, 620),
            set_size_request: (400, 620),
            add_breakpoint = adw::Breakpoint::new(
                adw::BreakpointCondition::new_length(
                    adw::BreakpointConditionLengthType::MaxWidth,
                    700.0,
                    adw::LengthUnit::Sp,
                )
            ) {
                add_setter: (&split_view, "collapsed", Some(&true.to_value())),
            },
            gtk::Overlay {
                #[local_ref]
                toast_overlay -> adw::ToastOverlay {
                    #[name(main_stack)]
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
                                set_icon_name: Some("Vinyl"),
                                set_margin_start: 12,
                                set_margin_end: 12,
                                set_title: "Vinyl",
                                set_description: Some("Select file or folder, or drag file or folder from your file manager here."),
                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_halign: gtk::Align::Center,
                                    set_homogeneous: true,
                                    set_spacing: 12,
                                    gtk::Button {
                                        set_label: "Restore playlist",
                                        set_css_classes: &["pill", "suggested-action"],
                                        connect_clicked => AppMsg::RestorePlaylist,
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
                    #[name(split_view)]
                    add_child = &adw::OverlaySplitView {
                        #[watch]
                        set_show_sidebar: model.visible_sidebar,
                        #[wrap(Some)]
                        set_sidebar = &gtk::Box {
                            set_size_request: (350, 500),
                            set_orientation: gtk::Orientation::Vertical,
                            adw::ToolbarView {
                                add_top_bar = &adw::HeaderBar {
                                    #[name(view_switcher)]
                                    #[wrap(Some)]
                                    set_title_widget = &adw::ViewSwitcher {
                                        set_policy: adw::ViewSwitcherPolicy::Wide,
                                        set_visible: true,
                                        set_stack: Some(&view_stack),
                                    },
                                    #[name(colapsed_button)]
                                    pack_end = &gtk::Button {
                                        set_visible: false,
                                        set_icon_name: "go-previous-symbolic",
                                        connect_clicked => AppMsg::SetSidebarVisible(false)
                                    }
                                },

                                #[wrap(Some)]
                                #[name(view_stack)]
                                set_content = &adw::ViewStack {
                                    set_vexpand: true,
                                    set_enable_transitions: true,
                                    set_transition_duration: 100,
                                    add_titled_with_icon[Some("Player"), "Player", "audio-x-generic-symbolic"] = &gtk::Box {
                                        set_orientation: gtk::Orientation::Vertical,
                                        set_valign: gtk::Align::Center,
                                        set_halign: gtk::Align::Fill,
                                        set_hexpand: true,
                                        set_vexpand: true,
                                        set_margin_top: 32,
                                        gtk::Box {
                                            #[name(cover)]
                                            gtk::Image {
                                                add_css_class: "song-cover",
                                                set_icon_name: Some("Vinyl"),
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
                                                add_css_class: "song-details",
                                                gtk::Box {
                                                    set_valign: gtk::Align::Center,
                                                    set_orientation: gtk::Orientation::Vertical,
                                                    #[name(title)]
                                                    gtk::Label {
                                                        set_width_chars: 20,
                                                        set_margin_start: 24,
                                                        set_margin_end: 24,
                                                        add_css_class: "song-title",
                                                        set_label: "Title",
                                                        set_ellipsize: gtk::pango::EllipsizeMode::Middle,
                                                    },
                                                    #[name(artist)]
                                                    gtk::Label {
                                                        set_width_chars: 25,
                                                        set_margin_start: 24,
                                                        set_margin_end: 24,
                                                        add_css_class: "song-artist",
                                                        set_label: "Artist",
                                                        set_ellipsize: gtk::pango::EllipsizeMode::Middle,
                                                    },
                                                    #[name(album)]
                                                    gtk::Label {
                                                        set_width_chars: 25,
                                                        set_margin_start: 24,
                                                        set_margin_end: 24,
                                                        add_css_class: "song-album",
                                                        set_label: "Album",
                                                        set_ellipsize: gtk::pango::EllipsizeMode::Middle,
                                                    },
                                                },
                                                gtk::Scale {
                                                    set_orientation: gtk::Orientation::Horizontal,
                                                    set_margin_start: 24,
                                                    set_margin_end: 24,
                                                    set_margin_top: 8,
                                                    #[watch]
                                                    set_range: (0.0, model.duration),
                                                    #[watch]
                                                    set_value: model.position,
                                                    connect_change_value[sender] => move |_, _, value| {
                                                        sender.input(AppMsg::GetPosition(value));
                                                        gtk::glib::Propagation::Stop
                                                    },
                                                    add_controller = gtk::EventControllerLegacy {
                                                        set_propagation_phase: gtk::PropagationPhase::Capture,
                                                        connect_event[sender] => move |controller, event| {
                                                            match event.event_type() {
                                                                gdk::EventType::ButtonPress => {
                                                                    sender.input(AppMsg::StartGetPosition);
                                                                },
                                                                gdk::EventType::ButtonRelease => {
                                                                    // FIXME: We shouldn't get position from widget
                                                                    let scale = controller.widget().unwrap()
                                                                        .downcast::<gtk::Scale>()
                                                                        .unwrap();
                                                                    let value = scale.value();
                                                                    sender.input(AppMsg::EndGetPosition(value));
                                                                },
                                                                _ => {}
                                                            }
                                                            gtk::glib::Propagation::Proceed
                                                        },
                                                    },
                                                },
                                                gtk::Box {
                                                    set_orientation: gtk::Orientation::Horizontal,
                                                    gtk::Label {
                                                        add_css_class: "numeric",
                                                        #[watch]
                                                        set_class_active: ("accent", model.getting_position),
                                                        set_margin_start: 24,
                                                        #[watch]
                                                        set_label: &format!("{:02}:{:02}", model.position as u32 / 60, model.position as u32  % 60),
                                                    },
                                                    gtk::Label {
                                                        add_css_class: "numeric",
                                                        set_halign: gtk::Align::End,
                                                        set_hexpand: true,
                                                        set_margin_end: 24,
                                                        #[watch]
                                                        set_label: &format!("{:02}:{:02}", model.duration as u32 / 60, model.duration as u32  % 60),
                                                    }
                                                },

                                                gtk::Box {
                                                    set_orientation: gtk::Orientation::Vertical,
                                                    set_align: gtk::Align::Center,
                                                    set_margin_bottom: 24,
                                                    gtk::Box {
                                                        set_orientation: gtk::Orientation::Horizontal,
                                                        gtk::Button {
                                                            set_margin_end: 12,
                                                            set_align: gtk::Align::Center,
                                                            add_css_class: "circular",
                                                            set_icon_name: "media-skip-backward-symbolic",
                                                            connect_clicked => AppMsg::TrackPrevious
                                                        },
                                                        gtk::Button {
                                                            set_align: gtk::Align::Center,
                                                            set_css_classes: &["suggested-action", "pill"],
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
                                                    },
                                                    gtk::Box {
                                                        set_align: gtk::Align::Center,
                                                        set_orientation: gtk::Orientation::Horizontal,
                                                        set_margin_top: 8,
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
                                                                        sender.input(AppMsg::ChangeVolumeScale(value));
                                                                        gtk::glib::Propagation::Stop
                                                                    },
                                                                    add_controller = gtk::EventControllerLegacy {
                                                                        set_propagation_phase: gtk::PropagationPhase::Capture,
                                                                        connect_event[sender] => move |_, event| {
                                                                            match event.event_type() {
                                                                                gdk::EventType::ButtonPress => {
                                                                                    sender.input(AppMsg::StartChangeVolume);
                                                                                },
                                                                                gdk::EventType::ButtonRelease => {
                                                                                    sender.input(AppMsg::EndChangeVolume);
                                                                                },
                                                                                _ => {}
                                                                            }
                                                                            gtk::glib::Propagation::Proceed
                                                                        },
                                                                    },
                                                                }
                                                            }
                                                        },
                                                        gtk::Button {
                                                            set_margin_start: 3,
                                                            set_margin_end: 3,
                                                            set_align: gtk::Align::Center,
                                                            set_icon_name: "media-playlist-shuffle-symbolic",
                                                            add_css_class: "flat",
                                                            #[watch]
                                                            set_class_active: ("accent", model.is_shuffle),
                                                            connect_clicked => AppMsg::ShufflePlaylist,
                                                        },
                                                        gtk::Button {
                                                            set_margin_end: 16,
                                                            set_align: gtk::Align::Center,
                                                            #[watch]
                                                            set_icon_name: &model.repeat_icon,
                                                            add_css_class: "flat",
                                                            connect_clicked => AppMsg::RepeatTrack,
                                                        },
                                                    }
                                                }
                                            },
                                        }
                                    },
                                    add_titled_with_icon[Some("Lyrics"), "Lyrics", "view-continuous-symbolic"] = &gtk::Overlay {
                                        #[name(lyrics_stack)]
                                        gtk::Stack {
                                            set_transition_type: gtk::StackTransitionType::Crossfade,
                                            add_child = &gtk::Box {
                                                set_orientation: gtk::Orientation::Vertical,
                                                gtk::ScrolledWindow {
                                                    set_halign: gtk::Align::Fill,
                                                    set_vexpand: true,
                                                    set_hscrollbar_policy: gtk::PolicyType::Never,
                                                    set_vscrollbar_policy: gtk::PolicyType::Automatic,
                                                    set_propagate_natural_height: true,
                                                    #[local_ref]
                                                    lyrics_view -> gtk::ListView {
                                                        add_css_class: "transparent-list",
                                                        set_single_click_activate: true,
                                                    },
                                                }
                                            } -> {
                                                set_name: "lyrics"
                                            },
                                            add_child = &adw::Clamp {
                                                set_maximum_size: 450,
                                                set_vexpand: true,
                                                set_valign: gtk::Align::Fill,
                                                adw::StatusPage {
                                                    set_margin_start: 12,
                                                    set_margin_end: 12,
                                                    set_title: "No lyrics available",
                                                    set_icon_name: Some("system-search-symbolic"),
                                                }
                                            } -> {
                                                set_name: "empty_lyrics"
                                            },
                                            set_visible_child_name: "empty_lyrics",
                                        }
                                    }
                                },
                            },
                        },

                    #[wrap(Some)]
                    set_content = &adw::ToolbarView {
                        add_top_bar = &adw::HeaderBar {
                            set_show_title: false,
                            add_css_class: "menu",
                            pack_start = &gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                gtk::MenuButton {
                                    set_icon_name: "open-menu-symbolic",
                                    set_halign: gtk::Align::Start,
                                    #[wrap(Some)]
                                    set_popover = &gtk::PopoverMenu::from_model(Some(&main_menu)),
                                },
                                gtk::Button {
                                    set_icon_name: "sidebar-show-symbolic",
                                    add_css_class: "flat",
                                    #[watch]
                                    set_class_active: ("accent", !model.visible_sidebar),
                                    connect_clicked => AppMsg::ShowHideSidebar
                                },
                            },
                        },
                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                #[name(progress_bar)]
                                gtk::ProgressBar {
                                    set_visible: false,
                                    add_css_class: "osd",
                                },
                                #[name(main_list_stack)]
                                gtk::Stack {
                                    add_child = &adw::Clamp {
                                        set_maximum_size: 250,
                                        set_vexpand: true,
                                        set_valign: gtk::Align::Fill,
                                        adw::StatusPage {
                                            set_icon_name: Some("audio-x-generic-symbolic"),
                                            set_description: Some("You're playlist will be show here."),
                                        }
                                    } -> {
                                        set_name: "empty_playlist",
                                    },
                                    add_child = &gtk::ScrolledWindow {
                                        set_halign: gtk::Align::Fill,
                                        set_vexpand: true,
                                        set_hscrollbar_policy: gtk::PolicyType::Never,
                                        set_vscrollbar_policy: gtk::PolicyType::Automatic,
                                        set_propagate_natural_height: true,
                                        #[local_ref]
                                        tracks_view -> gtk::GridView {
                                            add_css_class: "transparent-list",
                                            set_single_click_activate: true,
                                        },
                                    } -> {
                                        set_name: "full_playlist",
                                    },
                                }
                            },
                        },
                    } -> {
                            set_name: "main_view"
                    }
                },
            },
            add_overlay = &adw::Clamp {
                set_can_target: false,
                add_css_class: "overlay-layer",
                #[watch]
                set_class_active: ("visible", model.is_drag),
                set_maximum_size: 700,
                set_vexpand: true,
                set_align: gtk::Align::Fill,
                adw::StatusPage {
                    set_align: gtk::Align::Center,
                    set_icon_name: Some("audio-x-generic-symbolic"),
                    set_margin_start: 12,
                    set_margin_end: 12,
                    set_title: "Drop song or folder here",
                    set_width_request: 300,
                    set_hexpand: true,
                }
            },
                add_controller = gtk::DropTarget {
                    set_actions: gdk::DragAction::COPY,
                    set_types: &[gdk::FileList::static_type()],
                    connect_drop[sender] => move |_target, value, _x, _y| {
                        if let Ok(file_list) = value.get::<gdk::FileList>() {
                            let files: Vec<PathBuf> = file_list
                                .files()
                                .into_iter()
                                .filter_map(|f| f.path())
                                .collect();
                            sender.input(AppMsg::OpenResponse(files, true));
                            return true;
                        }
                        false
                    },
                    connect_enter[sender] => move |_target, _x, _y| {
                        sender.input(AppMsg::DragEnter);
                        gdk::DragAction::COPY
                    },
                    connect_leave[sender] => move |_target| {
                        sender.input(AppMsg::DragLeave);
                    },
                }
            }
        }
    }

    menu! {
        main_menu: {
            custom: "main_menu",
            "Add Folder" => ActionOpenRequest,
            "Add Song" => ActionOpenSong,
            "Clear" => ActionClearPlaylist,
            "Reload library" => ActionReloadLibrary,
            section! {
                "About" => ActionAbout
            },
            section! {
                "Quit" => ActionQuit
            }
        }
    }

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let app = relm4::main_application();
        app.set_accelerators_for_action::<ActionOpenRequest>(&["<primary>F"]);
        app.set_accelerators_for_action::<ActionOpenSong>(&["<primary>S"]);
        app.set_accelerators_for_action::<ActionClearPlaylist>(&["<primary>L"]);
        app.set_accelerators_for_action::<ActionQuit>(&["<primary>Q"]);
        app.set_accelerators_for_action::<ActionReloadLibrary>(&["<primary>R"]);

        let tracks: TypedGridView<TrackItem, gtk::NoSelection> = TypedGridView::new();
        let lyrics: TypedListView<LyricsItem, gtk::NoSelection> = TypedListView::new();

        let open_dialog_folder = OpenDialogMulti::builder()
            .transient_for_native(&root)
            .launch(OpenDialogSettings {
                folder_mode: true,
                ..Default::default()
            })
            .forward(sender.input_sender(), |response| match response {
                OpenDialogResponse::Accept(paths) => AppMsg::OpenResponse(paths, true),
                OpenDialogResponse::Cancel => AppMsg::Ignore,
            });

        let open_dialog_song = {
            let audio_filter = gtk::FileFilter::new();
            audio_filter.set_name(Some("Audio Files"));

            ["audio/*"]
                .into_iter()
                .for_each(|mime| audio_filter.add_mime_type(mime));

            OpenDialogMulti::builder()
                .transient_for_native(&root)
                .launch(OpenDialogSettings {
                    filters: vec![audio_filter],
                    ..Default::default()
                })
                .forward(sender.input_sender(), |response| match response {
                    OpenDialogResponse::Accept(paths) => AppMsg::OpenResponse(paths, true),
                    OpenDialogResponse::Cancel => AppMsg::Ignore,
                })
        };

        open_dialog_song.widget().set_title("Select song");
        open_dialog_folder.widget().set_title("Select folder");

        let player_state = glib::clone!(
            #[strong]
            sender,
            move || PlayerState::new(Vec::new(), sender)
        )();

        let model = AppModel {
            open_dialog_folder,
            open_dialog_song,
            player_state,
            vec_for_restore: Vec::new(),
            tracks,
            lyrics,
            toaster: Toaster::default(),
            tracker: 0,
            play_pause: "media-playback-start-symbolic",
            position: 0.0,
            duration: 100.0,
            getting_position: false,
            getting_volume: false,
            repeat_stage: RepeatStage::NotRepeat,
            repeat_icon: "media-playlist-consecutive-symbolic",
            is_shuffle: false,
            volume_value: 1.0,
            volume_icon: "audio-volume-high-symbolic",
            is_drag: false,
            visible_sidebar: true,
        };
        let tracks_view = &model.tracks.view;
        let lyrics_view = &model.lyrics.view;
        let toast_overlay = model.toaster.overlay_widget();
        let widgets = view_output!();

        glib::clone!(
            #[strong]
            sender,
            #[weak(rename_to=split_view)]
            widgets.split_view,
            move || {
                split_view.connect_show_sidebar_notify({
                    move |sv| {
                        sender.input(AppMsg::SetSidebarVisible(sv.shows_sidebar()));
                    }
                });
            }
        )();

        glib::clone!(
            #[weak(rename_to=button)]
            widgets.colapsed_button,
            #[weak(rename_to=split_view)]
            widgets.split_view,
            move || {
                split_view.connect_collapsed_notify({
                    move |sv| {
                        button.set_visible(sv.is_collapsed());
                    }
                });
            }
        )();

        let action_reload_library: RelmAction<ActionReloadLibrary> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.input(AppMsg::Clear);
                    sender.input(AppMsg::RestorePlaylist);
                }
            ))
        };

        let action_open_request: RelmAction<ActionOpenRequest> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.input(AppMsg::OpenRequest);
                }
            ))
        };

        let action_open_song: RelmAction<ActionOpenSong> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.input(AppMsg::OpenSong);
                }
            ))
        };

        let action_clear_playlist: RelmAction<ActionClearPlaylist> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.input(AppMsg::ClearPlaylist);
                }
            ))
        };

        let action_quit: RelmAction<ActionQuit> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.input(AppMsg::Quit);
                }
            ))
        };

        let about = About::builder().launch(()).detach();

        let about_action: RelmAction<ActionAbout> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong(rename_to=window)]
                root,
                move |_| about.widgets().dialog.present(Some(&window))
            ))
        };

        let mut actions_group = RelmActionGroup::<MainMenuActionGroup>::new();
        actions_group.add_action(action_open_request);
        actions_group.add_action(action_open_song);
        actions_group.add_action(action_clear_playlist);
        actions_group.add_action(action_quit);
        actions_group.add_action(about_action);
        actions_group.add_action(action_reload_library);
        actions_group.register_for_widget(&widgets.main_window);

        // App handles track/folder from file manager or from args
        glib::clone!(
            #[strong]
            sender,
            move || {
                let _ = crate::APP_SENDER.set(sender);
            }
        )();

        gtk::glib::idle_add_local_once({
            move || {
                if let Some(path) = crate::OPEN_FILE.lock().unwrap().take() {
                    sender.input(AppMsg::OpenResponse(path, true));
                }
            }
        });

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        self.reset();
        let mut rng = rand::rng();
        match message {
            AppMsg::OpenRequest => self.open_dialog_folder.emit(OpenDialogMsg::Open),
            AppMsg::OpenSong => self.open_dialog_song.emit(OpenDialogMsg::Open),
            AppMsg::ShufflePlaylist => self.set_is_shuffle(!self.is_shuffle),
            AppMsg::Stop => self.player_state.stop(),
            AppMsg::DragEnter => self.set_is_drag(true),
            AppMsg::DragLeave => self.set_is_drag(false),
            AppMsg::ShowHideSidebar => self.set_visible_sidebar(!self.visible_sidebar),
            AppMsg::SetSidebarVisible(visible) => self.set_visible_sidebar(visible),
            AppMsg::Clear => {
                widgets
                    .main_list_stack
                    .set_visible_child_name("empty_playlist");
                let current_track = self.player_state.current_track();
                self.player_state.clear();
                self.tracks.clear();
                self.player_state.set_current_track(current_track);
                widgets.title.set_label("Title");
                widgets.artist.set_label("Artist");
                widgets.album.set_label("Album");
                self.set_duration(100.0);
                widgets.cover.set_icon_name(Some("Vinyl"));
                if !self.vec_for_restore.is_empty() {
                    write_json(
                        &self.vec_for_restore,
                        self.player_state.current_track(),
                        self.position,
                    );
                }
            }
            AppMsg::Play => {
                self.player_state.play();
                self.set_play_pause("media-playback-pause-symbolic");
            }
            AppMsg::Pause => {
                self.player_state.pause();
                self.set_play_pause("media-playback-start-symbolic");
            }
            AppMsg::Quit => {
                let gtk_app = relm4::main_application();
                gtk_app.quit();
            }
            AppMsg::Progress(process) => {
                widgets.main_stack.set_visible_child_name("main_view");
                widgets.progress_bar.set_visible(true);
                widgets.progress_bar.set_fraction(process);
            }
            AppMsg::ProgressFinished => {
                widgets.progress_bar.set_visible(false);
                widgets
                    .main_list_stack
                    .set_visible_child_name("full_playlist");
            }
            AppMsg::TrackNext => {
                if self.is_shuffle {
                    let random_index = rng.random_range(0..self.player_state.len());
                    self.player_state.set_current_track(random_index);
                    sender.input(AppMsg::UpdateUiSimpleTrack);
                    self.player_state.play_track();
                } else {
                    self.player_state.track_next();
                }
                self.player_state.seek_position(0.0)
            }
            AppMsg::TrackPrevious => {
                // TODO: Implement tracks history
                if self.is_shuffle {
                    let random_index = rng.random_range(0..self.player_state.len());
                    self.player_state.set_current_track(random_index);
                    sender.input(AppMsg::UpdateUiSimpleTrack);
                    self.player_state.play_track()
                } else {
                    self.player_state.track_previous()
                }
                self.player_state.seek_position(0.0)
            }
            AppMsg::UpdateMusicBox => {
                let track = &self.player_state.get_track();
                widgets.title.set_label(track.title());
                widgets.artist.set_label(track.artist());
                widgets.album.set_label(track.album());
                self.lyrics.clear();
                let lyrics = track.lyrics();
                if !lyrics.is_empty() {
                    for (position, text) in lyrics.iter() {
                        if text.is_empty() {
                            continue;
                        }
                        let lyric_item = glib::clone!(
                            #[strong]
                            sender,
                            #[strong]
                            text,
                            #[strong]
                            position,
                            move || LyricsItem::new(sender, text, position)
                        )();
                        self.lyrics.append(lyric_item);
                        widgets.lyrics_stack.set_visible_child_name("lyrics");
                    }
                } else {
                    widgets.lyrics_stack.set_visible_child_name("empty_lyrics");
                }
                self.set_duration(track.duration() as f64);

                // FIXME: Too much CPU usage
                // TODO: Need implement cache
                let (sender_async_channel, receiver) = async_channel::bounded(1);

                glib::clone!(
                    #[strong(rename_to = path)]
                    self.player_state.get_track().path(),
                    #[strong]
                    sender_async_channel,
                    move || {
                        gtk::gio::spawn_blocking(move || {
                            let texture = make_texture(&path);

                            sender_async_channel.send_blocking(texture).unwrap();
                        });
                    }
                )();

                glib::spawn_future_local(glib::clone!(
                    #[weak(rename_to = cover)]
                    widgets.cover,
                    async move {
                        if let Ok(texture) = receiver.recv().await {
                            if let Some(texture) = texture {
                                cover.set_paintable(Some(&texture));
                            } else {
                                cover.set_icon_name(Some("Vinyl"));
                            }
                        }
                    }
                ));
            }
            AppMsg::UpdateUiInitialTrack => {
                sender.input(AppMsg::UpdateMusicBox);
                self.set_play_pause("media-playback-start-symbolic");
            }
            AppMsg::UpdateUiSimpleTrack => {
                sender.input(AppMsg::UpdateMusicBox);
                self.set_position(0.0);
                self.set_play_pause("media-playback-pause-symbolic");
            }
            AppMsg::AdwToastBuild(message) => {
                let toast = adw::Toast::builder().title(message).timeout(2).build();
                self.toaster.add_toast(toast);
            }
            AppMsg::AdwToastTrackBuild(message, index) => {
                let toast = adw::Toast::builder()
                    .title(message)
                    .timeout(4)
                    .button_label("Play")
                    .build();
                glib::clone!(
                    #[strong]
                    sender,
                    #[weak]
                    toast,
                    #[strong]
                    index,
                    move || {
                        toast.connect_button_clicked(move |this| {
                            this.dismiss();
                            sender.input(AppMsg::TrackSelected(index));
                        });
                    }
                )();
                self.toaster.add_toast(toast);
            }
            AppMsg::CheckRepeatStage => {
                match self.repeat_stage {
                    RepeatStage::NotRepeat => {
                        if self.player_state.current_track() == self.player_state.len() - 1 {
                            self.player_state.set_current_track(0);
                            sender.input(AppMsg::Pause);
                            sender.input(AppMsg::UpdateUiInitialTrack);
                        } else {
                            sender.input(AppMsg::TrackNext);
                        }
                    }
                    RepeatStage::RepeatTrack => self.player_state.play_track(),
                    RepeatStage::RepeatPlaylist => {
                        if self.player_state.current_track() == self.player_state.len() - 1 {
                            self.player_state.set_current_track(0);
                            self.player_state.play_track();
                            sender.input(AppMsg::UpdateMusicBox);
                        }
                    }
                }
            }
            AppMsg::UpdatePosition(position) => {
                if self.player_state.is_playing() && !self.getting_position {
                    self.set_position(position as f64);
                }
            }
            AppMsg::GetPosition(position) => {
                self.set_position(position);
            }
            AppMsg::StartGetPosition => {
                self.set_getting_position(true);
            }
            AppMsg::EndGetPosition(value) => {
                self.set_position(value);
                self.player_state.seek_position(self.position);
                self.set_getting_position(false);
            }
            AppMsg::SeekPositonLyrics(value) => {
                if value > self.duration {
                    sender.input(AppMsg::AdwToastBuild("Positon not found".into()))
                } else {
                    self.set_position(value);
                    self.player_state.seek_position(self.position);
                }
            }
            AppMsg::OpenResponse(paths, sort) => {
                sender.oneshot_command(glib::clone!(
                    #[strong]
                    sender,
                    async move {
                        let (items_front, items_backend) = open_paths(paths, sender, sort).await;
                        CommandMsg::AddFiles(items_front, items_backend)
                    }
                ));
            }
            AppMsg::TrackSelected(index) => {
                if self.player_state.current_track() != index {
                    self.player_state.set_current_track(index);
                    sender.input(AppMsg::UpdateUiSimpleTrack);
                    self.player_state.seek_position(0.0);
                    self.player_state.play_track();
                } else {
                    sender.input(AppMsg::TrackPlayPause);
                }
            }
            AppMsg::TrackPlayPause => {
                if self.player_state.is_playing() {
                    self.set_play_pause("media-playback-start-symbolic");
                } else {
                    self.set_play_pause("media-playback-pause-symbolic");
                }
                self.player_state.toggle_play_pause();
            }
            AppMsg::RepeatTrack => {
                self.set_repeat_stage(match self.repeat_stage {
                    RepeatStage::NotRepeat => RepeatStage::RepeatPlaylist,
                    RepeatStage::RepeatPlaylist => RepeatStage::RepeatTrack,
                    RepeatStage::RepeatTrack => RepeatStage::NotRepeat,
                });
                self.set_repeat_icon(match self.repeat_stage {
                    RepeatStage::RepeatTrack => "media-playlist-repeat-song-symbolic",
                    RepeatStage::RepeatPlaylist => "media-playlist-repeat-symbolic",
                    RepeatStage::NotRepeat => "media-playlist-consecutive-symbolic",
                });
            }
            AppMsg::ChangeVolume(value) => {
                if !self.getting_volume {
                    self.set_volume_value(value);
                    sender.input(AppMsg::ChangeVolumeIcon);
                }
            }
            AppMsg::ChangeVolumeScale(value) => {
                self.set_volume_value(value);
                self.player_state.set_volume(value);
                sender.input(AppMsg::ChangeVolumeIcon);
            }
            AppMsg::StartChangeVolume => {
                self.set_getting_volume(true);
            }
            AppMsg::EndChangeVolume => {
                self.set_getting_volume(false);
            }
            AppMsg::ChangeVolumeIcon => {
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
            AppMsg::ClearPlaylist => {
                sender.input(AppMsg::Clear);
                self.vec_for_restore.clear();
                widgets.main_stack.set_visible_child_name("initial_view");
            }
            AppMsg::RestorePlaylist => {
                if self.vec_for_restore.is_empty() {
                    let (vec, current_track, position) = read_json();
                    if let Some(vec) = vec {
                        self.set_vec_for_restore(vec);
                        self.player_state.set_current_track(current_track);
                        self.set_position(position);
                        self.player_state.seek_position(position);
                        sender.input(AppMsg::RestorePlaylist);
                    } else {
                        sender.input(AppMsg::AdwToastBuild(
                            "Playlist for restore not found".into(),
                        ));
                    }
                } else {
                    sender.oneshot_command(glib::clone!(
                        #[strong]
                        sender,
                        #[strong(rename_to=vec_for_restore)]
                        self.vec_for_restore,
                        async move {
                            let (items_front, items_backend) =
                                open_paths(vec_for_restore, sender, false).await;
                            CommandMsg::RestoreFiles(items_front, items_backend)
                        }
                    ));
                }
            }
            AppMsg::OpenFiles(items_front, items_backend) => {
                let message = if items_front.is_empty() {
                    "There are no tracks available".into()
                } else {
                    self.player_state.extend(items_backend);
                    if self.tracks.is_empty() {
                        self.player_state.initial_track();
                    }
                    let len = items_front.len();
                    for item in items_front.into_iter() {
                        self.tracks.append(item);
                    }
                    if len == 1 {
                        return sender.input(AppMsg::AdwToastTrackBuild(
                            "Added track".into(),
                            self.player_state.len() - 1,
                        ));
                    } else {
                        format!("Added {} tracks", len).into()
                    }
                };
                sender.input(AppMsg::AdwToastBuild(message));
            }
            AppMsg::Ignore => {}
        }
        self.update_view(widgets, sender);
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            CommandMsg::AddFiles(items_front, items_backend) => {
                for item in items_backend.iter() {
                    let path = glib::clone!(
                        #[strong(rename_to=path)]
                        item.path(),
                        move || path
                    )();
                    self.vec_for_restore.push(path);
                }
                sender.input(AppMsg::OpenFiles(items_front, items_backend));
            }

            CommandMsg::RestoreFiles(items_front, items_backend) => {
                sender.input(AppMsg::OpenFiles(items_front, items_backend));
            }
        }
    }

    fn shutdown(&mut self, _widgets: &mut Self::Widgets, _output: relm4::Sender<Self::Output>) {
        if !self.vec_for_restore.is_empty() {
            write_json(
                &self.vec_for_restore,
                self.player_state.current_track(),
                self.position,
            )
        }
    }
}

relm4::new_action_group!(MainMenuActionGroup, "main_menu_action_group");

relm4::new_stateless_action!(ActionOpenRequest, MainMenuActionGroup, "open_request");
relm4::new_stateless_action!(ActionOpenSong, MainMenuActionGroup, "open_song");
relm4::new_stateless_action!(ActionClearPlaylist, MainMenuActionGroup, "clear_playlist");
relm4::new_stateless_action!(ActionQuit, MainMenuActionGroup, "quit");
relm4::new_stateless_action!(ActionAbout, MainMenuActionGroup, "about");
relm4::new_stateless_action!(ActionReloadLibrary, MainMenuActionGroup, "reload_library");
