use gtk::gdk;
use gtk::gdk::Texture;
use gtk::prelude::*;
use i18n_embed_fl::fl;
use relm4::prelude::*;
use relm4::{ComponentParts, ComponentSender, adw};

use crate::app::{AppMsg, RepeatStage};
use crate::i18n::I18N;

#[derive(Debug)]
#[tracker::track]
pub struct SheetModel {
    miniplayer_visible: bool,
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
}

#[derive(Debug)]
pub enum SheetMsg {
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
}

#[relm4::component(pub)]
impl Component for SheetModel {
    type Init = ();
    type Input = SheetMsg;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {
        #[root]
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
                    set_icon_name: Some("Vinyl"),
                    set_overflow: gtk::Overflow::Hidden,
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_pixel_size: 250,
                    set_margin_bottom: 5,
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
                                set_tooltip_text: Some(&fl!(I18N, "play-prev-track")),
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
                                set_tooltip_text: Some(&fl!(I18N, "toggle-play-pause")),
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
                                set_tooltip_text: Some(&fl!(I18N, "play-next-track")),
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
                                    I18N,
                                    "current-volume",
                                    volume = format!("{:.0}", model.volume_value.abs() * 100.0)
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
                                    fl!(I18N, "disable-shuffle")
                                } else {
                                    fl!(I18N, "enable-shuffle")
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
                                    RepeatStage::NotRepeat => fl!(I18N, "do-not-repeat"),
                                    RepeatStage::RepeatPlaylist => fl!(I18N, "repeat-playlist"),
                                    RepeatStage::RepeatTrack => fl!(I18N, "repeat-current-song")
                                }),

                                connect_clicked => move |_| {
                                    sender.output(AppMsg::RepeatTrack).ok();
                                }
                            },
                        }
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
        let model = SheetModel {
            play_pause_icon: "media-playback-start-symbolic",
            miniplayer_visible: false,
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
        };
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
            SheetMsg::Play => self.set_play_pause_icon("media-playback-pause-symbolic"),
            SheetMsg::Pause => self.set_play_pause_icon("media-playback-start-symbolic"),
            SheetMsg::UpdatePlayer(title, artist, album, duration, texture) => {
                widgets.artist.set_label(&artist);
                widgets.title.set_label(&title);
                widgets.album.set_label(&album);
                self.set_duration(duration as f64);
                if let Some(texture) = texture {
                    widgets.cover.set_paintable(Some(&texture));
                } else {
                    widgets.cover.set_icon_name(Some("Vinyl"));
                }
            }
            SheetMsg::StartGetPosition => {
                self.set_getting_position(true);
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
            _ => {}
        }
        self.update_view(widgets, sender);
    }
}
