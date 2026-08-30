// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use relm4::actions::AccelsPlus;
use relm4::{ComponentParts, SimpleComponent, adw};

use crate::app::AppMsg;
use crate::fl;

relm4::new_action_group!(pub PlaybackActionGroup, "playback_action_group");
relm4::new_stateless_action!(pub PlayPauseAction, PlaybackActionGroup, "play_pause");
relm4::new_stateless_action!(pub PreviousSongAction, PlaybackActionGroup, "previous_song");
relm4::new_stateless_action!(pub NextSongAction, PlaybackActionGroup, "next_song");
relm4::new_stateless_action!(pub VolumeUpAction, PlaybackActionGroup, "volume_up");
relm4::new_stateless_action!(pub VolumeDownAction, PlaybackActionGroup, "volume_down");
relm4::new_stateless_action!(pub FullMuteVolumeAction, PlaybackActionGroup, "volume_mute");
relm4::new_stateless_action!(pub PositionForwardAction, PlaybackActionGroup, "position_forward");
relm4::new_stateless_action!(pub PositionBackwardAction, PlaybackActionGroup, "position_backward");
relm4::new_stateless_action!(pub ShuffleAction, PlaybackActionGroup, "shuffle");
relm4::new_stateless_action!(pub NextLineAction, PlaybackActionGroup, "next_lyrics_line");
relm4::new_stateless_action!(pub PreviousLineAction, PlaybackActionGroup, "previous_lyrics_line");
relm4::new_action_group!(pub ShortcutsViewActionGroup, "shortcuts_view_action_group");
relm4::new_stateless_action!(pub ShortcutsAction, ShortcutsViewActionGroup, "shortcuts");

relm4::new_action_group!(pub UIActionGroup, "ui_action_group");
relm4::new_stateless_action!(pub OpenPrimaryMenuAction, UIActionGroup, "open_primary_menu");
relm4::new_stateless_action!(pub ChangeStackChildAction, UIActionGroup, "change_stack_child");
relm4::new_stateless_action!(pub FindAction, UIActionGroup, "find_action");
relm4::new_stateless_action!(pub CopyAction, UIActionGroup, "copy_action");
relm4::new_stateless_action!(pub EscAction, UIActionGroup, "esc_action");

pub struct ShortcutsView;

#[relm4::component(pub)]
impl SimpleComponent for ShortcutsView {
    type Init = ();
    type Input = ();
    type Output = AppMsg;

    view! {
        #[name(dialog)]
        adw::ShortcutsDialog {
            add = adw::ShortcutsSection::new(Some(&fl!("general"))) {
                add = adw::ShortcutsItem::from_action(&fl!( "open-folder-picker"), "main_menu_action_group.open_request"),
                add = adw::ShortcutsItem::from_action(&fl!("open-file-picker"), "main_menu_action_group.open_song"),
                add = adw::ShortcutsItem::from_action(&fl!("quit"), "main_menu_action_group.quit"),
                add = adw::ShortcutsItem::from_action(&fl!("open-current-directory"), "main_menu_action_group.open_directory"),
                add = adw::ShortcutsItem::from_action("Preferences", "main_menu_action_group.preferences_dialog"),
            },

            add = adw::ShortcutsSection::new(Some(&fl!("playlist"))) {
                add = adw::ShortcutsItem::from_action(&fl!("clear-playlist"), "main_menu_action_group.clear_playlist"),
                add = adw::ShortcutsItem::from_action(&fl!("reload-library"), "main_menu_action_group.reload_library"),
                add = adw::ShortcutsItem::from_action(&fl!("find-songs"), "ui_action_group.find_action"),
            },

            add = adw::ShortcutsSection::new(Some(&fl!("ui"))) {
                add = adw::ShortcutsItem::from_action(&fl!("switch-tabs"), "ui_action_group.change_stack_child"),
                add = adw::ShortcutsItem::from_action(&fl!("open-primary-menu"), "ui_action_group.open_primary_menu"),
            },

            add = adw::ShortcutsSection::new(Some(&fl!("lyrics"))) {
                add = adw::ShortcutsItem::from_action(&fl!("copy-line-lyrics"), "ui_action_group.copy_action"),
                add = adw::ShortcutsItem::from_action(&fl!("move-next-line"), "playback_action_group.next_lyrics_line"),
                add = adw::ShortcutsItem::from_action(&fl!("move-previous-line"), "playback_action_group.previous_lyrics_line"),
            },

            add = adw::ShortcutsSection::new(Some(&fl!("playback"))) {
                add = adw::ShortcutsItem::from_action(&fl!("toggle-play-pause"), "playback_action_group.play_pause"),
                add = adw::ShortcutsItem::from_action(&fl!("play-prev-track"), "playback_action_group.previous_song"),
                add = adw::ShortcutsItem::from_action(&fl!("play-next-track"), "playback_action_group.next_song"),
                add = adw::ShortcutsItem::from_action(&fl!("toggle-shuffle"), "playback_action_group.shuffle"),
                add = adw::ShortcutsItem::from_action(&fl!("increase-volume"), "playback_action_group.volume_up"),
                add = adw::ShortcutsItem::from_action(&fl!("decrease-volume"), "playback_action_group.volume_down"),
                add = adw::ShortcutsItem::from_action(&fl!("mute-sound"), "playback_action_group.volume_mute"),
                add = adw::ShortcutsItem::from_action(&fl!("seek-forward"), "playback_action_group.position_forward"),
                add = adw::ShortcutsItem::from_action(&fl!("seek-backward"), "playback_action_group.position_backward"),
            },
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        _sender: relm4::ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let app = relm4::main_adw_application();
        app.set_accelerators_for_action::<EscAction>(&["Escape"]);
        app.set_accelerators_for_action::<ShortcutsAction>(&["<primary>question"]);
        app.set_accelerators_for_action::<FindAction>(&["<primary>F"]);
        app.set_accelerators_for_action::<ChangeStackChildAction>(&["<primary>Tab"]);
        app.set_accelerators_for_action::<PlayPauseAction>(&["<primary>P"]);
        app.set_accelerators_for_action::<PreviousSongAction>(&["<primary>B"]);
        app.set_accelerators_for_action::<NextSongAction>(&["<primary>N"]);
        app.set_accelerators_for_action::<VolumeUpAction>(&["<primary>Up"]);
        app.set_accelerators_for_action::<VolumeDownAction>(&["<primary>Down"]);
        app.set_accelerators_for_action::<CopyAction>(&["<primary>C"]);
        app.set_accelerators_for_action::<PositionForwardAction>(&["<primary>Right"]);
        app.set_accelerators_for_action::<PositionBackwardAction>(&["<primary>Left"]);
        app.set_accelerators_for_action::<FullMuteVolumeAction>(&["<primary>M"]);
        app.set_accelerators_for_action::<ShuffleAction>(&["<primary>H"]);
        app.set_accelerators_for_action::<OpenPrimaryMenuAction>(&["F10"]);
        app.set_accelerators_for_action::<NextLineAction>(&["<primary>J"]);
        app.set_accelerators_for_action::<PreviousLineAction>(&["<primary>U"]);

        let model = Self {};

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }
}
