// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{glib, prelude::*};
use i18n_embed_fl::fl;
use relm4::actions::*;
use relm4::prelude::*;

use crate::I18N;
use crate::app::AppMsg;
use crate::backend::replaygain::ReplayGainMode;
use crate::shortcuts::ShortcutsAction;

#[derive(Debug)]
pub struct MenuModel {
    action_clear_playlist: RelmAction<ActionClearPlaylist>,
    action_reload_library: RelmAction<ActionReloadLibrary>,
    action_open_directory: RelmAction<OpenDirectoryAction>,
    actions_rp: RelmAction<SetReplayGainMode>,
}

#[derive(Debug)]
pub enum MenuMsg {
    SetActionsEnabled(bool),
    SetRpActionEnabled(bool),
    SetOpenDirActionEnabled(bool),
    OpenPrimaryMenu,
}

#[relm4::component(pub)]
impl Component for MenuModel {
    type Init = adw::ApplicationWindow;
    type Input = MenuMsg;
    type Output = AppMsg;
    type CommandOutput = ();

    view! {
        #[name(menu_button)]
        gtk::MenuButton {
            set_icon_name: "open-menu-symbolic",
            set_has_tooltip: true,
            set_tooltip_text: Some(&fl!(I18N, "main-menu")),
            set_halign: gtk::Align::Start,
            #[wrap(Some)]
            set_popover = &gtk::PopoverMenu::from_model(Some(&main_menu)),
        }
    }

    menu! {
        main_menu: {
            section! {
                &fl!(I18N, "open-directory") => OpenDirectoryAction,
            },
            section! {
                &fl!(I18N, "add-folder") => ActionOpenRequest,
                &fl!(I18N, "add-song") => ActionOpenSong,
                &fl!(I18N, "clear") => ActionClearPlaylist,
                &fl!(I18N, "reload-library") => ActionReloadLibrary,
            },
            section! {
                &fl!(I18N, "replaygain") {
                    &fl!(I18N, "track") => SetReplayGainMode(0_u8),
                    &fl!(I18N, "album")  => SetReplayGainMode(1_u8),
                    &fl!(I18N, "off")  => SetReplayGainMode(2_u8),
                }
            },
            section! {
                &fl!(I18N, "about") => ActionAbout,
                &fl!(I18N, "keyboard-shortcuts") => ShortcutsAction
            },
            section! {
                &fl!(I18N, "quit") => ActionQuit
            },
        }
    }

    fn init(
        window: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let app = relm4::main_application();
        app.set_accelerators_for_action::<ActionOpenRequest>(&["<primary>A"]);
        app.set_accelerators_for_action::<ActionOpenSong>(&["<primary>S"]);
        app.set_accelerators_for_action::<ActionClearPlaylist>(&["<primary>L"]);
        app.set_accelerators_for_action::<ActionQuit>(&["<primary>Q"]);
        app.set_accelerators_for_action::<ActionReloadLibrary>(&["<primary>R"]);
        app.set_accelerators_for_action::<OpenDirectoryAction>(&["<primary>D"]);

        // We can't use ReplayGainMode directly, because glib requires to implement a bunch of useless traits
        let actions_rp: RelmAction<SetReplayGainMode> = RelmAction::new_stateful_with_target_value(
            &0u8,
            glib::clone!(
                #[strong]
                sender,
                move |_, state: &mut u8, value: u8| {
                    *state = value;

                    let mode = match value {
                        1 => ReplayGainMode::Track,
                        2 => ReplayGainMode::Album,
                        _ => ReplayGainMode::Off,
                    };

                    sender.output(AppMsg::SetReplayGainMode(mode)).unwrap();
                }
            ),
        );

        let action_reload_library: RelmAction<ActionReloadLibrary> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::Clear).unwrap();
                    sender.output(AppMsg::RestorePlaylist).unwrap();
                }
            ))
        };

        let action_open_directory: RelmAction<OpenDirectoryAction> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::OpenCurrentDirectory).unwrap();
                }
            ))
        };

        let action_open_request: RelmAction<ActionOpenRequest> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::OpenRequest).unwrap();
                }
            ))
        };

        let action_open_song: RelmAction<ActionOpenSong> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::OpenSong).unwrap();
                }
            ))
        };

        let action_clear_playlist: RelmAction<ActionClearPlaylist> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::ClearPlaylist).unwrap();
                }
            ))
        };

        let action_quit: RelmAction<ActionQuit> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::Quit).unwrap();
                }
            ))
        };

        let about_action: RelmAction<ActionAbout> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::ShowAboutDialog).unwrap();
                }
            ))
        };

        let mut actions_group = RelmActionGroup::<MainMenuActionGroup>::new();
        actions_group.add_action(action_open_request);
        actions_group.add_action(action_open_song);
        actions_group.add_action((glib::clone!(
            #[strong]
            action_clear_playlist,
            move || action_clear_playlist
        ))());
        actions_group.add_action(action_quit);
        actions_group.add_action((glib::clone!(
            #[strong]
            action_open_directory,
            move || action_open_directory
        ))());
        actions_group.add_action(about_action);
        actions_group.add_action((glib::clone!(
            #[strong]
            action_reload_library,
            move || action_reload_library
        ))());
        actions_group.add_action((glib::clone!(
            #[strong]
            actions_rp,
            move || actions_rp
        ))());
        actions_group.register_for_widget(&window);

        let model = MenuModel {
            action_clear_playlist,
            action_reload_library,
            actions_rp,
            action_open_directory,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match msg {
            MenuMsg::SetActionsEnabled(enabled) => {
                self.action_clear_playlist.set_enabled(enabled);
                self.action_reload_library.set_enabled(enabled);
                self.action_open_directory.set_enabled(enabled)
            }
            MenuMsg::SetOpenDirActionEnabled(enabled) => {
                self.action_open_directory.set_enabled(enabled);
            }
            MenuMsg::SetRpActionEnabled(enabled) => {
                self.actions_rp.set_enabled(enabled);
            }
            MenuMsg::OpenPrimaryMenu => {
                widgets.menu_button.popup();
            }
        }
        self.update_view(widgets, sender);
    }
}

relm4::new_action_group!(pub MainMenuActionGroup, "main_menu_action_group");

relm4::new_stateful_action!(SetReplayGainMode, MainMenuActionGroup, "replaygain", u8, u8);

relm4::new_stateless_action!(ActionOpenRequest, MainMenuActionGroup, "open_request");
relm4::new_stateless_action!(ActionOpenSong, MainMenuActionGroup, "open_song");
relm4::new_stateless_action!(ActionClearPlaylist, MainMenuActionGroup, "clear_playlist");
relm4::new_stateless_action!(ActionQuit, MainMenuActionGroup, "quit");
relm4::new_stateless_action!(ActionAbout, MainMenuActionGroup, "about");
relm4::new_stateless_action!(ActionReloadLibrary, MainMenuActionGroup, "reload_library");
relm4::new_stateless_action!(OpenDirectoryAction, MainMenuActionGroup, "open_directory");
