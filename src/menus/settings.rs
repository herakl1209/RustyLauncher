use crate::themes::SillyIcon;
use crate::types::OpenThis;
use crate::utils::ui_utils;
use crate::{
    App, Message, fl,
    handlers::settings::{DeleteSomething, SettingsMsg, SettingsPage},
};
use i18n_embed::LanguageLoader;
use iced::widget::{Space, button, column, pick_list, rich_text, row, scrollable, span, text};
use iced::{Element, Fill, Font, Theme};

// this is purely for UI so it stays here

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locale {
    pub code: String,
    pub name: String,
}

impl std::fmt::Display for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl Locale {
    pub fn all() -> Vec<Locale> {
        crate::localize::LANGUAGE_LOADER
            .available_languages(&crate::localize::Localizations)
            .unwrap_or_default()
            .into_iter()
            .map(|lang| Locale {
                code: lang.to_string(),
                name: locale_display_name(&lang.to_string()).to_string(),
            })
            .collect()
    }
}

fn locale_display_name(code: &str) -> &str {
    match code {
        "en" => "English",
        "ru" => "Русский",
        _ => code,
    }
}

impl App {
    pub(crate) fn view_mod_menu(&self, page: SettingsPage) -> Element<'_, Message> {
        // sidebar

        let el = match page {
            SettingsPage::Theming => self.view_mod_menu_theming(),
            SettingsPage::About => self.view_about(),
        };
        row!(self.view_mod_menu_sidebar(), el).height(Fill).into()
    }

    pub(crate) fn view_mod_menu_theming(&self) -> Element<'_, Message> {
        let current_locale = Locale::all()
            .into_iter()
            .find(|l| l.code == self.settings.locale);

        scrollable(
            column![
                // START
                ui_utils::sub_title_sized(fl!("settings-themes"), 18.0),
                // THEMER
                row![
                    pick_list(
                        Some(self.settings.resolve_theme(
                            &self.custom_themes,
                            self.system_theme.as_ref().unwrap_or(&Theme::Light)
                        )),
                        self.all_themes(),
                        |t| t.to_string()
                    )
                    .on_select(|t| Message::SettingMsg(SettingsMsg::ThemeSwitch(t)))
                    .placeholder(fl!("settings-theme-picker")),
                    button(text(fl!("settings-theme-import")))
                        .on_press(Message::SettingMsg(SettingsMsg::ImportTheme))
                ]
                .spacing(8),
                ui_utils::sub_title_sized(fl!("settings-mascot"), 18.0),
                // Yes, this should just have no title, because I can't find one for it. The user finds out themselves.
                pick_list(Some(self.settings.theming.icon), SillyIcon::all(), |i| {
                    i.to_string()
                })
                .on_select(|i| Message::SettingMsg(SettingsMsg::IconSwitch(i)))
                .placeholder(fl!("settings-mascot-picker")),
                // Locale
                ui_utils::sub_title_sized(fl!("settings-language"), 18.0),
                pick_list(current_locale, Locale::all(), |l| l.to_string())
                    .on_select(|l: Locale| Message::SettingMsg(SettingsMsg::LocaleSwitch(l.code))),
                // Danger zone
                ui_utils::sub_title_sized(fl!("settings-danger"), 18.0),
                button(text(fl!("settings-reset")))
                    .style(button::danger)
                    .on_press(Message::SettingMsg(SettingsMsg::DeleteThings(
                        DeleteSomething::SettingsRequest
                    ))),
                button(text(fl!("settings-reset-accounts")))
                    .style(button::danger)
                    .on_press(Message::SettingMsg(SettingsMsg::DeleteThings(
                        DeleteSomething::AccountDataRequest
                    ))),
            ]
            .padding(10)
            .spacing(10),
        )
        .into()
    }

    fn view_about(&self) -> Element<'_, Message> {
        let ver = env!("CARGO_PKG_VERSION");

        column![
            ui_utils::page_title(format!("RustyLauncher {ver}")),
            ui_utils::sub_title(fl!("settings-about-heading")),
            rich_text![
                span(fl!("settings-about-git")).link("https://codeberg.org/herakl/RustyLauncher")
            ]
            .on_link_click(|l| Message::OpenThat(OpenThis::Link(l))),
            button(text(fl!("settings-about-logs"))).on_press(Message::OpenThat(OpenThis::Path(
                self.data_path.join("rusty_logs")
            ))),
            text(fl!("settings-about-iced", version = "0.15")),
            Space::new().height(Fill),
            text(fl!("watermelon")).font(Font::MONOSPACE).size(8.0)
        ]
        .spacing(10)
        .padding(10)
        .into()
    }

    fn view_mod_menu_sidebar(&self) -> Element<'_, Message> {
        // this sidebar will essentially just be a navigation row for the settings, including theming, jvm, etc

        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    fl!("settings-general"),
                    crate::icons::settings(),
                    Message::SettingMsg(SettingsMsg::PageSwitch(SettingsPage::Theming))
                ),
                self.create_sidebar_button(
                    fl!("settings-about"),
                    crate::icons::info(),
                    Message::SettingMsg(SettingsMsg::PageSwitch(SettingsPage::About))
                ),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
    }
}
