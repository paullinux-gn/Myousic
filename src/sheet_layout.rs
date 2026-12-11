// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::gdk;
use gtk::gdk::Texture;
use gtk::glib;
use gtk::prelude::*;
use relm4::adw::prelude::AnimationExt;
use relm4::adw::prelude::{ActionRowExt, PreferencesGroupExt, PreferencesPageExt};
use relm4::prelude::*;
use relm4::typed_view::list::TypedListView;
use relm4::{ComponentParts, ComponentSender, adw};

use crate::app::AppModel;
use crate::app::{AppMsg, RepeatStage};
use crate::fl;
use crate::lyrics_item::LyricsItem;

#[derive(Debug)]
#[tracker::track]
pub struct SheetModel {
    position: f64,
    duration: f64,
    is_shuffle: bool,
    getting_position: bool,
    volume_icon: &'static str,
    repeat_stage: RepeatStage,
    repeat_icon: &'static str,
    play_pause_icon: &'static str,
    getting_volume: bool,
    volume_value: f64,
    #[tracker::no_eq]
    lyrics: TypedListView<LyricsItem, gtk::NoSelection>,
    #[tracker::no_eq]
    scroll_animation: Option<adw::Animation>,
    is_scroll_lyrics: bool,
    current_lyrics_index: usize,
}

