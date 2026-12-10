// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use gtk::{glib, prelude::*};
use relm4::ComponentSender;
use relm4::actions::{RelmAction, RelmActionGroup};
use relm4::adw::prelude::AdwDialogExt;
use relm4::prelude::*;
use relm4_components::open_dialog::*;

use crate::app::{AppModel, AppMsg};
use crate::bottom_bar::BottomBarModel;
use crate::drag_overlay::DragOverlayModel;
use crate::fl;
use crate::menu::MenuModel;
use crate::preferences::PreferencesModel;
use crate::sheet_layout::SheetModel;
use crate::shortcuts::{
    ChangeStackChildAction, CopyAction, EscAction, FindAction, FullMuteVolumeAction,
    NextLineAction, NextSongAction, OpenPrimaryMenuAction, PlayPauseAction, PlaybackActionGroup,
    PositionBackwardAction, PositionForwardAction, PreviousLineAction, PreviousSongAction,
    ShortcutsAction, ShortcutsView, ShortcutsViewActionGroup, ShuffleAction, UIActionGroup,
    VolumeDownAction, VolumeUpAction,
};
use crate::tracklist::PlaylistModel;

pub fn init_dialogs(
    root: &adw::ApplicationWindow,
    sender: &ComponentSender<AppModel>,
) -> (
    Controller<OpenDialogInner<MultiSelection>>,
    Controller<OpenDialogInner<MultiSelection>>,
) {
    let open_dialog_folder = OpenDialogMulti::builder()
        .transient_for_native(root)
        .launch(OpenDialogSettings {
            folder_mode: true,
            ..Default::default()
        })
        .forward(sender.input_sender(), |response| match response {
            OpenDialogResponse::Accept(paths) => AppMsg::OpenMusicFolders(paths),
            OpenDialogResponse::Cancel => AppMsg::Ignore,
        });

    let open_dialog_song = {
        let audio_filter = gtk::FileFilter::new();
        audio_filter.set_name(Some("Audio Files"));

        ["audio/*"]
            .into_iter()
            .for_each(|mime| audio_filter.add_mime_type(mime));

        OpenDialogMulti::builder()
            .transient_for_native(root)
            .launch(OpenDialogSettings {
                filters: vec![audio_filter],
                ..Default::default()
            })
            .forward(sender.input_sender(), |response| match response {
                OpenDialogResponse::Accept(paths) => AppMsg::OpenResponse(paths, true),
                OpenDialogResponse::Cancel => AppMsg::Ignore,
            })
    };

    open_dialog_song.widget().set_title(&fl!("select-song"));
    open_dialog_folder.widget().set_title(&fl!("select-folder"));

    (open_dialog_folder, open_dialog_song)
}

pub fn register_shortcuts(root: &adw::ApplicationWindow, sender: &ComponentSender<AppModel>) {
    let mut application_shortcuts_group = RelmActionGroup::<ShortcutsViewActionGroup>::new();

    // Register shortcuts for root
    let shortcuts = ShortcutsView::builder().launch(()).detach();

    let shortcuts_action = RelmAction::<ShortcutsAction>::new_stateless(glib::clone!(
        #[weak]
        root,
        move |_| {
            shortcuts.widgets().dialog.present(Some(&root));
        }
    ));

    application_shortcuts_group.add_action(shortcuts_action);
    application_shortcuts_group.register_for_widget(root);

    let mut application_ui_group = RelmActionGroup::<UIActionGroup>::new();

    let shortcuts_action = RelmAction::<ChangeStackChildAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::ChangeStackChild);
        }
    ));

    let copy_action = RelmAction::<CopyAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::CopyLyricsLine);
        }
    ));

    let find_action = RelmAction::<FindAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::ToggleSearch);
        }
    ));

    let toggle_primary_menu = RelmAction::<OpenPrimaryMenuAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::OpenPrimaryMenu);
        }
    ));

    let escape = RelmAction::<EscAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::EscapeSelectionMode);
        }
    ));

    application_ui_group.add_action(toggle_primary_menu);
    application_ui_group.add_action(copy_action);
    application_ui_group.add_action(find_action);
    application_ui_group.add_action(shortcuts_action);
    application_ui_group.add_action(escape);
    application_ui_group.register_for_widget(root);

    let mut application_playback_group = RelmActionGroup::<PlaybackActionGroup>::new();

    let toggle_play_pause_action = RelmAction::<PlayPauseAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::TrackPlayPause);
        }
    ));

    let previous_song_action = RelmAction::<PreviousSongAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::TrackPrevious);
        }
    ));

    let toggle_sidebar_action = RelmAction::<NextSongAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::TrackNext);
        }
    ));

    let volume_up_action = RelmAction::<VolumeUpAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::VolumeUp);
        }
    ));

    let volume_down_action = RelmAction::<VolumeDownAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::VolumeDown);
        }
    ));

    let mute_volume_action = RelmAction::<FullMuteVolumeAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::ChangeVolumeScale(0.0));
        }
    ));

    let positon_forward_action = RelmAction::<PositionForwardAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::PositionForward);
        }
    ));

    let positon_backward_action =
        RelmAction::<PositionBackwardAction>::new_stateless(glib::clone!(
            #[strong]
            sender,
            move |_| {
                sender.input(AppMsg::PositionBackward);
            }
        ));

    let toggle_shuffle = RelmAction::<ShuffleAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::ShufflePlaylist);
        }
    ));

    let next_line = RelmAction::<NextLineAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::NextLineLyrics);
        }
    ));

    let previous_line = RelmAction::<PreviousLineAction>::new_stateless(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::PreviousLineLyrics);
        }
    ));

    application_playback_group.add_action(toggle_shuffle);
    application_playback_group.add_action(toggle_play_pause_action);
    application_playback_group.add_action(previous_song_action);
    application_playback_group.add_action(toggle_sidebar_action);
    application_playback_group.add_action(volume_up_action);
    application_playback_group.add_action(volume_down_action);
    application_playback_group.add_action(positon_forward_action);
    application_playback_group.add_action(positon_backward_action);
    application_playback_group.add_action(mute_volume_action);
    application_playback_group.add_action(next_line);
    application_playback_group.add_action(previous_line);
    application_playback_group.register_for_widget(root);
}

