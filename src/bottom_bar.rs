// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::gdk::Texture;
use gtk::prelude::*;
use relm4::adw::prelude::ActionRowExt;
use relm4::prelude::*;
use relm4::{ComponentParts, ComponentSender, adw};

use crate::app::AppMsg;

#[derive(Debug)]
#[tracker::track]
pub struct BottomBarModel {
    play_pause_icon: &'static str,
    miniplayer_visible: bool,
}

#[derive(Debug)]
pub enum BottomBarMsg {
    Play,
    Pause,
    UpdateMiniPlayer(String, String, Option<Texture>),
    ToggleMiniPlayer,
    SetMiniPlayerVisibile(bool),
}

#[relm4::component(pub)]
impl Component for BottomBarModel {
    type Init = ();
    type Input = BottomBarMsg;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {
        #[root]
        row = adw::ActionRow {
            #[watch]
            set_visible: model.miniplayer_visible,
                add_prefix = &gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    #[name(mini_cover)]
                    gtk::Image {
                        add_css_class: "rounded-image",
                        set_overflow: gtk::Overflow::Hidden,
                        set_icon_name: Some("Myousic"),
                        set_pixel_size: 45,
                        set_margin_end: 15,
                        set_margin_bottom: 7,
                        set_margin_start: 3,
                        set_margin_top: 7,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_margin_top: 8,
                        #[name(title)]
                        gtk::Label {
                            add_css_class: "large-title",
                            set_halign: gtk::Align::Start,
                            set_ellipsize: gtk::pango::EllipsizeMode::End,
                        },

                        #[name(artist)]
                        gtk::Label {
                            add_css_class: "small-title",
                            set_halign: gtk::Align::Start,
                            set_ellipsize: gtk::pango::EllipsizeMode::End,
                        },
                    }
                },

                add_suffix = &gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,

                    gtk::Button {
                        set_align: gtk::Align::Center,
                        set_css_classes: &["circular", "flat"],
                        set_icon_name: "media-skip-backward-symbolic",
                        set_margin_end: 3,
                        connect_clicked[sender] => move |_| {
                            sender.output(AppMsg::TrackPrevious).unwrap()
                        }
                    },

                    gtk::Button {
                        set_align: gtk::Align::Center,
                        set_css_classes: &["circular", "flat"],
                        set_margin_end: 3,
                        #[watch]
                        set_icon_name: model.play_pause_icon,
                        connect_clicked[sender] => move |_| {
                            sender.output(AppMsg::TrackPlayPause).unwrap()
                        }
                    },

                    gtk::Button {
                        set_align: gtk::Align::Center,
                        set_css_classes: &["circular", "flat"],
                        set_icon_name: "media-skip-forward-symbolic",
                        set_margin_end: 3,
                        connect_clicked[sender] => move |_| {
                            sender.output(AppMsg::TrackNext).unwrap()
                        }
                    }
                }
            },
    }

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = BottomBarModel {
            play_pause_icon: "media-playback-start-symbolic",
            miniplayer_visible: false,
            tracker: 0,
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
            BottomBarMsg::Play => self.set_play_pause_icon("media-playback-pause-symbolic"),
            BottomBarMsg::Pause => self.set_play_pause_icon("media-playback-start-symbolic"),
            BottomBarMsg::UpdateMiniPlayer(title, artist, texture) => {
                widgets.artist.set_label(&artist);
                widgets.title.set_label(&title);
                if let Some(texture) = texture {
                    widgets.mini_cover.set_paintable(Some(&texture));
                } else {
                    widgets.mini_cover.set_icon_name(Some("Myousic"));
                }
            }
            BottomBarMsg::ToggleMiniPlayer => {
                self.set_miniplayer_visible(!self.miniplayer_visible);
            }
            BottomBarMsg::SetMiniPlayerVisibile(visible) => {
                self.set_miniplayer_visible(visible);
            }
        }
        self.update_view(widgets, sender);
    }
}
