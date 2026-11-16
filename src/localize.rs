use i18n_embed::{
    DefaultLocalizer, LanguageLoader, Localizer,
    fluent::{FluentLanguageLoader, fluent_language_loader},
    unic_langid::LanguageIdentifier,
};
use rust_embed::RustEmbed;
use std::sync::LazyLock;

#[derive(RustEmbed)]
#[folder = "i18n/"]
pub struct Localizations;

pub static LANGUAGE_LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader: FluentLanguageLoader = fluent_language_loader!();
    loader
        .load_fallback_language(&Localizations)
        .expect("Failed to load fallback language");
    loader
});

pub fn localizer() -> Box<dyn Localizer> {
    Box::from(DefaultLocalizer::new(&*LANGUAGE_LOADER, &Localizations))
}

pub fn localize() -> LanguageIdentifier {
    let localizer = localizer();
    let requested = i18n_embed::DesktopLanguageRequester::requested_languages();
    if let Err(e) = localizer.select(&requested) {
        log::error!("failed to load language: {:?}", e);
    }
    LANGUAGE_LOADER.current_language()
}

pub fn set_locale(locale: &str) {
    let localizer = localizer();
    let lang = locale.parse().expect("invalid locale");
    if let Err(e) = localizer.select(&[lang]) {
        log::error!("failed to switch language: {:?}", e);
    }
}

pub const LOCALE_NAMES: [(&str, &str); 2] = [("en", "English"), ("ru", "Русский")];

pub fn all_locales() -> Vec<String> {
    LANGUAGE_LOADER
        .available_languages(&Localizations)
        .unwrap_or_default()
        .into_iter()
        .map(|locale| locale.to_string())
        .collect()
}

#[macro_export]
macro_rules! fl {
    ($message_id:literal) => {{
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id)
    }};
    ($message_id:literal, $attribute_id:literal) => {{
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id, $attribute_id)
    }};
    ($message_id:literal, $attribute_id:literal, $($key:ident = $value:expr),*) => {{
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id, $attribute_id, $($key = $value),*)
    }};
    ($message_id:literal, $($key:ident = $value:expr),*) => {{
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id, $($key = $value),*)
    }};
}