#[derive(Debug)]
pub enum SheetMsg {
    FetchLyrics,
    Play,
    Pause,
    UpdatePlayer(String, String, String, u64, Option<Texture>),
    StartGetPosition,
    SetPosition(f64),
    SetShuffle(bool),
    SetGettingVolume(bool),
    SetVolumeIcon(&'static str),
    SetVolumeScale(f64),
    SetRepeatStage(RepeatStage),
    SetRepeatIcon(&'static str),
    ScrollLyrics(i64),
    SetLyrics(Vec<(Option<f64>, String)>, ComponentSender<AppModel>),
    ChangeStackChild,
    GetPosition(f64),
    EndGetPosition,
}

#[relm4::component(pub)]
impl Component for SheetModel {
    type Init = ();
    type Input = SheetMsg;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {

    #[root]
    main_toolbar = &adw::ToolbarView {
        add_top_bar = &adw::HeaderBar {
            set_show_title: false
        },
        #[name(view_switcher)]
        add_bottom_bar = &adw::WrapBox {
            set_halign: gtk::Align::Center,
            set_margin_bottom: 5,
            append: &view_stack_switcher,
        },
        set_content: Some(&view_stack)
    },
            player = adw::Clamp {
                set_orientation: gtk::Orientation::Vertical,
                set_valign: gtk::Align::Center,
                set_halign: gtk::Align::Fill,
                set_hexpand: true,
                set_vexpand: true,
                gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                gtk::Box {
                    #[name(cover)]
                    gtk::Image {
                        add_css_class: "song-cover",
                        set_icon_name: Some("Myouzic"),
                        set_overflow: gtk::Overflow::Hidden,
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_pixel_size: 250,
                        set_margin_all: 16,
                    }
                },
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
                                sender.output(AppMsg::GetPosition(value)).ok();
                                gtk::glib::Propagation::Stop
                            },

                            add_controller = gtk::EventControllerLegacy {
                                set_propagation_phase: gtk::PropagationPhase::Capture,
                                connect_event[sender] => move |controller, event| {
                                    match event.event_type() {
                                        gdk::EventType::ButtonPress => {
                                            sender.output(AppMsg::StartGetPosition).ok();
                                        },
                                        gdk::EventType::ButtonRelease => {
                                            let scale = controller.widget().unwrap()
                                                .downcast::<gtk::Scale>()
                                                .unwrap();
                                            let value = scale.value();
                                            sender.output(AppMsg::EndGetPosition(value)).ok();
                                        },
                                        _ => {}
                                    }
                                    gtk::glib::Propagation::Proceed
                                },
                            },
                            add_controller = gtk::EventControllerScroll {
                                set_propagation_phase: gtk::PropagationPhase::Capture,
                                set_flags: gtk::EventControllerScrollFlags::HORIZONTAL,
                                connect_scroll[sender] => move |controller, _, _| {
                                    // FIXME: We can't handle start and end scroll
                                    // See more: https://codeberg.org/M23Snezhok/Vinyl/issues/148
                                    let scale = controller.widget().unwrap()
                                        .downcast::<gtk::Scale>()
                                        .unwrap();
                                    let value = scale.value();
                                    sender.output(AppMsg::EndGetPosition(value)).ok();
                                    gtk::glib::Propagation::Proceed
                                },
                            },
                            add_controller = gtk::EventControllerKey {
                                set_propagation_phase: gtk::PropagationPhase::Capture,
                                connect_key_pressed[sender] => move |_, key, _, _| {
                                    match key {
                                        gdk::Key::Home => {
                                            sender.output(AppMsg::EndGetPosition(0.0)).ok();
                                            gtk::glib::Propagation::Stop
                                        },
                                        gdk::Key::End => {
                                            sender.output(AppMsg::TrackNext).ok();
                                            gtk::glib::Propagation::Stop
                                        },
                                        _ => gtk::glib::Propagation::Proceed
                                    }
                                }
                            }
                        },

                        gtk::Box {
                            set_orientation: gtk::Orientation::Horizontal,

                            gtk::Label {
                                add_css_class: "numeric",
                                #[watch]
                                set_class_active: ("accent", model.getting_position),
                                set_margin_start: 24,
                                #[watch]
                                set_label: &format!(
                                    "{:02}:{:02}",
                                    model.position as u32 / 60,
                                    model.position as u32 % 60
                                ),
                            },

                            gtk::Label {
                                add_css_class: "numeric",
                                set_halign: gtk::Align::End,
                                set_hexpand: true,
                                set_margin_end: 24,
                                #[watch]
                                set_label: &format!(
                                    "{:02}:{:02}",
                                    model.duration as u32 / 60,
                                    model.duration as u32 % 60
                                ),
                            }
                        },

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_align: gtk::Align::Center,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,

                                gtk::Button {
                                    set_margin_end: 12,
                                    set_align: gtk::Align::Center,
                                    add_css_class: "circular",
                                    set_icon_name: "skip-backward-symbolic",
                                    set_has_tooltip: true,
                                    set_tooltip_text: Some(&fl!("play-prev-track")),
                                    connect_clicked[sender] => move |_| {
                                        sender.output(AppMsg::TrackPrevious).ok();
                                    }
                                },

                                gtk::Button {
                                    set_align: gtk::Align::Center,
                                    set_css_classes: &["suggested-action", "pill"],

                                    #[watch]
                                    set_icon_name: &model.play_pause_icon,

                                    set_has_tooltip: true,
                                    set_tooltip_text: Some(&fl!("toggle-play-pause")),
                                    connect_clicked[sender] => move |_| {
                                        sender.output(AppMsg::TrackPlayPause).ok();
                                    }
                                },

                                gtk::Button {
                                    set_margin_start: 12,
                                    set_align: gtk::Align::Center,
                                    add_css_class: "circular",
                                    set_icon_name: "skip-forward-symbolic",
                                    set_has_tooltip: true,
                                    set_tooltip_text: Some(&fl!("play-next-track")),
                                    connect_clicked[sender] => move |_| {
                                        sender.output(AppMsg::TrackNext).ok();
                                    }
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

                                    set_has_tooltip: true,

                                    #[watch]
                                    set_tooltip_text: Some(&fl!(
                                        "current-volume",
                                        "volume" = format!("{:.0}", model.volume_value.abs() * 100.0)
                                    )),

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
                                                sender.output(AppMsg::ChangeVolumeScale(value)).ok();
                                                gtk::glib::Propagation::Stop
                                            },

                                            // FIXME: If ButtonRelease happens outside the widget, EndChangeVolume is not send
                                            add_controller = gtk::EventControllerLegacy {
                                                set_propagation_phase: gtk::PropagationPhase::Capture,
                                                connect_event[sender] => move |_, event| {
                                                    match event.event_type() {
                                                        gdk::EventType::ButtonPress => {
                                                            sender.output(AppMsg::StartChangeVolume).ok();
                                                        },
                                                        gdk::EventType::ButtonRelease => {
                                                            sender.output(AppMsg::EndChangeVolume).ok();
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

                                    connect_clicked[sender] => move |_| {
                                        sender.output(AppMsg::ShufflePlaylist).ok();
                                    }
                                },

                                gtk::ToggleButton {
                                    set_margin_end: 16,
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

                                    connect_clicked[sender] => move |_| {
                                        let sender_clone = sender.clone();
                                        sender_clone.output(AppMsg::RepeatTrack).ok();
                                    }
                                },
                            }
                        }
                    },
                }
            },

