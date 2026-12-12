// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::glib::GString;
use gtk::prelude::WidgetExt;
use gtk::{FileLauncher, gio, prelude::*};
use rand::prelude::*;
use relm4::abstractions::Toaster;
use relm4::adw::prelude::*;
use relm4::prelude::*;
use relm4::typed_view::list::TypedListView;
use relm4::{ComponentParts, ComponentSender, adw, gtk::gdk, gtk::glib};
use relm4_components::open_dialog::*;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crate::about::About;
use crate::backend::cover_cache::CoverCache;
use crate::backend::lyrics::{LyricLines, active_lyric_index, cached_online, fetch_online};
use crate::backend::online_cover::{self, CoverQuery, Release, SearchResult};
use crate::backend::player_state::PlayerState;
use crate::backend::track_info::TrackInfo;
use crate::backend::utils::{
    SavedState, WindowSize, load_music_folders, open_paths, read_txt, save_music_folders, write_txt,
};
use crate::backend::waveform::{self, BARS as WAVEFORM_BARS};
use crate::bottom_bar::{BottomBarModel, BottomBarMsg};
use crate::drag_overlay::DragOverlayModel;
use crate::init::{
    init_controllers, init_dialogs, open_startup_source, register_shortcuts, ui_signals_handler,
};
use crate::interface::Interface;
use crate::lyrics_item::{LyricsItem, setup_text_fade};
use crate::menu::{MenuModel, MenuMsg};
use crate::preferences::{PreferencesModel, PreferencesMsg};
use crate::sheet_layout::SheetMsg::SetLyrics;
use crate::sheet_layout::{SheetModel, SheetMsg};
use crate::track_item::TrackItem;
use crate::tracklist::{PlaylistModel, PlaylistMsg};
use crate::{ATTRIBUTE_HOST_PATH, fl};

const SIDEBAR_COVER_WIDTH: i32 = 250;

#[tracker::track]
#[derive(Debug)]
pub struct AppModel {
    #[tracker::no_eq]
    open_dialog_folder: Controller<OpenDialogMulti>,
    #[tracker::no_eq]
    open_dialog_song: Controller<OpenDialogMulti>,
    #[tracker::no_eq]
    playlist: Controller<PlaylistModel>,
    #[tracker::no_eq]
    bottom_bar: Controller<BottomBarModel>,
    #[tracker::no_eq]
    sheet_layout: Controller<SheetModel>,
    #[tracker::no_eq]
    menu: Controller<MenuModel>,
    #[tracker::no_eq]
    drag_overlay: Controller<DragOverlayModel>,
    #[tracker::no_eq]
    preferences: Controller<PreferencesModel>,
    #[do_not_track]
    interface: Rc<Interface>,
    #[tracker::no_eq]
    lyrics: TypedListView<LyricsItem, gtk::NoSelection>,
    #[tracker::no_eq]
    toaster: Toaster,
    vec_for_restore: Vec<PathBuf>,
    playlist_folder_title: String,
    #[tracker::no_eq]
    player_state: PlayerState,
    #[do_not_track]
    cover_requests: HashSet<String>,
    #[do_not_track]
    automatic_cover_attempts: HashSet<String>,
    play_pause: &'static str,
    #[do_not_track]
    waveform: Rc<Cell<[f32; WAVEFORM_BARS]>>,
    #[do_not_track]
    waveform_job: Option<(PathBuf, Arc<AtomicBool>)>,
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
    current_lyrics: LyricLines,
    #[do_not_track]
    online_lyrics: HashMap<PathBuf, LyricLines>,
    #[do_not_track]
    lyrics_requests: HashSet<PathBuf>,
    #[do_not_track]
    lyrics_auto_track: Option<PathBuf>,
    current_lyrics_index: usize,
    is_scroll_lyrics: bool,
    vec_for_remove: Vec<usize>,
    action_bar_revealed: bool,
    saved_state: SavedState,
    window_size: WindowSize,
}

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize, Default)]
pub enum RepeatStage {
    RepeatTrack,
    RepeatPlaylist,
    #[default]
    NotRepeat,
}

#[derive(Debug)]
pub enum AppMsg {
    OpenRequest,
    OpenStartupPlaylist,
    OpenMusicFolders(Vec<PathBuf>),
    OpenResponse(Vec<PathBuf>, bool),
    OpenSong,
    Play,
    Stop,
    Pause,
    Ignore,
    Quit,
    Clear,
    ClearPlaylist,
    ShowAboutDialog,
    TrackSelected(usize),
    TrackPlayPause,
    TrackNext,
    TrackPrevious,
    StartGetPosition,
    EndGetPosition(f64),
    GetPosition(f64),
    SeekPositonLyrics(f64),
    PositionForward,
    PositionBackward,
    RepeatTrack,
    VolumeUp,
    VolumeDown,
    ChangeVolume(f64),
    ChangeVolumeScale(f64),
    StartChangeVolume,
    EndChangeVolume,
    ChangeVolumeIcon,
    NotifyTrackEnd,
    UpdateMusicBox,
    RefreshCurrentCover,
    RefreshLyrics,
    WaveformReady([f32; WAVEFORM_BARS]),
    FetchLyrics,
    UpdateUiInitialTrack,
    UpdateUiSimpleTrack,
    UpdatePosition(f64),
    AdwToastBuild(GString),
    AdwToastTrackBuild(GString),
    ShufflePlaylist,
    SetShufflePlaylist(bool),
    RestorePlaylist,
    AddFilesToPlaylist(Vec<Arc<TrackInfo>>),
    Progress(f64),
    ProgressFinished,
    DragEnter,
    DragLeave,
    ToggleSidebar,
    SetSidebarVisible(bool),
    ScrollLyrics(f64),
    CenterLyrics,
    ToggleSearch,
    SetRepeatStage(RepeatStage),
    ChangeStackChild,
    StartLyricsScroll,
    EndLyricsScroll,
    CopyLyricsLine,
    SetReplayGainMode,
    SetDetailScan(bool),
    SetCheckButtonStatus(bool),
    OpenPrimaryMenu,
    OpenCurrentDirectory,
    NextLineLyrics,
    PreviousLineLyrics,
    SetMonoSound,
    ShowWindow,
    RequestCloseWindow,
    SelectionModeToggle,
    TrackSelectedSelectionMode(u32),
    AddToVecForRemove(u32),
    RemoveFromVecForRemove(u32),
    RemoveTracks,
    SelectionModeToggleWithTrack(u32),
    SelectRangeTracks(u32),
    SetActionBarVisible(bool),
    ChangeBottomBar(bool),
    ToggleSelectAllTracks,
    ChangeSelectAllTracksIcon(String),
    ShowPreferencesDialog,
    ShowInterfaceDialog,
    FindCoverArt { automatic: bool },
    DownloadCoverArt(CoverQuery, Release),
    EscapeSelectionMode,
}

