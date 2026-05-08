// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::LazyLock;

use i18n_embed::{
    DesktopLanguageRequester, I18nAssets,
    fluent::{FluentLanguageLoader, fluent_language_loader},
    unic_langid::LanguageIdentifier,
};
use rust_embed::RustEmbed;

use crate::i18n;

pub static LANGUAGE_LOADER: LazyLock<FluentLanguageLoader> =
    LazyLock::new(|| loader(fluent_language_loader!(), &Localizations, None));

pub fn loader(
    loader: FluentLanguageLoader,
    assets: &dyn I18nAssets,
    languages: Option<Vec<LanguageIdentifier>>,
) -> FluentLanguageLoader {
    let requested_languages =
        languages.unwrap_or_else(DesktopLanguageRequester::requested_languages);
    i18n_embed::select(&loader, assets, &requested_languages)
        .expect("Failed to select localization");
    loader
}

pub(crate) static I18N: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    i18n::loader(
        fluent_language_loader!(),
        &Localizations,
        cfg!(test).then(|| vec!["en".parse().unwrap()]),
    )
});

#[derive(RustEmbed)]
#[folder = "i18n"]
pub struct Localizations;