    lyrics_stack = gtk::Stack {
        set_transition_type: gtk::StackTransitionType::Crossfade,

        add_child = &gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 5,
            set_vexpand: true,

            #[name(scrolled_window)]
            gtk::ScrolledWindow {
                set_halign: gtk::Align::Fill,
                set_vexpand: true,
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_vscrollbar_policy: gtk::PolicyType::Automatic,

                #[local_ref]
                lyrics_view -> gtk::ListView {
                    add_css_class: "transparent-list",
                    set_single_click_activate: true,
                },

                add_controller = gtk::EventControllerLegacy {
                    set_propagation_phase: gtk::PropagationPhase::Capture,
                    connect_event[sender] => move |_, event| {
                        match event.event_type() {
                            gdk::EventType::ButtonPress => {
                                sender.output(AppMsg::StartLyricsScroll).ok();
                            },
                            gdk::EventType::ButtonRelease => {
                                sender.output(AppMsg::EndLyricsScroll).ok();
                            },
                            _ => {}
                        }
                        gtk::glib::Propagation::Proceed
                    },
                }
            },

            adw::PreferencesPage {
                set_margin_bottom: 0,

                add = &adw::PreferencesGroup {
                    add = &adw::ActionRow {
                        add_css_class: "track-miniature",

                        add_controller = gtk::GestureClick {
                            connect_released[sender] => move |_, _, _, _| {
                                sender.input(SheetMsg::ChangeStackChild);
                            }
                        },

                        add_prefix = &gtk::Box {
                            set_orientation: gtk::Orientation::Horizontal,

                            #[name(mini_cover)]
                            gtk::Image {
                                add_css_class: "rounded-image",
                                set_pixel_size: 50,
                                set_overflow: gtk::Overflow::Hidden,
                                set_margin_bottom: 5,
                                set_margin_top: 5,
                                set_margin_end: 10,
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_margin_top: 13,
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
                                connect_clicked[sender] => move |_| {
                                    sender.output(AppMsg::TrackPrevious).ok();
                                }
                            },

                            gtk::Button {
                                set_align: gtk::Align::Center,
                                set_css_classes: &["circular", "flat"],
                                set_margin_end: 2,

                                #[watch]
                                set_icon_name: model.play_pause_icon,

                                connect_clicked[sender] => move |_| {
                                    sender.output(AppMsg::TrackPlayPause).ok();
                                }
                            },

                            gtk::Button {
                                set_align: gtk::Align::Center,
                                set_css_classes: &["circular", "flat"],
                                set_margin_end: 5,
                                set_icon_name: "skip-forward-symbolic",
                                connect_clicked[sender] => move |_| {
                                    sender.output(AppMsg::TrackNext).ok();
                                }
                            }
                        }
                    }
                }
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
                set_title: &fl!("no-lyrics"),
                set_icon_name: Some("search-symbolic"),
                gtk::Button {
                    set_label: &fl!("fetch-lyrics"),
                    set_halign: gtk::Align::Center,
                    add_css_class: "pill",
                    connect_clicked => SheetMsg::FetchLyrics,
                },
            }
        } -> {
            set_name: "empty_lyrics"
        },