#[allow(clippy::type_complexity)]
pub fn init_controllers(
    root: adw::ApplicationWindow,
    sender: ComponentSender<AppModel>,
) -> (
    Controller<PlaylistModel>,
    Controller<DragOverlayModel>,
    Controller<MenuModel>,
    Controller<BottomBarModel>,
    Controller<SheetModel>,
    Controller<PreferencesModel>,
) {
    let playlist = PlaylistModel::builder()
        .launch(())
        .forward(sender.input_sender(), |msg| msg);

    let bottom_bar = BottomBarModel::builder()
        .launch(())
        .forward(sender.input_sender(), |msg| msg);

    let drag_overlay = DragOverlayModel::builder()
        .launch(())
        .forward(sender.input_sender(), |msg| msg);

    let sheet_layout = SheetModel::builder()
        .launch(())
        .forward(sender.input_sender(), |msg| msg);

    let preferences = PreferencesModel::builder()
        .launch(())
        .forward(sender.input_sender(), |msg| msg);

    let menu = glib::clone!(
        #[strong]
        sender,
        #[strong(rename_to=main_window)]
        root,
        move || MenuModel::builder()
            .launch(main_window)
            .forward(sender.input_sender(), |msg| msg)
    )();

    (
        playlist,
        drag_overlay,
        menu,
        bottom_bar,
        sheet_layout,
        preferences,
    )
}

pub fn ui_signals_handler(
    sender: ComponentSender<AppModel>,
    split_view: adw::NavigationSplitView,
    volume_popover: gtk::Popover,
    bottom_sheet: adw::BottomSheet,
) {
    split_view.connect_show_content_notify(glib::clone!(
        #[strong]
        sender,
        move |sv| {
            let sidebar_visible = !sv.shows_content();
            sender.input(AppMsg::SetSidebarVisible(sidebar_visible));
        }
    ));

    volume_popover.connect_closed(glib::clone!(
        #[strong]
        sender,
        move |_| {
            sender.input(AppMsg::EndChangeVolume);
        }
    ));

    split_view.connect_collapsed_notify(move |sv| {
        sender.input(AppMsg::SetSidebarVisible(!sv.is_collapsed()));
        if !sv.is_collapsed() {
            bottom_sheet.set_open(false);
        }
    });
}

pub fn open_startup_source(sender: ComponentSender<AppModel>) {
    // App handles track/folder from file manager or from args
    glib::clone!(
        #[strong]
        sender,
        move || {
            let _ = crate::APP_SENDER.set(sender);
        }
    )();

    glib::idle_add_local_once({
        move || {
            if let Some(path) = crate::OPEN_FILE.lock().unwrap().take() {
                sender.input(AppMsg::OpenResponse(path, true));
            } else {
                sender.input(AppMsg::OpenStartupPlaylist);
            }
        }
    });
}
