// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{glib, prelude::*};
use relm4::actions::*;
use relm4::prelude::*;

use crate::app::AppMsg;
use crate::fl;
use crate::shortcuts::ShortcutsAction;

#[derive(Debug)]
pub struct MenuModel {
    action_clear_playlist: RelmAction<ActionClearPlaylist>,
    action_reload_library: RelmAction<ActionReloadLibrary>,
    action_open_directory: RelmAction<OpenDirectoryAction>,
    action_preferences: RelmAction<PreferencesAction>,
}

#[derive(Debug)]
pub enum MenuMsg {
    SetActionsEnabled(bool),
    SetPreferencesActionEnabled(bool),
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
            set_tooltip_text: Some(&fl!("main-menu")),
            set_halign: gtk::Align::Start,
            set_menu_model: Some(&main_menu),
        }
    }

    menu! {
        main_menu: {
            section! {
                &fl!("open-directory") => OpenDirectoryAction,
            },
            section! {
                &fl!("add-folder") => ActionOpenRequest,
                &fl!("add-song") => ActionOpenSong,
                &fl!("clear") => ActionClearPlaylist,
                &fl!("reload-library") => ActionReloadLibrary,
                &fl!("find-cover-art") => FindCoverArtAction,
            },
            section! {
                &fl!("preferences") => PreferencesAction,
                &fl!("interface") => InterfaceAction,
                &fl!("about") => ActionAbout,
                &fl!("keyboard-shortcuts") => ShortcutsAction
            },
            section! {
                &fl!("quit") => ActionQuit
            },
        }
    }

    fn init(
        init: Self::Init,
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
        app.set_accelerators_for_action::<PreferencesAction>(&["<primary>comma"]);

        let action_preferences: RelmAction<PreferencesAction> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::ShowPreferencesDialog).ok();
                }
            ))
        };

        let action_reload_library: RelmAction<ActionReloadLibrary> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::Clear).ok();
                    sender.output(AppMsg::RestorePlaylist).ok();
                }
            ))
        };

        let action_open_directory: RelmAction<OpenDirectoryAction> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::OpenCurrentDirectory).ok();
                }
            ))
        };

        let action_open_request: RelmAction<ActionOpenRequest> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::OpenRequest).ok();
                }
            ))
        };

        let action_open_song: RelmAction<ActionOpenSong> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::OpenSong).ok();
                }
            ))
        };

        let action_clear_playlist: RelmAction<ActionClearPlaylist> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::ClearPlaylist).ok();
                }
            ))
        };

        let action_quit: RelmAction<ActionQuit> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::Quit).ok();
                }
            ))
        };

        let about_action: RelmAction<ActionAbout> = {
            RelmAction::new_stateless(glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender.output(AppMsg::ShowAboutDialog).ok();
                }
            ))
        };

        let mut actions_group = RelmActionGroup::<MainMenuActionGroup>::new();
        actions_group.add_action(RelmAction::<FindCoverArtAction>::new_stateless(
            glib::clone!(
                #[strong]
                sender,
                move |_| {
                    sender
                        .output(AppMsg::FindCoverArt { automatic: false })
                        .ok();
                }
            ),
        ));
        actions_group.add_action(RelmAction::<InterfaceAction>::new_stateless(glib::clone!(
            #[strong]
            sender,
            move |_| {
                sender.output(AppMsg::ShowInterfaceDialog).ok();
            }
        )));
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
            action_preferences,
            move || action_preferences
        ))());
        actions_group.add_action((glib::clone!(
            #[strong]
            action_reload_library,
            move || action_reload_library
        ))());
        actions_group.register_for_widget(&init);

        let model = MenuModel {
            action_clear_playlist,
            action_reload_library,
            action_open_directory,
            action_preferences,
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
            MenuMsg::SetPreferencesActionEnabled(enabled) => {
                self.action_preferences.set_enabled(enabled);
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
relm4::new_stateless_action!(PreferencesAction, MainMenuActionGroup, "preferences_dialog");
relm4::new_stateless_action!(InterfaceAction, MainMenuActionGroup, "interface_dialog");
relm4::new_stateless_action!(FindCoverArtAction, MainMenuActionGroup, "find_cover_art");
