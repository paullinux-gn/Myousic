// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{ListScrollFlags, prelude::*};
use relm4::adw::prelude::{ActionRowExt, ComboRowExt, PreferencesDialogExt, PreferencesGroupExt, PreferencesPageExt, PreferencesRowExt};
use relm4::prelude::*;
use relm4::typed_view::grid::TypedGridView;
use relm4::{ComponentParts, ComponentSender, adw};

use crate::app::AppMsg;
use crate::backend::gst_audio_effects::ReplayGainMode;

#[derive(Debug)]
#[tracker::track]
pub struct PreferencesModel {
   
}

#[derive(Debug)]
pub enum PreferncesMsg {

}

#[relm4::component(pub)]
impl Component for PreferencesModel {
    type Init = ();
    type Input = PreferencesModel;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {
        adw::PreferencesDialog {
            add = &adw::PreferencesPage {
                add = &adw::PreferencesGroup {
                    set_title: "Playback",
                    add = &adw::SwitchRow {
                        set_title: "Background Playback",
                        add_prefix = &gtk::Image {
                            set_align: gtk::Align::Center,
                            set_icon_name: Some("audio-only-symbolic"),
                        }
                    },
                    add = &adw::SwitchRow {
                        set_title: "Mono Audio Mode",
                        add_prefix = &gtk::Image {
                            set_align: gtk::Align::Center,
                            set_icon_name: Some("audio-only-symbolic"),
                        }
                    },
                    add = &adw::ComboRow {
                        set_title: "ReplayGainMode",
                        set_model: Some(&gtk::StringList::new(&[
                            "Album",
                            "Track",
                            "Off",
                        ])),
                        set_selected: 2,
                        connect_selected_notify[sender] => move |s| {
                            match s.selected() {
                                0 => sender.output(AppMsg::SetReplayGainMode(ReplayGainMode::Album)).unwrap(),
                                1 => sender.output(AppMsg::SetReplayGainMode(ReplayGainMode::Track)).unwrap(),
                                2 => sender.output(AppMsg::SetReplayGainMode(ReplayGainMode::Off)).unwrap(),
                                _ => {},
                            }
                        },
                    }
                }
            }
        }
    }

    fn init(
        _: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = PreferencesModel { tracker: 0 };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {}
}