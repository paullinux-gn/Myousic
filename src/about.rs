// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use i18n_embed_fl::fl;
use relm4::gtk::License;
use relm4::{ComponentParts, SimpleComponent, adw};

use crate::i18n::I18N;

pub struct About;

#[relm4::component(pub)]
impl SimpleComponent for About {
    type Init = ();
    type Input = ();
    type Output = ();

    view! {
        #[name(dialog)]
        adw::AboutDialog {
            set_application_name: &fl!(I18N, "title"),
            set_application_icon: "Vinyl",
            set_developer_name: "Mikhail Kostin",
            set_version: env!("CARGO_PKG_VERSION"),
            set_website: "https://codeberg.org/M23Snezhok/Vinyl",
            set_issue_url: "https://codeberg.org/M23Snezhok/Vinyl/issues",

            set_developers: &["Mikhail Kostin <m23snezhok@protonmail.com>"],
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