#[derive(Debug)]
pub enum CommandMsg {
    AddFiles(Vec<Arc<TrackInfo>>),
    Waveform(Arc<AtomicBool>, Option<[f32; WAVEFORM_BARS]>),
    RestoreFiles(Vec<Arc<TrackInfo>>),
    CoverLookup(CoverQuery, bool, Result<SearchResult, String>),
    LyricsLookup(PathBuf, Result<Option<LyricLines>, String>),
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
            add_css_class: "vinyl-window",
            set_default_size: (model.window_size.width, model.window_size.height),
            set_size_request: (360, 625),
            set_title: Some("Myouzic"),
            add_breakpoint = adw::Breakpoint::new(
                adw::BreakpointCondition::new_length(
                    adw::BreakpointConditionLengthType::MaxWidth,
                    700.0,
                    adw::LengthUnit::Sp,
                )
            ) {
                add_setter: (&split_view, "collapsed", Some(&true.to_value())),
            },
            connect_close_request[sender] => move |_| {
                sender.input(AppMsg::RequestCloseWindow);
                glib::Propagation::Stop
            },
            #[name(main_overlay)]
            gtk::Overlay {
                #[local_ref]
                toast_overlay -> adw::ToastOverlay {
                    #[name(main_stack)]
                    gtk::Stack {
                    set_transition_type: gtk::StackTransitionType::Crossfade,
                    add_child = &adw::ToolbarView {
                        add_css_class: "vinyl-start-page",
                        add_top_bar = &adw::HeaderBar {
                            set_show_title: false,
                            #[name(start_menu)]
                            pack_start = &gtk::MenuButton {
                                set_icon_name: "open-menu-symbolic",
                                set_tooltip_text: Some(&fl!("main-menu")),
                                set_menu_model: model.menu.widget().menu_model().as_ref(),
                            },
                        },
                        adw::Clamp {
                            set_maximum_size: 450,
                            set_vexpand: false,
                            set_valign: gtk::Align::Fill,
                            adw::StatusPage {
                                set_margin_start: 12,
                                set_margin_end: 12,
                                set_icon_name: Some(&fl!("title")),
                                set_title: "Myouzic",
                                set_description: Some(&fl!("initial-description")),
                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_halign: gtk::Align::Center,
                                    set_spacing: 12,
                                    gtk::Box {
                                        set_homogeneous: true,
                                        set_orientation: gtk::Orientation::Vertical,
                                        set_halign: gtk::Align::Center,
                                        set_spacing: 12,
                                        #[name(restore_button)]
                                        gtk::Button {
                                            set_label: &fl!("restore-playlist"),
                                            set_css_classes: &["pill", "suggested-action"],
                                            connect_clicked => AppMsg::RestorePlaylist,
                                        },
                                        gtk::Button {
                                            set_label: &fl!("open-folder"),
                                            add_css_class: "pill",
                                            connect_clicked => AppMsg::OpenRequest,
                                        },
                                        gtk::Button {
                                            set_label: &fl!("add-song"),
                                            add_css_class: "pill",
                                            connect_clicked => AppMsg::OpenSong,
                                        },
                                    },
                                    gtk::Box {
                                        set_margin_top: 5,
                                        set_orientation: gtk::Orientation::Horizontal,
                                        set_spacing: 5,
                                        #[name(separate_covers_button)]
                                        gtk::CheckButton {
                                            set_active: model.preferences.model().separate_covers,
                                            connect_active_notify[sender] => move |btn| {
                                                sender.input(AppMsg::SetDetailScan(btn.is_active()));
                                            }
                                        },
                                        gtk::Label {
                                            set_label: &fl!("load-cover-per-track"),
                                            set_has_tooltip: true,
                                            set_tooltip_text: Some(&fl!("load-cover-tooltip")),
                                        }
                                    }
                                }
                            }
                        }
                    } -> {
                        set_name: "initial_view"
                    },
                    #[name(split_view)]
                    add_child = &adw::NavigationSplitView {
                        add_css_class: "vinyl-split-view",
                        #[watch]
                        set_show_content: !model.visible_sidebar,
                        #[wrap(Some)]
                        set_sidebar = &adw::NavigationPage {
                            add_css_class: "vinyl-sidebar",
                            set_can_pop: false,
                            set_title: &fl!("now-playing"),
                            #[wrap(Some)]
                            #[name(sidebar_overlay)]
                            set_child = &gtk::Overlay {
                            set_size_request: (350, 300),
                            #[name(lyrics_spectrum)]
                            gtk::DrawingArea {
                                set_can_target: false,
                                set_accessible_role: gtk::AccessibleRole::Presentation,
                                set_halign: gtk::Align::Fill,
                                set_valign: gtk::Align::End,
                                set_height_request: 138,
                                set_margin_start: 12,
                                set_margin_end: 12,
                                set_margin_bottom: 8,
                                set_visible: false,
                                #[watch]
                                set_opacity: if model.play_pause == "playback-pause-symbolic" { 1.0 } else { 0.0 },
                            },
                            #[name(sidebar_toolbar)]
                            add_overlay = &adw::ToolbarView {
                                add_top_bar = &adw::HeaderBar {
                                    set_centering_policy: adw::CenteringPolicy::Strict,
                                    #[wrap(Some)]
                                    set_title_widget = &gtk::Label {
                                        set_markup: "M<span foreground=\"#e01b24\">you</span>zic",
                                        add_css_class: "title-2",
                                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                                    },
                                    pack_end = model.menu.widget(),
                                },
                                #[wrap(Some)]
                                set_content = &gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    gtk::Box {
                                        set_halign: gtk::Align::Center,
                                        set_spacing: 4,
                                        set_margin_top: 12,
                                        set_margin_bottom: 12,
                                        #[name(player_view_button)]
                                        gtk::ToggleButton {
                                            set_css_classes: &["flat", "sidebar-view-button"],
                                            set_icon_name: "audio-generic-symbolic",
                                            set_tooltip_text: Some(&fl!("player")),
                                            set_active: true,
                                        },
                                        #[name(lyrics_view_button)]
                                        gtk::ToggleButton {
                                            set_css_classes: &["flat", "sidebar-view-button"],
                                            set_icon_name: "lyrics-symbolic",
                                            set_tooltip_text: Some(&fl!("lyrics")),
                                            set_group: Some(&player_view_button),
                                        },
                                    },
                                    gtk::Overlay {
                                        add_css_class: "song-cover",
                                        set_overflow: gtk::Overflow::Hidden,
                                        set_halign: gtk::Align::Center,
                                        set_size_request: (SIDEBAR_COVER_WIDTH, SIDEBAR_COVER_WIDTH),
                                        set_margin_bottom: 5,
                                        #[name(cover)]
                                        add_overlay = &gtk::Image {
                                            set_icon_name: Some("Myouzic"),
                                            set_pixel_size: SIDEBAR_COVER_WIDTH,
                                            set_halign: gtk::Align::Fill,
                                            set_valign: gtk::Align::Fill,
                                        },
                                    },
                                    #[name(view_stack)]
                                    adw::ViewStack {
                                        set_vexpand: true,
                                        set_vhomogeneous: true,
                                    set_enable_transitions: true,
                                    set_transition_duration: 100,
                                    add_titled_with_icon[Some("Player"), &fl!("player"), "audio-generic-symbolic"] = &gtk::Box {
                                        set_orientation: gtk::Orientation::Vertical,
                                        set_valign: gtk::Align::Fill,
                                        set_halign: gtk::Align::Fill,
                                        set_hexpand: true,
                                        set_vexpand: true,
                                        gtk::Overlay {
                                            set_vexpand: true,
                                            gtk::Box {
                                                set_halign: gtk::Align::Fill,
                                                set_valign: gtk::Align::Fill,
                                                set_margin_bottom: 16,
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
                                                },
                                                gtk::Box { set_vexpand: true },
                                                gtk::Overlay {
                                                    set_margin_start: 24,
                                                    set_margin_end: 24,
                                                    set_margin_top: 8,
                                                    #[name(waveform_seek)]
                                                    gtk::Scale {
                                                        add_css_class: "waveform-seek",
                                                        set_height_request: 36,
                                                        set_orientation: gtk::Orientation::Horizontal,
                                                        #[watch]
                                                        set_range: (0.0, model.duration),
                                                        #[watch]
                                                        set_value: model.position,
                                                        connect_change_value[sender] => move |_, _, value| {
                                                            sender.input(AppMsg::EndGetPosition(value));
                                                            gtk::glib::Propagation::Stop
                                                        },
                                                        add_controller = gtk::EventControllerKey {
                                                            set_propagation_phase: gtk::PropagationPhase::Capture,
                                                            connect_key_pressed[sender] => move |_, key, _, _| {
                                                                match key {
                                                                    gdk::Key::Home => {
                                                                        sender.input(AppMsg::EndGetPosition(0.0));
                                                                        gtk::glib::Propagation::Stop
                                                                    },
                                                                    gdk::Key::End => {
                                                                        sender.input(AppMsg::TrackNext);
                                                                        gtk::glib::Propagation::Stop
                                                                    },
                                                                    _ => gtk::glib::Propagation::Proceed
                                                                }
                                                            }
                                                        }
                                                    },
                                                    add_controller = gtk::GestureDrag {
                                                        set_button: 1,
                                                        set_propagation_phase: gtk::PropagationPhase::Capture,
                                                        connect_drag_begin[sender, waveform_seek] => move |gesture, x, _| {
                                                            gesture.set_state(gtk::EventSequenceState::Claimed);
                                                            waveform_seek.grab_focus();
                                                            sender.input(AppMsg::StartGetPosition);
                                                            sender.input(AppMsg::GetPosition(waveform_position(&waveform_seek, x)));
                                                        },
                                                        connect_drag_update[sender, waveform_seek] => move |gesture, offset, _| {
                                                            if let Some((x, _)) = gesture.start_point() {
                                                                sender.input(AppMsg::GetPosition(waveform_position(&waveform_seek, x + offset)));
                                                            }
                                                        },
                                                        connect_drag_end[sender, waveform_seek] => move |gesture, offset, _| {
                                                            if let Some((x, _)) = gesture.start_point() {
                                                                sender.input(AppMsg::EndGetPosition(waveform_position(&waveform_seek, x + offset)));
                                                            }
                                                        },
                                                    },
                                                    #[name(waveform_area)]
                                                    add_overlay = &gtk::DrawingArea {
                                                        set_can_target: false,
                                                        set_accessible_role: gtk::AccessibleRole::Presentation,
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

                                                gtk::Box { set_vexpand: true },
                                                gtk::Box {
                                                    set_orientation: gtk::Orientation::Vertical,
                                                    set_halign: gtk::Align::Center,
                                                    set_width_request: SIDEBAR_COVER_WIDTH,
                                                    set_margin_top: 8,
                                                    add_css_class: "player-controls-panel",
                                                    #[name(primary_controls)]
                                                    gtk::Box {
                                                        set_halign: gtk::Align::Center,
                                                        set_orientation: gtk::Orientation::Horizontal,
                                                        gtk::Button {
                                                            set_margin_end: 12,
                                                            set_align: gtk::Align::Center,
                                                            add_css_class: "circular",
                                                            set_icon_name: "skip-backward-symbolic",
                                                            set_has_tooltip: true,
                                                            set_tooltip_text: Some(&fl!("play-prev-track")),
                                                            connect_clicked => AppMsg::TrackPrevious
                                                        },
                                                        gtk::Button {
                                                            set_align: gtk::Align::Center,
                                                            set_css_classes: &["suggested-action", "pill"],
                                                            #[watch]
                                                            set_icon_name: &model.play_pause,
                                                            set_has_tooltip: true,
                                                            set_tooltip_text: Some(&fl!("toggle-play-pause")),
                                                            connect_clicked => AppMsg::TrackPlayPause
                                                        },
                                                        gtk::Button {
                                                            set_margin_start: 12,
                                                            set_align: gtk::Align::Center,
                                                            add_css_class: "circular",
                                                            set_icon_name: "skip-forward-symbolic",
                                                            set_has_tooltip: true,
                                                            set_tooltip_text: Some(&fl!("play-next-track")),
                                                            connect_clicked => AppMsg::TrackNext
                                                        },
                                                    },
                                                    #[name(secondary_controls)]
                                                    gtk::Box {
                                                        set_halign: gtk::Align::Center,
                                                        set_orientation: gtk::Orientation::Horizontal,
                                                        set_homogeneous: true,
                                                        set_margin_top: 8,
                                                        add_css_class: "secondary-player-controls",
                                                        gtk::MenuButton {
                                                            set_align: gtk::Align::Center,
                                                            #[watch]
                                                            set_icon_name: &model.volume_icon,
                                                            set_has_tooltip: true,
                                                            #[watch]
                                                            set_tooltip_text: Some(&fl!("current-volume", "volume" = format!("{:.0}", model.volume_value.abs() * 100.0))),
                                                            #[watch]
                                                            set_class_active: ("accent", model.getting_volume),
                                                            add_css_class: "flat",
                                                            #[wrap(Some)]
                                                            #[name(volume_popover)]
                                                            set_popover = &gtk::Popover {
                                                                set_size_request: (150, 50),
                                                                gtk::Scale {
                                                                    set_orientation: gtk::Orientation::Horizontal,
                                                                    set_range: (0.0, 1.0),
                                                                    #[watch]
                                                                    set_value: model.volume_value,
                                                                    connect_change_value[sender] => move |_, _, value| {
                                                                        sender.input(AppMsg::ChangeVolumeScale(value));
                                                                        gtk::glib::Propagation::Stop
                                                                    },
                                                                    // FIXME: If ButtonRelease happens outside the widget, EndChangeVolume is not send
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
                                                        gtk::ToggleButton {
                                                            set_margin_start: 3,
                                                            set_margin_end: 3,
                                                            set_align: gtk::Align::Center,
                                                            set_icon_name: "playlist-shuffle-symbolic",
                                                            add_css_class: "flat",
                                                            set_has_tooltip: true,
                                                            #[watch]
                                                            set_tooltip_text: Some(&(if model.is_shuffle {
                                                                fl!("disable-shuffle")
                                                            } else {
                                                                fl!("enable-shuffle")
                                                            })),
                                                            #[watch]
                                                            set_active: model.is_shuffle,
                                                            connect_clicked => AppMsg::ShufflePlaylist,
                                                        },
                                                        gtk::ToggleButton {
                                                            set_align: gtk::Align::Center,
                                                            #[watch]
                                                            set_active: !matches!(&model.repeat_stage, RepeatStage::NotRepeat),
                                                            #[watch]
                                                            set_icon_name: &model.repeat_icon,
                                                            add_css_class: "flat",
                                                            set_has_tooltip: true,
                                                            #[watch]
                                                            set_tooltip_text: Some(&match &model.repeat_stage {
                                                                    RepeatStage::NotRepeat => fl!("do-not-repeat"),
                                                                    RepeatStage::RepeatPlaylist => fl!("repeat-playlist"),
                                                                    RepeatStage::RepeatTrack => fl!("repeat-current-song")
                                                                }),
                                                            connect_clicked => AppMsg::RepeatTrack,
                                                        },
                                                    }
                                                }
                                            },
                                        }
                                    },
                                    add_titled_with_icon[Some("Lyrics"), &fl!("lyrics"), "lyrics-symbolic"] = &gtk::Overlay {
                                        #[name(lyrics_stack)]
                                        gtk::Stack {
                                            set_transition_type: gtk::StackTransitionType::Crossfade,
                                            add_child = &gtk::Box {
                                                set_orientation: gtk::Orientation::Vertical,
                                                set_spacing: 5,
                                                #[name(scrolled_window)]
                                                gtk::ScrolledWindow {
                                                    add_css_class: "lyrics-scroller",
                                                    set_hexpand: true,
                                                    set_vexpand: true,
                                                    set_hscrollbar_policy: gtk::PolicyType::Never,
                                                    set_vscrollbar_policy: gtk::PolicyType::Automatic,
                                                    set_propagate_natural_height: false,
                                                    connect_map => AppMsg::CenterLyrics,
                                                    gtk::Box {
                                                        set_orientation: gtk::Orientation::Vertical,
                                                        #[local_ref]
                                                        lyrics_view -> gtk::ListView {
                                                            add_css_class: "transparent-list",
                                                            set_single_click_activate: true,
                                                        },
                                                    },
                                                    add_controller = gtk::EventControllerLegacy {
                                                        set_propagation_phase: gtk::PropagationPhase::Capture,
                                                        connect_event[sender] => move |_, event| {
                                                            match event.event_type() {
                                                                gdk::EventType::ButtonPress => {
                                                                    sender.input(AppMsg::StartLyricsScroll);
                                                                },
                                                                gdk::EventType::ButtonRelease => {
                                                                    sender.input(AppMsg::EndLyricsScroll);
                                                                },
                                                                _ => {}
                                                            }
                                                            gtk::glib::Propagation::Proceed
                                                        },
                                                    }
                                                },
                                                gtk::ListBox {
                                                    set_css_classes: &["boxed-list", "lyrics-mini-player"],
                                                    set_selection_mode: gtk::SelectionMode::None,
                                                    set_margin_start: 12,
                                                    set_margin_end: 12,
                                                    set_margin_bottom: 16,
                                                    append = &adw::ActionRow {
                                                        add_css_class: "track-miniature",
                                                        add_controller = gtk::GestureClick {
                                                           connect_released[sender] => move |_, _, _, _| {
                                                                sender.input(AppMsg::ChangeStackChild);
                                                            }
                                                        },
                                                        add_prefix = &gtk::Box {
                                                            set_orientation: gtk::Orientation::Horizontal,
                                                            gtk::Box {
                                                                set_orientation: gtk::Orientation::Vertical,
                                                                set_margin_top: 3,
                                                                set_margin_start: 3,
                                                                set_margin_end: 5,
                                                                #[name(title_label)]
                                                                gtk::Label {
                                                                    add_css_class: "large-title",
                                                                    set_halign: gtk::Align::Start,
                                                                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                                                                },
                                                                #[name(artist_label)]
                                                                gtk::Label {
                                                                    add_css_class: "small-title",
                                                                    set_halign: gtk::Align::Start,
                                                                    set_ellipsize: gtk::pango::EllipsizeMode::End,
                                                                },
                                                            },
                                                        },
                                                        add_suffix = &gtk::Box {
                                                            set_orientation: gtk::Orientation::Horizontal,
                                                            gtk::Button {
                                                                set_align: gtk::Align::Center,
                                                                set_css_classes: &["circular", "flat"],
                                                                set_icon_name: "skip-backward-symbolic",
                                                                set_margin_end: 1,
                                                                connect_clicked => AppMsg::TrackPrevious
                                                            },
                                                            gtk::Button {
                                                                set_align: gtk::Align::Center,
                                                                set_css_classes: &["circular", "flat"],
                                                                set_margin_end: 2,
                                                                #[watch]
                                                                set_icon_name: model.play_pause,
                                                                connect_clicked => AppMsg::TrackPlayPause
                                                            },
                                                            gtk::Button {
                                                                set_align: gtk::Align::Center,
                                                                set_css_classes: &["circular", "flat"],
                                                                set_margin_end: 5,
                                                                set_icon_name: "skip-forward-symbolic",
                                                                connect_clicked => AppMsg::TrackNext
                                                            }
                                                        }
                                                    }
                                                },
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
                                                    set_title: &fl!("no-lyrics"),
                                                    set_icon_name: Some("search-symbolic"),
                                                }
                                            } -> {
                                                set_name: "empty_lyrics"
                                            },
                                            set_visible_child_name: "empty_lyrics",
                                        }
                                    },
                                },
                                },
                            },
                        },
                    },
                        #[wrap(Some)]
                        set_content = &adw::NavigationPage {
                            add_css_class: "vinyl-playlist-page",
                            set_can_pop: false,
                            set_title: "Playlist",
                            #[name(bottom_sheet)]
                            #[wrap(Some)]
                            set_child = &adw::BottomSheet {
                                add_css_class: "vinyl-playlist-frame",
                                set_overflow: gtk::Overflow::Hidden,
                                set_show_drag_handle: true,
                                set_can_open: true,
                                set_can_close: true,
                                #[name(playlist_toolbar)]
                                #[wrap(Some)]
                                set_content = &adw::ToolbarView {
                                add_css_class: "vinyl-playlist-content",
                                #[name(main_header)]
                                add_top_bar = &adw::HeaderBar {
                                    set_show_back_button: false,
                                    set_centering_policy: adw::CenteringPolicy::Strict,
                                    #[wrap(Some)]
                                    set_title_widget = &gtk::Label {
                                        add_css_class: "title",
                                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                                        #[watch]
                                        set_label: &model.playlist_folder_title,
                                        #[watch]
                                        set_tooltip_text: Some(&model.playlist_folder_title)
                                            .filter(|title| !title.is_empty())
                                            .map(String::as_str),
                                    },
                                    add_css_class: "menu",
                                    #[name(compact_playlist_menu)]
                                    pack_start = &gtk::MenuButton {
                                        set_icon_name: "open-menu-symbolic",
                                        set_tooltip_text: Some(&fl!("main-menu")),
                                        set_menu_model: model.menu.widget().menu_model().as_ref(),
                                        set_visible: false,
                                    },
                                    pack_end = &gtk::Box {
                                        set_orientation: gtk::Orientation::Horizontal,
                                        gtk::ToggleButton {
                                            set_margin_start: 3,
                                            set_margin_end: 3,
                                            set_align: gtk::Align::Center,
                                            #[watch]
                                            set_active: model.playlist.model().selection_mode,
                                            set_icon_name: "selection-mode",
                                            set_tooltip_text: Some(&fl!("select-tracks-playlist")),
                                            add_css_class: "flat",
                                            connect_clicked => AppMsg::SelectionModeToggle,
                                        },
                                        gtk::Button {
                                            set_icon_name: "search-symbolic",
                                            set_has_tooltip: true,
                                            set_tooltip_text: Some(&fl!("search-tooltip")),
                                            add_css_class: "flat",
                                            connect_clicked => AppMsg::ToggleSearch
                                        },
                                    }
                                },
                                #[name(playlist_box)]
                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    #[name(progress_bar)]
                                    gtk::ProgressBar {
                                        set_visible: false,
                                        add_css_class: "osd",
                                    },
                                },
                                #[name(bottom_action_bar)]
                                add_bottom_bar = &gtk::ActionBar {
                                    #[watch]
                                    set_revealed: model.action_bar_revealed,
                                    add_css_class: "flat",
                                    #[name(select_all_button)]
                                    pack_start = &gtk::Button {
                                        set_icon_name: "edit-select-all-symbolic",
                                        set_has_tooltip: true,
                                        set_tooltip_text: Some(&fl!("select-all-tracks")),
                                        connect_clicked => AppMsg::ToggleSelectAllTracks,
                                    },
                                    #[wrap(Some)]
                                    #[name(tracks_label)]
                                    set_center_widget = &gtk::Label {
                                        set_label: &fl!("no-tracks-selected"),
                                    },
                                    pack_end = &gtk::Button {
                                        set_icon_name: "user-trash-symbolic",
                                        add_css_class: "flat",
                                        set_has_tooltip: true,
                                        set_tooltip_text: Some(&fl!("remove-selected-tracks")),
                                        #[watch]
                                        set_sensitive: !model.vec_for_remove.is_empty(),
                                        connect_clicked => AppMsg::RemoveTracks,
                                    }
                                },
                            },
                        },
                    }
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
                        set_icon_name: Some("attachment-symbolic"),
                        set_margin_start: 12,
                        set_margin_end: 12,
                        set_title: &fl!("drop-song-folder"),
                        set_width_request: 300,
                        set_hexpand: true,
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
        let lyrics: TypedListView<LyricsItem, gtk::NoSelection> = TypedListView::new();

        let (open_dialog_folder, open_dialog_song) = init_dialogs(&root, &sender);

        let player_state = glib::clone!(
            #[strong]
            sender,
            move || PlayerState::new(Vec::new(), sender)
        )();

        let (playlist, drag_overlay, menu, bottom_bar, sheet_layout, preferences) = glib::clone!(
            #[strong]
            root,
            #[strong]
            sender,
            move || init_controllers(root, sender)
        )();

        let model = AppModel {
            open_dialog_folder,
            open_dialog_song,
            player_state,
            cover_requests: HashSet::new(),
            automatic_cover_attempts: HashSet::new(),
            vec_for_restore: Vec::new(),
            playlist_folder_title: String::new(),
            lyrics,
            drag_overlay,
            toaster: Toaster::default(),
            tracker: 0,
            playlist,
            menu,
            bottom_bar,
            sheet_layout,
            preferences,
            interface: Interface::new(&root),
            play_pause: "playback-start-symbolic",
            waveform: Rc::new(Cell::new([0.0; WAVEFORM_BARS])),
            waveform_job: None,
            position: 0.0,
            duration: 100.0,
            getting_position: false,
            getting_volume: false,
            repeat_stage: RepeatStage::NotRepeat,
            repeat_icon: "playlist-consecutive-symbolic",
            is_shuffle: false,
            volume_value: 1.0,
            volume_icon: "volume-high-symbolic",
            is_drag: false,
            visible_sidebar: true,
            current_lyrics: vec![],
            online_lyrics: HashMap::new(),
            lyrics_requests: HashSet::new(),
            lyrics_auto_track: None,
            current_lyrics_index: 0,
            is_scroll_lyrics: false,
            vec_for_remove: vec![],
            action_bar_revealed: false,
            saved_state: SavedState::load(),
            window_size: WindowSize::load(),
        };
        let lyrics_view = &model.lyrics.view;
        let toast_overlay = model.toaster.overlay_widget();
        let widgets = view_output!();
        let control_width = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        control_width.add_widget(&widgets.primary_controls);
        control_width.add_widget(&widgets.secondary_controls);

        let waveform = model.waveform.clone();
        let seek = widgets.waveform_seek.clone();
        widgets
            .waveform_area
            .set_draw_func(move |area, context, width, height| {
                let width = f64::from(width);
                let height = f64::from(height);
                let step = width / WAVEFORM_BARS as f64;
                let position = (seek.value() / seek.adjustment().upper()).clamp(0.0, 1.0);
                let foreground = area.color();
                for (index, level) in waveform.get().into_iter().enumerate() {
                    let x = (index as f64 + 0.5) * step;
                    let half = 1.1 + f64::from(level).powf(1.7) * height * 0.43;
                    if x < position * width {
                        context.set_source_rgb(0.81, 0.14, 0.23);
                    } else {
                        context.set_source_rgba(
                            foreground.red().into(),
                            foreground.green().into(),
                            foreground.blue().into(),
                            0.30,
                        );
                    }
                    context.set_line_cap(gtk::cairo::LineCap::Round);
                    context.set_line_width((step * 0.49).clamp(1.0, 2.5));
                    context.move_to(x, height / 2.0 - half);
                    context.line_to(x, height / 2.0 + half);
                    let _ = context.stroke();
                }
            });
        widgets
            .waveform_seek
            .adjustment()
            .connect_value_changed(glib::clone!(
                #[weak(rename_to=area)]
                widgets.waveform_area,
                move |_| area.queue_draw(),
            ));

        widgets
            .sidebar_overlay
            .set_measure_overlay(&widgets.sidebar_toolbar, true);
        for (button, page, label) in [
            (&widgets.player_view_button, "Player", fl!("player")),
            (&widgets.lyrics_view_button, "Lyrics", fl!("lyrics")),
        ] {
            button.update_property(&[gtk::accessible::Property::Label(&label)]);
            button.connect_toggled(glib::clone!(
                #[weak(rename_to=stack)]
                widgets.view_stack,
                move |button| {
                    if button.is_active() && stack.visible_child_name().as_deref() != Some(page) {
                        stack.set_visible_child_name(page);
                    }
                }
            ));
        }
        widgets
            .view_stack
            .connect_visible_child_name_notify(glib::clone!(
                #[weak(rename_to=spectrum)]
                widgets.lyrics_spectrum,
                #[weak(rename_to=player)]
                widgets.player_view_button,
                #[weak(rename_to=lyrics)]
                widgets.lyrics_view_button,
                move |stack| {
                    let showing_lyrics = stack.visible_child_name().as_deref() == Some("Lyrics");
                    if showing_lyrics {
                        lyrics.set_active(true);
                    } else {
                        player.set_active(true);
                    }
                    spectrum.set_visible(showing_lyrics);
                }
            ));
        setup_lyrics_spectrum(&widgets.lyrics_spectrum, model.player_state.spectrum());
        setup_text_fade(&widgets.scrolled_window, lyrics_view);
        widgets
            .scrolled_window
            .vadjustment()
            .connect_page_size_notify(glib::clone!(
                #[weak]
                lyrics_view,
                #[strong]
                sender,
                move |adjustment| {
                    let padding = (adjustment.page_size() / 2.0).round() as i32;
                    lyrics_view.set_margin_top(padding);
                    lyrics_view.set_margin_bottom(padding);
                    sender.input(AppMsg::CenterLyrics);
                }
            ));
        widgets.main_stack.set_visible_child_name("main_view");
        widgets
            .split_view
            .bind_property("collapsed", &widgets.compact_playlist_menu, "visible")
            .sync_create()
            .build();

        relm4::main_application().connect_activate(glib::clone!(
            #[strong]
            sender,
            move |_| {
                sender.input(AppMsg::ShowWindow);
            }
        ));

        register_shortcuts(&root, &sender);

        glib::clone!(
            #[weak(rename_to=main_overlay)]
            widgets.main_overlay,
            #[weak(rename_to=drag_overlay)]
            model.drag_overlay.widget(),
            move || {
                main_overlay.add_controller(drag_overlay);
            }
        )();
        widgets.playlist_box.append(model.playlist.widget());
        model.interface.bind_playlist_toolbar(
            &widgets.playlist_toolbar,
            &model.playlist.widgets().search_bar,
            &widgets.progress_bar,
        );
        widgets
            .bottom_sheet
            .set_bottom_bar(Some(&model.bottom_bar.widgets().row));
        widgets
            .bottom_sheet
            .set_sheet(Some(&model.sheet_layout.widgets().main_toolbar));

        glib::clone!(
            #[strong]
            sender,
            #[weak(rename_to=split_view)]
            widgets.split_view,
            #[weak(rename_to=volume_popover)]
            widgets.volume_popover,
            #[weak(rename_to=bottom_sheet)]
            widgets.bottom_sheet,
            move || ui_signals_handler(sender, split_view, volume_popover, bottom_sheet)
        )();

        glib::clone!(
            #[strong]
            sender,
            move || open_startup_source(sender)
        )();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        self.reset();
        let mut rng = rand::rng();
        match message {
            AppMsg::StartLyricsScroll => self.set_is_scroll_lyrics(true),
            AppMsg::EndLyricsScroll => {
                self.set_is_scroll_lyrics(false);
                sender.input(AppMsg::CenterLyrics);
            }
            AppMsg::CenterLyrics => {
                if !self.is_scroll_lyrics
                    && widgets.scrolled_window.is_mapped()
                    && let Some(row) = self.lyrics.get(self.current_lyrics_index as u32)
                    && row.borrow().is_active()
                {
                    let scroller = widgets.scrolled_window.downgrade();
                    let mut attempts = 0;
                    glib::timeout_add_local(std::time::Duration::from_millis(16), move || {
                        let Some(scroller) = scroller.upgrade().filter(|widget| widget.is_mapped())
                        else {
                            return glib::ControlFlow::Break;
                        };
                        let row = row.borrow();
                        if !row.is_active() {
                            return glib::ControlFlow::Break;
                        }
                        if let Some(bounds) = row
                            .row_widget()
                            .and_then(|row| row.compute_bounds(&scroller))
                        {
                            let adjustment = scroller.vadjustment();
                            let center = f64::from(bounds.y() + bounds.height() / 2.0);
                            adjustment.set_value(
                                adjustment.value() + center - adjustment.page_size() / 2.0,
                            );
                            return glib::ControlFlow::Break;
                        }
                        attempts += 1;
                        if attempts < 8 {
                            glib::ControlFlow::Continue
                        } else {
                            glib::ControlFlow::Break
                        }
                    });
                }
            }
            AppMsg::ToggleSearch => self.playlist.emit(PlaylistMsg::ToggleSearch),
            AppMsg::OpenStartupPlaylist => {
                if !self.restore_playlist(&sender) {
                    if let Some(folders) =
                        load_music_folders().filter(|folders| !folders.is_empty())
                    {
                        sender.input(AppMsg::OpenResponse(folders, true));
                    } else {
                        sender.input(AppMsg::OpenRequest);
                    }
                }
            }
            AppMsg::OpenMusicFolders(folders) => {
                let folders: Vec<_> = folders.into_iter().filter(|path| path.is_dir()).collect();
                if !folders.is_empty() {
                    save_music_folders(&folders);
                    sender.input(AppMsg::OpenResponse(folders, true));
                }
            }
            AppMsg::OpenRequest => self.open_dialog_folder.emit(OpenDialogMsg::Open),
            AppMsg::OpenSong => self.open_dialog_song.emit(OpenDialogMsg::Open),
            AppMsg::SetDetailScan(active) => self
                .preferences
                .emit(PreferencesMsg::SetSeparateCovers(active)),
            AppMsg::SetCheckButtonStatus(status) => {
                widgets.separate_covers_button.set_active(status)
            }
            AppMsg::EscapeSelectionMode => self.playlist.emit(PlaylistMsg::SelectionModeOff),
            AppMsg::OpenPrimaryMenu => {
                if widgets.start_menu.is_mapped() {
                    widgets.start_menu.popup();
                } else if widgets.compact_playlist_menu.is_mapped() {
                    widgets.compact_playlist_menu.popup();
                } else {
                    self.menu.emit(MenuMsg::OpenPrimaryMenu);
                }
            }
            AppMsg::SelectionModeToggle => self.playlist.emit(PlaylistMsg::SelectionModeToggle),
            AppMsg::SetActionBarVisible(visible) => self.set_action_bar_revealed(visible),
            AppMsg::ToggleSelectAllTracks => self.playlist.emit(PlaylistMsg::ToggleSelectAllTracks),
            AppMsg::ShowPreferencesDialog => self.preferences.widget().present(Some(root)),
            AppMsg::ShowInterfaceDialog => self.interface.present(root),
            AppMsg::FindCoverArt { automatic } => {
                let query = self
                    .player_state
                    .get_track()
                    .filter(|track| track.cover_uuid().is_none())
                    .and_then(TrackInfo::cover_query)
                    .cloned();
                if let Some(query) = query {
                    if !automatic || self.automatic_cover_attempts.insert(query.cache_id.clone()) {
                        self.request_cover(query, None, automatic, &sender);
                    }
                } else if !automatic {
                    sender.input(AppMsg::AdwToastBuild(
                        fl!("cover-lookup-unavailable").into(),
                    ));
                }
            }
            AppMsg::DownloadCoverArt(query, release) => {
                self.request_cover(query, Some(release), false, &sender);
            }
            AppMsg::SelectRangeTracks(end_pos) => {
                if let Some(&start_pos) = self.vec_for_remove.last() {
                    for pos in self.vec_for_remove.iter() {
                        self.playlist
                            .emit(PlaylistMsg::TrackSelectedSelectionMode(*pos as u32))
                    }
                    self.vec_for_remove.clear();
                    self.playlist
                        .emit(PlaylistMsg::TrackSelectedSelectionMode(start_pos as u32));
                    self.playlist
                        .emit(PlaylistMsg::SelectRangeTracks(start_pos as u32, end_pos))
                }
            }
            AppMsg::SelectionModeToggleWithTrack(idx) => {
                self.playlist.emit(PlaylistMsg::SelectionModeOn);
                sender.input(AppMsg::TrackSelectedSelectionMode(idx));
            }
            AppMsg::TrackSelectedSelectionMode(idx) => {
                self.playlist
                    .emit(PlaylistMsg::TrackSelectedSelectionMode(idx));
            }
            AppMsg::ChangeSelectAllTracksIcon(icon) => {
                if &icon == "edit-select-none-symbolic" {
                    widgets
                        .select_all_button
                        .set_tooltip_text(Some(&fl!("unselect-all-tracks")));
                } else {
                    widgets
                        .select_all_button
                        .set_tooltip_text(Some(&fl!("select-all-tracks")));
                }
                widgets.select_all_button.set_icon_name(icon.as_ref())
            }
            AppMsg::AddToVecForRemove(idx) => {
                self.vec_for_remove.push(idx as usize);
                widgets
                    .tracks_label
                    .set_label(&fl!("tracks-selected", "count" = self.vec_for_remove.len()));
                if self.vec_for_remove.len() == self.player_state.len() {
                    self.playlist.emit(PlaylistMsg::SetAllTracksSelect(true));
                    sender.input(AppMsg::ChangeSelectAllTracksIcon(
                        "edit-select-none-symbolic".to_string(),
                    ))
                }
            }
            AppMsg::RemoveFromVecForRemove(idx) => {
                if let Some(pos) = self.vec_for_remove.iter().position(|&x| x == idx as usize) {
                    self.vec_for_remove.remove(pos);
                    if self.vec_for_remove.is_empty() {
                        widgets.tracks_label.set_label(&fl!("no-tracks-selected"));
                    } else {
                        widgets.tracks_label.set_label(&fl!(
                            "tracks-selected",
                            "count" = self.vec_for_remove.len()
                        ));
                    }
                    if !self.vec_for_remove.len() != 0 {
                        self.playlist.emit(PlaylistMsg::SetAllTracksSelect(false));
                        sender.input(AppMsg::ChangeSelectAllTracksIcon(
                            "edit-select-all-symbolic".to_string(),
                        ))
                    }
                }
            }
            AppMsg::RemoveTracks => {
                if !self.vec_for_remove.is_empty() {
                    let removed_before_current_index = self
                        .player_state
                        .remove_tracks_by_indices(self.vec_for_remove.clone());
                    self.playlist
                        .emit(PlaylistMsg::RemoveTracks(self.vec_for_remove.clone()));
                    self.vec_for_remove.sort_unstable_by(|a, b| b.cmp(a));
                    for idx in self.vec_for_remove.clone() {
                        self.vec_for_restore.remove(idx);
                    }
                    if self.player_state.len() == 0 {
                        self.player_state.stop();
                        widgets.main_stack.set_visible_child_name("initial_view");
                        sender.input(AppMsg::Clear);
                    } else {
                        for idx in self.vec_for_remove.iter() {
                            if *idx == self.player_state.current_track() {
                                self.player_state.set_current_track(0);
                                sender.input(AppMsg::UpdateUiSimpleTrack);
                                sender.input(AppMsg::UpdatePosition(0.0));
                                self.player_state.play_track();
                            }
                        }
                    }
                    // Recount current index track should happen after remove
                    self.player_state
                        .recount_current_track(removed_before_current_index);
                    self.vec_for_remove.clear();
                    widgets.tracks_label.set_label(&fl!("no-tracks-selected"));
                }
            }
            AppMsg::RequestCloseWindow => {
                if self.preferences.model().background_playback {
                    root.set_visible(false);
                } else {
                    sender.input(AppMsg::Quit);
                }
            }
            AppMsg::ShowWindow => {
                root.set_visible(true);
                root.present();
            }
            AppMsg::SetMonoSound => {
                self.player_state
                    .set_mono(self.preferences.model().mono_mode);
            }
            AppMsg::SetReplayGainMode => {
                self.player_state
                    .set_replaygain(self.preferences.model().current_rp_mode);
            }
            AppMsg::OpenCurrentDirectory => {
                let file = gio::File::for_path(self.player_state.get_track().unwrap().path());
                let info = file
                    .query_info(
                        ATTRIBUTE_HOST_PATH,
                        gio::FileQueryInfoFlags::NONE,
                        gio::Cancellable::NONE,
                    )
                    .unwrap();
                let host_path = info
                    .attribute_as_string(ATTRIBUTE_HOST_PATH)
                    .and_then(|s| PathBuf::from_str(s.as_ref()).ok());
                let real_path = host_path.or_else(|| file.path()).unwrap();
                let real_file_path = gio::File::for_path(real_path);
                let launcher = FileLauncher::new(Some(&real_file_path));
                glib::clone!(
                    #[strong]
                    sender,
                    move || {
                        launcher.open_containing_folder(
                            Some(root),
                            gio::Cancellable::NONE,
                            move |result| {
                                if result.is_err() {
                                    sender.input(AppMsg::AdwToastBuild(
                                        fl!("unable-open-dir").into(),
                                    ));
                                }
                            },
                        )
                    }
                )();
            }
            AppMsg::VolumeUp => {
                let new_volume = (self.volume_value + 0.1).clamp(0.0, 1.0);
                if (new_volume - self.volume_value).abs() > f64::EPSILON {
                    sender.input(AppMsg::ChangeVolumeScale(new_volume));
                }
            }
            AppMsg::VolumeDown => {
                let new_volume = (self.volume_value - 0.1).clamp(0.0, 1.0);
                if (new_volume - self.volume_value).abs() > f64::EPSILON {
                    sender.input(AppMsg::ChangeVolumeScale(new_volume));
                }
            }
            AppMsg::PositionForward => {
                let new_positon = self.position + 10.0;
                sender.input(AppMsg::EndGetPosition(new_positon));
            }
            AppMsg::PositionBackward => {
                // if position less than 10s, switch on previous track
                if self.position.abs() < 10.0 {
                    return sender.input(AppMsg::TrackPrevious);
                }
                let new_positon = self.position - 10.0;
                sender.input(AppMsg::EndGetPosition(new_positon));
            }
            AppMsg::CopyLyricsLine => {
                if !self.current_lyrics.is_empty()
                    && self.current_lyrics[self.current_lyrics_index].0.is_some()
                {
                    let clipboard = gdk::Display::default().unwrap().clipboard();
                    clipboard.set_text(&self.current_lyrics[self.current_lyrics_index].1);
                    sender.input(AppMsg::AdwToastBuild(
                        fl!("successfully-lyrics-copied").into(),
                    ))
                }
            }
            AppMsg::ShufflePlaylist => {
                let shuffle = !self.is_shuffle;
                sender.input(AppMsg::SetShufflePlaylist(shuffle));
                self.sheet_layout.emit(SheetMsg::SetShuffle(shuffle));
            }
            AppMsg::SetShufflePlaylist(is_shuffle) => {
                self.set_is_shuffle(is_shuffle);
                self.player_state.set_mpris_shuffle(is_shuffle);
            }
            AppMsg::ChangeStackChild => {
                if widgets.view_stack.visible_child_name().unwrap() == "Player" {
                    widgets.view_stack.set_visible_child_name("Lyrics")
                } else {
                    widgets.view_stack.set_visible_child_name("Player")
                }
                self.sheet_layout.emit(SheetMsg::ChangeStackChild);
            }
            AppMsg::Stop => {
                if self.player_state.len() != 0 {
                    self.player_state.stop();
                    self.set_play_pause("playback-start-symbolic");
                    self.set_position(0.0);
                }
            }
            AppMsg::DragEnter => self.set_is_drag(true),
            AppMsg::DragLeave => self.set_is_drag(false),
            AppMsg::ToggleSidebar => {
                self.set_visible_sidebar(!self.visible_sidebar);
                self.bottom_bar.emit(BottomBarMsg::ToggleMiniPlayer);
            }
            AppMsg::ChangeBottomBar(visible) => {
                if !self.visible_sidebar {
                    self.bottom_bar
                        .emit(BottomBarMsg::SetMiniPlayerVisibile(visible))
                }
                sender.input(AppMsg::SetActionBarVisible(!visible));
            }
            AppMsg::SetSidebarVisible(visible) => {
                // Create outline track after window is resized
                self.playlist.emit(PlaylistMsg::AccentTrack(
                    self.player_state.current_track() as u32
                ));
                // Create or Remove space between miniplayer and list of tracks after window is resized
                // See: https://codeberg.org/M23Snezhok/Vinyl/issues/142
                self.playlist.emit(PlaylistMsg::ToggleSpace(visible));
                self.set_visible_sidebar(visible);
                if !self.action_bar_revealed {
                    self.bottom_bar
                        .emit(BottomBarMsg::SetMiniPlayerVisibile(!visible));
                }
            }
            AppMsg::ClearPlaylist => {
                widgets.main_stack.set_visible_child_name("initial_view");
                sender.input(AppMsg::Clear);
            }
            AppMsg::ShowAboutDialog => {
                let about = About::builder().launch(()).detach();
                glib::clone!(
                    #[weak]
                    root,
                    move || about.widgets().dialog.present(Some(&root))
                )()
            }
            AppMsg::WaveformReady(levels) => {
                self.waveform.set(levels);
                widgets.waveform_area.queue_draw();
            }
            AppMsg::Clear => {
                if let Some((_, job)) = self.waveform_job.take() {
                    job.store(true, Ordering::Relaxed);
                }
                self.waveform.set([0.0; WAVEFORM_BARS]);
                widgets.waveform_area.queue_draw();
                self.set_playlist_folder_title(String::new());
                self.playlist
                    .emit(PlaylistMsg::ChangeStackChild("empty_playlist".to_string()));
                self.playlist.emit(PlaylistMsg::Clear);
                let mut cache = CoverCache::global().lock().unwrap();
                cache.clear();
                self.player_state.clear();
                widgets.title.set_label("Title");
                widgets.artist.set_label("Artist");
                widgets.main_window.set_title(Some(&fl!("title")));
                self.set_duration(100.0);
                widgets.cover.set_icon_name(Some("Myouzic"));
                if !self.vec_for_restore.is_empty() {
                    write_txt(
                        &self.vec_for_restore,
                        self.player_state.current_track(),
                        self.position,
                    );
                    self.saved_state.repeat_stage = self.repeat_stage;
                    self.saved_state.shuffle = self.is_shuffle;
                    self.saved_state.save();
                    self.vec_for_restore.clear();
                } else {
                    write_txt(&self.vec_for_restore, 0, 0.0)
                }
            }
            AppMsg::Play => {
                if self.player_state.len() != 0 {
                    self.playlist.emit(PlaylistMsg::SelectionModeOff);
                    self.player_state.play();
                    self.set_play_pause("playback-pause-symbolic");
                    self.bottom_bar.emit(BottomBarMsg::Play);
                    self.sheet_layout.emit(SheetMsg::Play);
                }
            }
            AppMsg::Pause => {
                if self.player_state.len() != 0 {
                    self.playlist.emit(PlaylistMsg::SelectionModeOff);
                    self.player_state.pause();
                    self.set_play_pause("playback-start-symbolic");
                    self.bottom_bar.emit(BottomBarMsg::Pause);
                    self.sheet_layout.emit(SheetMsg::Pause);
                }
            }
            AppMsg::Quit => {
                let gtk_app = relm4::main_application();
                gtk_app.quit();
            }
            AppMsg::Progress(process) => {
                widgets.main_stack.set_visible_child_name("main_view");
                widgets.progress_bar.set_visible(true);
                widgets.progress_bar.set_fraction(process);
                self.menu.emit(MenuMsg::SetActionsEnabled(false));
                self.menu.emit(MenuMsg::SetPreferencesActionEnabled(false));
            }
            AppMsg::ProgressFinished => {
                widgets.progress_bar.set_visible(false);
                self.playlist
                    .emit(PlaylistMsg::ChangeStackChild("full_playlist".to_string()));
                self.menu.emit(MenuMsg::SetActionsEnabled(true));
                self.menu.emit(MenuMsg::SetPreferencesActionEnabled(
                    self.player_state.replaygain_available(),
                ));
            }
            AppMsg::TrackNext => {
                if self.is_shuffle {
                    let idx = rng.random_range(0..self.player_state.len());
                    self.player_state.set_current_track(idx);
                    self.playlist.emit(PlaylistMsg::ScrollTracklist(idx as u32));
                    sender.input(AppMsg::UpdateUiSimpleTrack);
                    self.player_state.play_track();
                } else if self.player_state.current_track() == self.player_state.len() - 1
                    && self.repeat_stage == RepeatStage::NotRepeat
                {
                    self.player_state.set_current_track(0);
                    self.player_state.stop_track();
                    self.set_position(0.0);
                    sender.input(AppMsg::UpdateUiInitialTrack);
                } else {
                    self.player_state.track_next(&self.repeat_stage);
                }
                self.player_state.seek_position(0.0);
            }
            AppMsg::TrackPrevious => {
                if self.preferences.model().default_previous_button_behavior {
                    self.player_state.track_previous(&self.repeat_stage);
                    self.player_state.seek_position(0.0)
                } else {
                    if self.position.abs() < 10.0 {
                        self.player_state.track_previous(&self.repeat_stage);
                        self.player_state.seek_position(0.0);
                    } else {
                        self.player_state.seek_position(0.0);
                    }
                }
            }
            AppMsg::UpdateMusicBox => {
                self.playlist.emit(PlaylistMsg::SelectionModeOff);
                if let Some(track) = &self.player_state.get_track() {
                    self.menu.emit(MenuMsg::SetOpenDirActionEnabled(true));
                    self.playlist.emit(PlaylistMsg::AccentTrack(
                        self.player_state.current_track() as u32
                    ));
                    let title = track.title();
                    let artist = track.artist();
                    widgets.title.set_label(title);
                    widgets.artist.set_label(artist);
                    widgets.title_label.set_label(track.title());
                    widgets.artist_label.set_label(track.artist());
                    // Set window title as title and artist of current track
                    widgets.main_window.set_title(Some(
                        &(title.to_string() + " - " + artist + " - " + &fl!("title")),
                    ));
                    sender.input(AppMsg::RefreshLyrics);
                    sender.input(AppMsg::RefreshCurrentCover);

                    let (path, duration) = (track.path().clone(), track.duration());
                    self.set_duration(duration as f64);
                    if self
                        .waveform_job
                        .as_ref()
                        .is_none_or(|(current, _)| current != &path)
                    {
                        if let Some((_, job)) = self.waveform_job.take() {
                            job.store(true, Ordering::Relaxed);
                        }
                        self.waveform.set([0.0; WAVEFORM_BARS]);
                        widgets.waveform_area.queue_draw();
                        let job = Arc::new(AtomicBool::new(false));
                        self.waveform_job = Some((path.clone(), job.clone()));
                        sender.oneshot_command(async move {
                            let cancellation = job.clone();
                            let result = relm4::tokio::task::spawn_blocking(move || {
                                waveform::analyze(&path, duration, &cancellation)
                            })
                            .await
                            .ok()
                            .flatten();
                            CommandMsg::Waveform(job, result)
                        });
                    }
                    if self.preferences.model().auto_fetch_cover_art {
                        sender.input(AppMsg::FindCoverArt { automatic: true });
                    }
                } else {
                    self.menu.emit(MenuMsg::SetOpenDirActionEnabled(false));
                    sender.input(AppMsg::AdwToastBuild(fl!("error-update-music-box").into()))
                }
            }
            AppMsg::FetchLyrics => {
                if let Some(track) = self.player_state.get_track() {
                    let path = track.path().clone();
                    if self.lyrics_requests.insert(path.clone()) {
                        let artist = match track.artist() {
                            "Unknown Artist" | "Invalid artist" => "",
                            artist => artist,
                        };
                        let (title, artist, album, duration) = (
                            track.title().to_owned(),
                            artist.to_owned(),
                            track.album().to_owned(),
                            track.duration(),
                        );
                        sender.oneshot_command(async move {
                            let result = fetch_online(&title, &artist, &album, duration)
                                .await
                                .map_err(|error| error.to_string());
                            CommandMsg::LyricsLookup(path, result)
                        });
                    }
                }
            }
            AppMsg::RefreshLyrics => {
                self.set_current_lyrics_index(0);
                let mut lines = self
                    .player_state
                    .get_track()
                    .map_or_else(Vec::new, |track| {
                        if track
                            .lyrics()
                            .iter()
                            .all(|(_, text)| text.trim().is_empty())
                        {
                            let artist = match track.artist() {
                                "Unknown Artist" | "Invalid artist" => "",
                                artist => artist,
                            };
                            self.online_lyrics
                                .get(track.path())
                                .cloned()
                                .or_else(|| {
                                    cached_online(
                                        track.title(),
                                        artist,
                                        track.album(),
                                        track.duration(),
                                    )
                                })
                                .unwrap_or_default()
                        } else {
                            track.lyrics().clone()
                        }
                    });
                lines.retain(|(_, text)| !text.trim().is_empty());
                let path = self
                    .player_state
                    .get_track()
                    .map(|track| track.path().clone());
                if self.lyrics_auto_track != path {
                    self.lyrics_auto_track = path;
                    if lines.is_empty() && self.lyrics_auto_track.is_some() {
                        sender.input(AppMsg::FetchLyrics);
                    }
                }
                self.lyrics.clear();
                for (position, text) in &lines {
                    self.lyrics
                        .append(LyricsItem::new(sender.clone(), text.to_owned(), *position));
                }
                widgets
                    .lyrics_stack
                    .set_visible_child_name(if lines.is_empty() {
                        "empty_lyrics"
                    } else {
                        "lyrics"
                    });
                self.sheet_layout
                    .emit(SetLyrics(lines.clone(), sender.clone()));
                self.set_current_lyrics(lines);
                sender.input(AppMsg::ScrollLyrics(self.position));
                self.sheet_layout
                    .emit(SheetMsg::ScrollLyrics(self.position));
            }
            AppMsg::RefreshCurrentCover => {
                if let Some(track) = self.player_state.get_track() {
                    let texture = track
                        .cover_uuid()
                        .and_then(|id| CoverCache::global().lock().unwrap().get_texture(id));
                    if let Some(texture) = &texture {
                        widgets.cover.set_paintable(Some(texture));
                    } else {
                        widgets.cover.set_icon_name(Some("Myouzic"));
                    }
                    self.bottom_bar.emit(BottomBarMsg::UpdateMiniPlayer(
                        track.title().to_string(),
                        track.artist().to_string(),
                        texture.clone(),
                    ));
                    self.sheet_layout.emit(SheetMsg::UpdatePlayer(
                        track.title().to_string(),
                        track.artist().to_string(),
                        track.album().to_string(),
                        track.duration(),
                        texture,
                    ));
                }
            }
            AppMsg::UpdateUiInitialTrack => {
                sender.input(AppMsg::UpdateMusicBox);
                self.set_play_pause("playback-start-symbolic");
                self.bottom_bar.emit(BottomBarMsg::Pause);
                self.sheet_layout.emit(SheetMsg::Pause);
            }
            AppMsg::UpdateUiSimpleTrack => {
                sender.input(AppMsg::UpdateMusicBox);
                self.set_position(0.0);
                self.set_play_pause("playback-pause-symbolic");
                self.bottom_bar.emit(BottomBarMsg::Play);
                self.sheet_layout.emit(SheetMsg::Play);
            }
            AppMsg::AdwToastBuild(message) => {
                let toast = adw::Toast::builder().title(message).timeout(2).build();
                self.toaster.add_toast(toast);
            }
            AppMsg::AdwToastTrackBuild(message) => {
                let toast = adw::Toast::builder()
                    .title(message)
                    .timeout(4)
                    .button_label(fl!("play"))
                    .build();
                let index = self.player_state.len() - 1;
                glib::clone!(
                    #[strong]
                    sender,
                    #[weak]
                    toast,
                    move || {
                        toast.connect_button_clicked(move |this| {
                            this.dismiss();
                            sender.input(AppMsg::TrackSelected(index));
                        });
                    }
                )();
                self.toaster.add_toast(toast);
            }
            AppMsg::NotifyTrackEnd => {
                match self.repeat_stage {
                    RepeatStage::NotRepeat => {
                        if self.player_state.current_track() == self.player_state.len() - 1
                            && !self.is_shuffle
                        {
                            self.player_state.set_current_track(0);
                            self.player_state.stop_track();
                            self.set_play_pause("playback-start-symbolic");
                            self.set_position(0.0);
                            return sender.input(AppMsg::UpdateUiInitialTrack);
                        }
                    }
                    RepeatStage::RepeatTrack => return self.player_state.play_track(),
                    RepeatStage::RepeatPlaylist => {
                        if self.player_state.current_track() == self.player_state.len() - 1
                            && !self.is_shuffle
                        {
                            self.player_state.set_current_track(0);
                            self.player_state.play_track();
                            return sender.input(AppMsg::UpdateMusicBox);
                        }
                    }
                }
                return sender.input(AppMsg::TrackNext);
            }
            AppMsg::UpdatePosition(position) => {
                if self.player_state.is_playing() && !self.getting_position {
                    self.set_position(position);
                    self.sheet_layout.emit(SheetMsg::SetPosition(position));
                    self.player_state.set_mpris_position(position as u64);
                    if !self.current_lyrics.is_empty() {
                        sender.input(AppMsg::ScrollLyrics(position));
                        self.sheet_layout.emit(SheetMsg::ScrollLyrics(position));
                    }
                }
            }
            AppMsg::GetPosition(position) => {
                self.set_position(position);
                self.sheet_layout.emit(SheetMsg::GetPosition(position));
            }
            AppMsg::StartGetPosition => {
                self.set_getting_position(true);
                self.sheet_layout.emit(SheetMsg::StartGetPosition);
            }
            AppMsg::EndGetPosition(value) => {
                self.set_position(value);
                self.player_state.seek_position(self.position);
                self.set_getting_position(false);
                sender.input(AppMsg::ScrollLyrics(value));
                self.sheet_layout.emit(SheetMsg::EndGetPosition);
                self.sheet_layout.emit(SheetMsg::ScrollLyrics(value));
            }
            AppMsg::SeekPositonLyrics(value) => {
                if value > self.duration {
                    sender.input(AppMsg::AdwToastBuild(fl!("position-not-found").into()))
                } else {
                    self.set_position(value);
                    self.sheet_layout.emit(SheetMsg::GetPosition(value));
                    self.player_state.seek_position(self.position);
                    sender.input(AppMsg::ScrollLyrics(value));
                    self.sheet_layout.emit(SheetMsg::ScrollLyrics(value));
                }
            }
            AppMsg::ScrollLyrics(position) => {
                let active_index =
                    active_lyric_index(self.current_lyrics.iter().map(|(time, _)| *time), position);
                if let Some(index) = active_index {
                    let row = self.lyrics.get(index as u32).unwrap();
                    if !row.borrow().is_active() {
                        self.lyrics.iter().for_each(|item| item.borrow().unaccent());
                        row.borrow().accent();
                        self.set_current_lyrics_index(index);
                        sender.input(AppMsg::CenterLyrics);
                    }
                } else {
                    if let Some(row) = self.lyrics.get(self.current_lyrics_index as u32) {
                        row.borrow().unaccent();
                    }
                    self.set_current_lyrics_index(0);
                }
            }
            AppMsg::NextLineLyrics => {
                let next_index = self.current_lyrics_index + 1;
                let next_line = &self.current_lyrics.get(next_index);
                if let Some(next_line) = next_line
                    && let Some(next_position) = next_line.0
                {
                    self.set_current_lyrics_index(next_index);
                    sender.input(AppMsg::EndGetPosition(next_position));
                }
            }
            AppMsg::PreviousLineLyrics => {
                let Some(previous_index) = self.current_lyrics_index.checked_sub(1) else {
                    return;
                };
                let previous_line = &self.current_lyrics.get(previous_index);
                if let Some(previous_line) = previous_line
                    && let Some(previous_position) = previous_line.0
                {
                    self.set_current_lyrics_index(previous_index);
                    sender.input(AppMsg::EndGetPosition(previous_position));
                }
            }
            AppMsg::OpenResponse(paths, sort) => {
                let folders: Vec<_> = paths.iter().filter(|path| path.is_dir()).collect();
                if !folders.is_empty() {
                    self.set_playlist_folder_title(folder_names(folders));
                } else if self.playlist_folder_title.is_empty() {
                    self.set_playlist_folder_title(folder_names(
                        paths.iter().filter_map(|path| path.parent()),
                    ));
                }

                // Avoid incorrect set position, current_track after playlist restore
                if self.playlist.model().tracks.is_empty() {
                    self.player_state.set_current_track(0);
                    self.player_state.seek_position(0.0);
                    self.set_position(0.0);
                    self.sheet_layout.emit(SheetMsg::GetPosition(0.0));
                }
                sender.oneshot_command(glib::clone!(
                    #[strong]
                    sender,
                    #[strong(rename_to=separate_covers)]
                    self.preferences.model().separate_covers,
                    async move {
                        let items_backend = open_paths(paths, sender, sort, separate_covers).await;
                        CommandMsg::AddFiles(items_backend)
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
                    sender.input(AppMsg::Pause)
                } else {
                    sender.input(AppMsg::Play)
                }
            }
            AppMsg::RepeatTrack => match self.repeat_stage {
                RepeatStage::NotRepeat => {
                    sender.input(AppMsg::SetRepeatStage(RepeatStage::RepeatPlaylist))
                }
                RepeatStage::RepeatPlaylist => {
                    sender.input(AppMsg::SetRepeatStage(RepeatStage::RepeatTrack))
                }
                RepeatStage::RepeatTrack => {
                    sender.input(AppMsg::SetRepeatStage(RepeatStage::NotRepeat))
                }
            },
            AppMsg::SetRepeatStage(stage) => {
                self.player_state.set_mpris_repeat_stage(stage);
                self.set_repeat_stage(stage);
                let icon: &'static str = match self.repeat_stage {
                    RepeatStage::RepeatTrack => "playlist-repeat-song-symbolic",
                    RepeatStage::RepeatPlaylist => "playlist-repeat-symbolic",
                    RepeatStage::NotRepeat => "playlist-consecutive-symbolic",
                };
                self.set_repeat_icon(icon);
                self.sheet_layout.emit(SheetMsg::SetRepeatIcon(icon));
                self.sheet_layout.emit(SheetMsg::SetRepeatStage(stage))
            }
            AppMsg::ChangeVolume(value) => {
                if !self.getting_volume {
                    self.set_volume_value(value);
                    self.sheet_layout.emit(SheetMsg::SetVolumeScale(value));
                    sender.input(AppMsg::ChangeVolumeIcon);
                }
            }
            AppMsg::ChangeVolumeScale(value) => {
                self.set_volume_value(value);
                self.sheet_layout.emit(SheetMsg::SetVolumeScale(value));
                self.player_state.set_volume(value);
                sender.input(AppMsg::ChangeVolumeIcon);
            }
            AppMsg::StartChangeVolume => {
                self.set_getting_volume(true);
                self.sheet_layout.emit(SheetMsg::SetGettingVolume(true));
            }
            AppMsg::EndChangeVolume => {
                self.set_getting_volume(false);
                self.sheet_layout.emit(SheetMsg::SetGettingVolume(false));
            }
            AppMsg::ChangeVolumeIcon => {
                let icon: &'static str = if self.volume_value >= 0.8 {
                    "volume-high-symbolic"
                } else if self.volume_value >= 0.4 && self.volume_value < 0.8 {
                    "volume-medium-symbolic"
                } else if self.volume_value > 0.0 && self.volume_value < 0.4 {
                    "volume-low-symbolic"
                } else {
                    "volume-muted-symbolic"
                };
                self.set_volume_icon(icon);
                self.sheet_layout.emit(SheetMsg::SetVolumeIcon(icon));
            }
            AppMsg::RestorePlaylist => {
                if !self.restore_playlist(&sender) {
                    sender.input(AppMsg::AdwToastBuild(
                        fl!("playlist-restore-not-found").into(),
                    ));
                    widgets.restore_button.set_sensitive(false);
                }
            }
            AppMsg::AddFilesToPlaylist(items_backend) => {
                let mut items_front = vec![];
                let len = self.player_state.len();
                let start_position = len - items_backend.len();
                if items_backend.is_empty() {
                    return sender.input(AppMsg::AdwToastBuild(fl!("no-tracks-available").into()));
                }
                for (i, item) in items_backend.iter().enumerate() {
                    let position = start_position + i;
                    let track_item = glib::clone!(
                        #[strong]
                        sender,
                        #[strong]
                        item,
                        #[strong(rename_to=selection_mode)]
                        self.playlist.model().selection_mode,
                        move || TrackItem::new(sender, item, position as u32, selection_mode)
                    )();
                    items_front.push(track_item);
                }
                // Set active for restore button after tracks were added
                widgets.restore_button.set_sensitive(true);
                self.playlist.emit(PlaylistMsg::OpenFiles(items_front));

                if self.playlist.model().tracks.is_empty() {
                    self.player_state.initial_track();
                }
            }
            AppMsg::Ignore => {}
        }
        self.update_view(widgets, sender);
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            CommandMsg::Waveform(job, levels) => {
                if !job.load(Ordering::Relaxed)
                    && let Some(levels) = levels
                {
                    sender.input(AppMsg::WaveformReady(levels));
                }
            }
            CommandMsg::AddFiles(items_backend) => {
                for item in items_backend.iter() {
                    self.vec_for_restore.push(item.path().to_path_buf());
                }
                self.player_state.extend(items_backend.clone());
                sender.input(AppMsg::AddFilesToPlaylist(items_backend));
            }
            CommandMsg::RestoreFiles(items_backend) => {
                self.player_state.extend(items_backend.clone());
                sender.input(AppMsg::AddFilesToPlaylist(items_backend));
            }
            CommandMsg::LyricsLookup(path, result) => {
                self.lyrics_requests.remove(&path);
                match result {
                    Ok(Some(lines)) => {
                        let current = self
                            .player_state
                            .get_track()
                            .is_some_and(|track| track.path() == &path);
                        self.online_lyrics.insert(path, lines);
                        if current {
                            sender.input(AppMsg::RefreshLyrics);
                        }
                    }
                    Err(error) => {
                        log::warn!("Lyrics lookup failed: {error}");
                    }
                    Ok(None) => {}
                }
            }
            CommandMsg::CoverLookup(query, automatic, result) => {
                self.cover_requests.remove(&query.cache_id);
                match result {
                    Ok(SearchResult::Saved) => {
                        self.playlist
                            .emit(PlaylistMsg::RefreshCovers(query.cache_id.clone()));
                        if self
                            .player_state
                            .get_track()
                            .and_then(TrackInfo::cover_query)
                            .is_some_and(|current| current.cache_id == query.cache_id)
                        {
                            self.player_state.refresh_mpris_track();
                            sender.input(AppMsg::RefreshCurrentCover);
                        }
                        if !automatic {
                            sender.input(AppMsg::AdwToastBuild(fl!("cover-downloaded").into()));
                        }
                    }
                    Ok(SearchResult::Choices(releases)) => {
                        choose_cover(root, query, releases, &sender);
                    }
                    Ok(SearchResult::Missing) if !automatic => {
                        sender.input(AppMsg::AdwToastBuild(fl!("no-cover-found").into()));
                    }
                    Err(error) => {
                        log::warn!("Cover lookup failed: {error}");
                        if !automatic {
                            sender.input(AppMsg::AdwToastBuild(fl!("cover-lookup-failed").into()));
                        }
                    }
                    Ok(SearchResult::Missing) => {}
                }
            }
        }
    }

    fn shutdown(&mut self, widgets: &mut Self::Widgets, _output: relm4::Sender<Self::Output>) {
        if !self.vec_for_restore.is_empty() {
            write_txt(
                &self.vec_for_restore,
                self.player_state.current_track(),
                self.position,
            )
        } else {
            write_txt(&self.vec_for_restore, 0, 0.0)
        }
        self.saved_state.repeat_stage = self.repeat_stage;
        self.saved_state.shuffle = self.is_shuffle;
        self.saved_state.save();

        self.window_size.width = widgets.main_window.width();
        self.window_size.height = widgets.main_window.height();
        self.window_size.save();
    }
}

impl AppModel {
    fn restore_playlist(&mut self, sender: &ComponentSender<Self>) -> bool {
        if self.vec_for_restore.is_empty() {
            let (paths, current_track, position) = read_txt();
            let Some(paths) = paths else {
                return false;
            };
            let mut restored_track = None;
            let mut existing_paths = Vec::new();
            for (index, path) in paths.into_iter().enumerate() {
                if path.is_file() {
                    if index == current_track {
                        restored_track = Some(existing_paths.len());
                    }
                    existing_paths.push(path);
                }
            }
            if existing_paths.is_empty() {
                return false;
            }

            let position = restored_track.map_or(0.0, |_| position);
            let saved_folders = load_music_folders().unwrap_or_default();
            let folders: Vec<_> = saved_folders
                .iter()
                .filter(|folder| existing_paths.iter().any(|path| path.starts_with(folder)))
                .collect();
            let title = if folders.is_empty() {
                folder_names(existing_paths.iter().filter_map(|path| path.parent()))
            } else {
                folder_names(folders)
            };
            self.set_playlist_folder_title(title);
            self.set_vec_for_restore(existing_paths);
            self.player_state
                .set_current_track(restored_track.unwrap_or(0));
            self.set_position(position);
            self.sheet_layout.emit(SheetMsg::GetPosition(position));
            self.player_state.seek_position(position);
        }

        let paths = self.vec_for_restore.clone();
        let separate_covers = self.preferences.model().separate_covers;
        let command_sender = sender.clone();
        sender.oneshot_command(async move {
            let items = open_paths(paths, command_sender, false, separate_covers).await;
            CommandMsg::RestoreFiles(items)
        });
        sender.input(AppMsg::SetShufflePlaylist(self.saved_state.shuffle));
        sender.input(AppMsg::SetRepeatStage(self.saved_state.repeat_stage));
        true
    }

    fn request_cover(
        &mut self,
        query: CoverQuery,
        release: Option<Release>,
        automatic: bool,
        sender: &ComponentSender<Self>,
    ) {
        if !self.cover_requests.insert(query.cache_id.clone()) {
            return;
        }
        if !automatic {
            sender.input(AppMsg::AdwToastBuild(fl!("looking-up-cover").into()));
        }
        sender.oneshot_command(async move {
            let result = relm4::tokio::task::spawn_blocking({
                let query = query.clone();
                move || match release {
                    Some(release) => online_cover::download(&query, &release),
                    None => online_cover::find(&query, automatic),
                }
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result.map_err(|error| error.to_string()));
            CommandMsg::CoverLookup(query, automatic, result)
        });
    }
}

fn waveform_position(scale: &gtk::Scale, x: f64) -> f64 {
    let fraction = (x / f64::from(scale.width().max(1))).clamp(0.0, 1.0);
    fraction * scale.adjustment().upper()
}

fn setup_lyrics_spectrum(area: &gtk::DrawingArea, spectrum: crate::backend::spectrum::Spectrum) {
    use crate::backend::spectrum::BAR_COUNT;
    use std::cell::Cell;
    let levels = Rc::new(Cell::new([0.0f32; BAR_COUNT]));
    let drawn = levels.clone();
    area.set_draw_func(move |_, context, width, height| {
        let width = f64::from(width);
        let height = f64::from(height);
        let step = width / BAR_COUNT as f64;
        let bar_width = (step - 1.5).max(1.0);
        context.set_source_rgba(0.81, 0.14, 0.23, 0.46);
        for (index, level) in drawn.get().into_iter().enumerate() {
            let bar_height = f64::from(level) * height;
            if bar_height >= 1.0 {
                context.rectangle(
                    index as f64 * step,
                    height - bar_height,
                    bar_width,
                    bar_height,
                );
            }
        }
        let _ = context.fill();
    });
    area.add_tick_callback(move |area, _| {
        let animate = area.opacity() > 0.0 && area.settings().is_gtk_enable_animations();
        let target = if animate {
            spectrum.levels()
        } else {
            [0.0; BAR_COUNT]
        };
        let previous = levels.get();
        let next = std::array::from_fn(|i| {
            let weight = if target[i] > previous[i] { 0.62 } else { 0.22 };
            let level = previous[i] + (target[i] - previous[i]) * weight;
            if level < 0.005 { 0.0 } else { level }
        });
        if next != previous {
            levels.set(next);
            area.queue_draw();
        }
        glib::ControlFlow::Continue
    });
}

fn folder_names(folders: impl IntoIterator<Item = impl AsRef<std::path::Path>>) -> String {
    let mut seen = HashSet::new();
    folders
        .into_iter()
        .filter_map(|folder| {
            let path = folder.as_ref();
            let name = path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned();
            seen.insert(name.clone()).then_some(name)
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn choose_cover(
    parent: &adw::ApplicationWindow,
    query: CoverQuery,
    releases: Vec<Release>,
    sender: &ComponentSender<AppModel>,
) {
    let dialog = adw::AlertDialog::new(
        Some(&fl!("choose-cover-release")),
        Some(&fl!("choose-cover-release-subtitle")),
    );
    let labels: Vec<_> = releases.iter().map(Release::description).collect();
    let labels: Vec<_> = labels.iter().map(String::as_str).collect();
    let choices = gtk::DropDown::from_strings(&labels);
    dialog.set_extra_child(Some(&choices));
    dialog.add_response("cancel", &fl!("cover-cancel"));
    dialog.add_response("download", &fl!("download-cover"));
    dialog.set_close_response("cancel");
    dialog.set_response_appearance("download", adw::ResponseAppearance::Suggested);
    let sender = sender.clone();
    dialog.connect_response(Some("download"), move |_, _| {
        if let Some(release) = releases.get(choices.selected() as usize) {
            sender.input(AppMsg::DownloadCoverArt(query.clone(), release.clone()));
        }
    });
    dialog.present(Some(parent));
}
