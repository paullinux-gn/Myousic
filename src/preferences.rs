// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::glib;
use relm4::adw::prelude::{
    ActionRowExt, AdwDialogExt, ComboRowExt, PreferencesDialogExt, PreferencesGroupExt,
    PreferencesPageExt, PreferencesRowExt,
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
    settings: Settings,
    pub background_playback: bool,
    pub mono_mode: bool,
    pub current_rp_mode: ReplayGainMode,
    pub separate_covers: bool,
    pub auto_restore_playlist: bool,
    pub default_previous_button_behavior: bool,
    pub auto_fetch_cover_art: bool,
}

#[derive(Debug)]
pub enum PreferencesMsg {
    BackgroundGranted,
    BackgroundDenied,
    SetAccessToBackground(bool),
    SetReplayGainMode(ReplayGainMode),
    SetMonoSound(bool),
    SetSeparateCovers(bool),
    SetAutoRestore(bool),
    SetAutoFetchCoverArt(bool),
    ChangeBehavior(bool),
}

#[relm4::component(pub)]
impl Component for PreferencesModel {
    type Init = ();
    type Input = PreferencesMsg;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {
        adw::PreferencesDialog {
            set_content_height: 480,
            set_content_width: 430,
            add = &adw::PreferencesPage {
                add = &adw::PreferencesGroup {
                    set_title: &fl!("general"),
                    add = &adw::SwitchRow {
                        set_title: &fl!("auto-restore"),
                        set_subtitle: &fl!("auto-restore-subtitle"),
                        set_active: model.auto_restore_playlist,
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::SetAutoRestore(btn.is_active()))
                        },
                    },
                    add = &adw::SwitchRow {
                        set_title: &fl!("skip-previous"),
                        set_subtitle: &fl!("skip-previous-subtitle"),
                        set_active: model.default_previous_button_behavior,
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::ChangeBehavior(btn.is_active()))
                        },
                    },
                },
                add = &adw::PreferencesGroup {
                    set_title: &fl!("playback"),
                    add = &adw::SwitchRow {
                        set_title: &fl!("background-playback"),
                        set_subtitle: &fl!("keep-playing-after-close"),
                        set_active: model.background_playback,
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::SetAccessToBackground(btn.is_active()))
                        },
                    },
                    add = &adw::SwitchRow {
                        set_title: &fl!("mono-audio-mode"),
                        set_subtitle: &fl!("mono-audio-mode-subtitle"),
                        set_active: model.mono_mode,
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::SetMonoSound(btn.is_active()))
                        },
                    },
                    add = &adw::ComboRow {
                        set_title: &fl!("replaygain"),
                        set_model: Some(&gtk::StringList::new(&[
                            &fl!("track"),
                            &fl!("album"),
                            &fl!("off"),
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
                },
                add = &adw::PreferencesGroup {
                    set_title: &fl!("library"),
                    add = &adw::SwitchRow {
                        set_title: &fl!("auto-fetch-covers"),
                        set_subtitle: &fl!("auto-fetch-covers-subtitle"),
                        set_active: model.auto_fetch_cover_art,
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::SetAutoFetchCoverArt(btn.is_active()))
                        },
                    },
                    #[name(separate_covers_row)]
                    add = &adw::SwitchRow {
                        set_title: &fl!("load-cover-per-track"),
                        set_subtitle: &fl!("load-cover-tooltip"),
                        // Here we don't need #[watch]
                        // It's only init value
                        set_active: model.separate_covers,
                        connect_active_notify[sender] => move |btn| {
                            sender.input(PreferencesMsg::SetSeparateCovers(btn.is_active()))
                        },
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
        let settings = Settings::load();

        let model = PreferencesModel {
            settings,
            tracker: 0,
            background_playback: settings.background_playback,
            mono_mode: settings.mono_mode,
            current_rp_mode: settings.replay_gain,
            separate_covers: settings.separate_scan_covers,
            auto_restore_playlist: settings.auto_restore_playlsit,
            default_previous_button_behavior: settings.default_previous_button_behavior,
            auto_fetch_cover_art: settings.auto_fetch_cover_art,
        };

        sender.output(AppMsg::SetMonoSound).ok();

        if model.auto_restore_playlist {
            sender.output(AppMsg::RestorePlaylist).ok();
        }

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _: &Self::Root,
    ) {
        self.reset();
        match message {
            PreferencesMsg::ChangeBehavior(behavior) => {
                self.set_default_previous_button_behavior(behavior)
            }
            PreferencesMsg::SetAutoRestore(restore) => self.set_auto_restore_playlist(restore),
            PreferencesMsg::SetAutoFetchCoverArt(fetch) => {
                self.set_auto_fetch_cover_art(fetch);
                self.settings.auto_fetch_cover_art = fetch;
                self.settings.save();
                if fetch {
                    sender.output(AppMsg::FindCoverArt { automatic: true }).ok();
                }
            }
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
                sender.output(AppMsg::SetCheckButtonStatus(separate)).ok();
                widgets.separate_covers_row.set_active(separate);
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
        self.update_view(widgets, sender);
    }

    fn shutdown(&mut self, _: &mut Self::Widgets, _: relm4::Sender<Self::Output>) {
        self.settings.separate_scan_covers = self.separate_covers;
        self.settings.replay_gain = self.current_rp_mode;
        self.settings.mono_mode = self.mono_mode;
        self.settings.background_playback = self.background_playback;
        self.settings.auto_restore_playlsit = self.auto_restore_playlist;
        self.settings.save();
    }
}
