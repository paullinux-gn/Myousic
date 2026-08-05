// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::glib;
use relm4::adw::prelude::{
    ActionRowExt, ComboRowExt, PreferencesDialogExt, PreferencesGroupExt, PreferencesPageExt,
    PreferencesRowExt,
};
use relm4::prelude::*;
use relm4::{ComponentParts, ComponentSender, adw};

use crate::app::AppMsg;
use crate::backend::gst_audio_effects::ReplayGainMode;
use crate::backend::utils::{Settings, portal_request_background};
use crate::fl;

#[derive(Debug)]
#[tracker::track]
pub struct PreferencesModel {
    // TODO: Move fields from AppModel to PreferencesModel
    pub background_playback: bool,
    pub mono_mode: bool,
    pub current_rp_mode: ReplayGainMode,
    pub separate_covers: bool,
}

#[derive(Debug)]
pub enum PreferencesMsg {
    BackgroundGranted,
    BackgroundDenied,
    SetAccessToBackground(bool),
    SetReplayGainMode(ReplayGainMode),
    SetMonoSound(bool),
    SetSeparateCovers(bool)
}

#[relm4::component(pub)]
impl Component for PreferencesModel {
    type Init = ();
    type Input = PreferencesMsg;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {
        adw::PreferencesDialog {
            add = &adw::PreferencesPage {
                add = &adw::PreferencesGroup {
                    set_title: "Playback",
                    add = &adw::SwitchRow {
                        set_title: "Background Playback",
                        set_active: model.background_playback,
                        add_prefix = &gtk::Image {
                            set_align: gtk::Align::Center,
                            set_icon_name: Some("audio-only-symbolic"),
                        },
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::SetAccessToBackground(btn.is_active()))
                        },
                    },
                    add = &adw::SwitchRow {
                        set_title: "Mono Audio Mode",
                        set_active: model.mono_mode,
                        add_prefix = &gtk::Image {
                            set_align: gtk::Align::Center,
                            set_icon_name: Some("audio-only-symbolic"),
                        },
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::SetMonoSound(btn.is_active()))
                        },
                    },
                    add = &adw::SwitchRow {
                        set_title: &fl!("load-cover-per-track"),
                        // Here we don't need #[watch]
                        // It's only init value
                        set_active: model.separate_covers,
                        add_prefix = &gtk::Image {
                            set_align: gtk::Align::Center,
                            set_icon_name: Some("audio-only-symbolic"),
                        },
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::SetSeparateCovers(btn.is_active()))
                        },
                    },
                    add = &adw::ComboRow {
                        set_title: "ReplayGainMode",
                        set_model: Some(&gtk::StringList::new(&[
                            "Track",
                            "Album",
                            "Off",
                        ])),
                        set_selected: match model.current_rp_mode {
                            ReplayGainMode::Track => 0,
                            ReplayGainMode::Album => 1,
                            ReplayGainMode::Off => 2,
                        },
                        connect_selected_notify[sender] => move |s| {
                            match s.selected() {
                                0 => sender.input(PreferencesMsg::SetReplayGainMode(ReplayGainMode::Track)),
                                1 => sender.input(PreferencesMsg::SetReplayGainMode(ReplayGainMode::Album)),
                                2 => sender.input(PreferencesMsg::SetReplayGainMode(ReplayGainMode::Off)),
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
        let settings = Settings::load();

        let model = PreferencesModel {
            tracker: 0,
            background_playback: settings.background_playback,
            mono_mode: settings.mono_mode,
            current_rp_mode: settings.replay_gain,
            separate_covers: settings.separate_scan_covers,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(
        &mut self,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        self.reset();
        match message {
            PreferencesMsg::SetReplayGainMode(rp) => {
                self.set_current_rp_mode(rp);
                sender.output(AppMsg::SetReplayGainMode).ok();
            }
            PreferencesMsg::SetMonoSound(mono) => {
                self.set_mono_mode(mono);
                sender.output(AppMsg::SetMonoSound).ok();
            }
            PreferencesMsg::SetSeparateCovers(separate) => {
                self.set_separate_covers(separate);
            }
            PreferencesMsg::BackgroundGranted => self.set_background_playback(true),
            PreferencesMsg::BackgroundDenied => self.set_background_playback(false),
            PreferencesMsg::SetAccessToBackground(access) => {
                if access {
                    glib::MainContext::default().spawn_local(glib::clone!(
                        #[strong]
                        sender,
                        async move {
                            portal_request_background(sender).await;
                        }
                    ));
                } else {
                    sender.input(PreferencesMsg::BackgroundDenied);
                }
            }
        }
    }
}
