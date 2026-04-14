use relm4::actions::AccelsPlus;
use relm4::{ComponentParts, SimpleComponent, adw};

use crate::app::AppMsg;

relm4::new_action_group!(pub ShortcutsViewActionGroup, "shortcuts_view_action_group");
relm4::new_stateless_action!(pub ShortcutsAction, ShortcutsViewActionGroup, "shortcuts");

relm4::new_action_group!(pub UIActionGroup, "ui_action_group");
relm4::new_stateless_action!(pub ChangeStackChildAction, UIActionGroup, "change_stack_child");
relm4::new_stateless_action!(pub ToggleSidebarAction, UIActionGroup, "toggle_sidebar");

relm4::new_stateless_action!(pub FindAction, UIActionGroup, "find_action");
relm4::new_stateless_action!(pub CopyAction, UIActionGroup, "copy_action");

pub struct ShortcutsView;

#[relm4::component(pub)]
impl SimpleComponent for ShortcutsView {
    type Init = ();
    type Input = ();
    type Output = AppMsg;

    view! {
        #[name(dialog)]
        adw::ShortcutsDialog {
            add = adw::ShortcutsSection::new(Some("General")) {
                add = adw::ShortcutsItem::from_action("Open folder picker", "main_menu_action_group.open_request"),
                add = adw::ShortcutsItem::from_action("Open file picker", "main_menu_action_group.open_song"),
                add = adw::ShortcutsItem::from_action("Quit", "main_menu_action_group.quit"),
            },

            add = adw::ShortcutsSection::new(Some("Playlist")) {
                add = adw::ShortcutsItem::from_action("Clear playlist", "main_menu_action_group.clear_playlist"),
                add = adw::ShortcutsItem::from_action("Reload library", "main_menu_action_group.reload_library"),
                add = adw::ShortcutsItem::from_action("Find songs", "ui_action_group.find_action"),
            },

            add = adw::ShortcutsSection::new(Some("UI")) {
                add = adw::ShortcutsItem::from_action("Switch tabs on sidebar", "ui_action_group.change_stack_child"),
                add = adw::ShortcutsItem::from_action("Toggle sidebar", "ui_action_group.toggle_sidebar"),
            },

            add = adw::ShortcutsSection::new(Some("Lyrics")) {
                add = adw::ShortcutsItem::from_action("Copy line of lyrics", "ui_action_group.copy_action"),
            },
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        _sender: relm4::ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let app = relm4::main_adw_application();
        app.set_accelerators_for_action::<ShortcutsAction>(&["<primary>question"]);
        app.set_accelerators_for_action::<FindAction>(&["<primary>F"]);
        app.set_accelerators_for_action::<ChangeStackChildAction>(&["<primary>Tab"]);
        app.set_accelerators_for_action::<ToggleSidebarAction>(&["F9"]);
        app.set_accelerators_for_action::<CopyAction>(&["<primary>C"]);

        let model = Self {};

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }
}
