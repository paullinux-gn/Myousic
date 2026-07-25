// SPDX-FileCopyrightText: 2026 Mikhail Kostin
//
// SPDX-License-Identifier: GPL-3.0-or-later

use fluent_templates::{LanguageIdentifier, langid};
use std::sync::LazyLock;

fluent_templates::static_loader! {
    pub static I18N = {
        locales: "i18n/",
        fallback_language: "en",
    };
}

pub static LOCALE: LazyLock<LanguageIdentifier> = LazyLock::new(|| {
    let current_locale: LanguageIdentifier = sys_locale::get_locale()
        .unwrap_or_else(|| String::from("en"))
        .as_str()
        .parse()
        .unwrap_or_else(|_| langid!("en"));
    current_locale
});

// Borrowed from:
// https://codeberg.org/grinka/transition/src/commit/2056dd8bdcf022cbb7efa5ae789f5861f0856a90/src/i18n.rs#L23-L51
#[macro_export]
/// WARNING: This macro doesn't do compile time checks
///
/// Usage:
///     fl!("msg-id")
///     fl!("msg-id", "key" = value)
///     fl!("msg-id", "key1" = value, "key2" = value2, ...)
macro_rules! fl {
    ($message_id:literal) => {{
        use fluent_templates::Loader;

        (*$crate::i18n::I18N).lookup(&(*$crate::i18n::LOCALE), $message_id)
    }};

    // Deref operator ( '*' ) forces LazyLock (I18N & LOCALE) to unlock
    ($message_id:literal, $($key:literal = $value:expr),*) => {{
        use fluent_templates::Loader;

        (*$crate::i18n::I18N).lookup_with_args(
            &(*$crate::i18n::LOCALE),
            $message_id,
            &{
                let mut map = std::collections::HashMap::new();
                $( map.insert($key.into(), $value.into()); )*
                map
            }
        )
    }};
}
