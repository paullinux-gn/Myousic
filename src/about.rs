// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use relm4::gtk::License;
use relm4::{ComponentParts, SimpleComponent, adw};

use crate::fl;

pub struct About;

#[relm4::component(pub)]
impl SimpleComponent for About {
    type Init = ();
    type Input = ();
    type Output = ();

    view! {
        #[name(dialog)]
        adw::AboutDialog {
            set_application_name: &fl!("title"),
            set_application_icon: "Myouzic",
            set_developer_name: "Paullinux",
            set_version: env!("CARGO_PKG_VERSION"),
            set_website: "https://github.com/paullinux-gn/Myouzic",
            set_issue_url: "https://github.com/paullinux-gn/Myouzic/issues",

            set_developers: &["Paullinux https://github.com/paullinux-gn"],
            add_acknowledgement_section: (
                Some("Original Vinyl project"),
                &["Mikhail Kostin https://codeberg.org/M23Snezhok/Vinyl"],
            ),
            set_artists: &["Oleksii Tishchenko <grinka@tuta.io>", "Jakub Steiner", "gnoman"],

            set_copyright: "© 2026 Mikhail Kostin",
            set_license_type: License::Gpl30,
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        _sender: relm4::ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = Self {};

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }
}