        set_visible_child_name: "empty_lyrics",
    },

            view_stack_switcher = &adw::ViewSwitcher {
                set_policy: adw::ViewSwitcherPolicy::Wide,
                set_stack: Some(&view_stack),
                set_halign: gtk::Align::Center,
            },

            view_stack = &adw::ViewStack {
                add_titled_with_icon[Some("Player"), &fl!("player"), "audio-generic-symbolic"]: &player,
                add_titled_with_icon[Some("Lyrics"), &fl!("lyrics"), "lyrics-symbolic"]: &lyrics_stack,
            },
        }

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let lyrics: TypedListView<LyricsItem, gtk::NoSelection> = TypedListView::new();

        let model = SheetModel {
            play_pause_icon: "media-playback-start-symbolic",
            tracker: 0,
            position: 0.0,
            duration: 100.0,
            getting_position: false,
            getting_volume: false,
            repeat_stage: RepeatStage::NotRepeat,
            repeat_icon: "playlist-consecutive-symbolic",
            is_shuffle: false,
            volume_value: 1.0,
            volume_icon: "volume-high-symbolic",
            lyrics,
            scroll_animation: None,
            is_scroll_lyrics: false,
            current_lyrics_index: 0,
        };
        let lyrics_view = &model.lyrics.view;
        let widgets = view_output!();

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
        match message {
            SheetMsg::FetchLyrics => {
                sender.output(AppMsg::FetchLyrics { automatic: false }).ok();
            }
            SheetMsg::Play => self.set_play_pause_icon("media-playback-pause-symbolic"),
            SheetMsg::Pause => self.set_play_pause_icon("media-playback-start-symbolic"),
            SheetMsg::UpdatePlayer(title, artist, album, duration, texture) => {
                widgets.artist.set_label(&artist);
                widgets.title.set_label(&title);
                widgets.album.set_label(&album);
                widgets.title_label.set_label(&title);
                widgets.artist_label.set_label(&artist);
                self.set_duration(duration as f64);
                if let Some(texture) = texture {
                    widgets.cover.set_paintable(Some(&texture));
                    widgets.mini_cover.set_paintable(Some(&texture));
                } else {
                    widgets.cover.set_icon_name(Some("Myouzic"));
                    widgets.mini_cover.set_icon_name(Some("Myouzic"));
                }
            }
            SheetMsg::StartGetPosition => {
                self.set_getting_position(true);
            }
            SheetMsg::GetPosition(position) => {
                self.set_position(position);
            }
            SheetMsg::EndGetPosition => {
                self.set_getting_position(false);
            }
            SheetMsg::SetPosition(value) => {
                self.set_position(value);
                self.set_getting_position(false);
            }
            SheetMsg::SetGettingVolume(bool) => {
                self.set_getting_volume(bool);
            }
            SheetMsg::SetVolumeIcon(icon) => {
                self.set_volume_icon(icon);
            }
            SheetMsg::SetVolumeScale(value) => {
                self.set_volume_value(value);
            }
            SheetMsg::SetShuffle(bool) => {
                self.set_is_shuffle(bool);
            }
            SheetMsg::SetRepeatStage(stage) => {
                self.set_repeat_stage(stage);
            }
            SheetMsg::SetRepeatIcon(icon) => {
                self.set_repeat_icon(icon);
            }
            SheetMsg::ScrollLyrics(position) => {
                if let Some(idx) = self.lyrics.find(|c| c.position() == Some(position)) {
                    self.lyrics.iter().for_each(|c| c.borrow().unaccent());
                    let cell = self.lyrics.get(idx).unwrap();
                    cell.borrow().accent();
                    if !self.is_scroll_lyrics {
                        let scrolled_window = &widgets.scrolled_window;
                        let vadj = scrolled_window.vadjustment();
                        let row_height = 50.0;
                        let target_value = (idx as f64) * row_height;
                        let target_value = target_value
                            .max(vadj.lower())
                            .min(vadj.upper() - vadj.page_size())
                            as u64;

                        let current_value = vadj.value();
                        let target = adw::CallbackAnimationTarget::new(glib::clone!(
                            #[weak]
                            vadj,
                            move |value| {
                                vadj.set_value(value);
                            }
                        ));
                        let animation = adw::TimedAnimation::new(
                            scrolled_window,
                            current_value,
                            target_value as f64,
                            100,
                            target,
                        );

                        if let Some(scroll_animation) = &self.scroll_animation {
                            scroll_animation.pause();
                        }
                        animation.set_easing(adw::Easing::EaseInOutCubic);
                        animation.play();

                        self.set_scroll_animation(Some(animation.into()));

                        self.set_current_lyrics_index(idx as usize);
                    }
                }
            }
            SheetMsg::SetLyrics(lyrics, sender) => {
                self.set_current_lyrics_index(0);
                self.lyrics.clear();
                if !lyrics.is_empty() {
                    for (position, text) in lyrics.iter() {
                        if text.is_empty() {
                            continue;
                        }
                        let lyric_item = glib::clone!(
                            #[strong]
                            sender,
                            move || LyricsItem::new(
                                sender,
                                text.to_string(),
                                position.map(|v| v as i64)
                            )
                        )();
                        self.lyrics.append(lyric_item);
                    }
                    widgets.lyrics_stack.set_visible_child_name("lyrics");
                } else {
                    widgets.lyrics_stack.set_visible_child_name("empty_lyrics");
                }
            }
            SheetMsg::ChangeStackChild => {
                if widgets.view_stack.visible_child_name().unwrap() == "Player" {
                    widgets.view_stack.set_visible_child_name("Lyrics")
                } else {
                    widgets.view_stack.set_visible_child_name("Player")
                }
            }
        }
        self.update_view(widgets, sender);
    }
}
