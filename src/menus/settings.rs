use crate::themes::SillyIcon;
use crate::types::OpenThis;
use crate::utils::{
    FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SECTION_HEADER_SIZE,
};
use crate::{
    App, Message, fl,
    handlers::settings::{DeleteSomething, SettingsMsg, SettingsPage},
};
use i18n_embed::LanguageLoader;
use iced::widget::{
    Space, button, column, combo_box, container, iced, pick_list, rich_text, row, scrollable, span,
    text,
};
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
                text(fl!("settings-themes")).size(SECTION_HEADER_SIZE),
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
                .spacing(FORM_SPACING),
                text(fl!("settings-mascot")).size(SECTION_HEADER_SIZE),
                pick_list(Some(self.settings.theming.icon), SillyIcon::all(), |i| {
                    i.to_string()
                })
                .on_select(|i| Message::SettingMsg(SettingsMsg::IconSwitch(i)))
                .placeholder(fl!("settings-mascot-picker")),
                // Locale
                text(fl!("settings-language")).size(SECTION_HEADER_SIZE),
                pick_list(current_locale, Locale::all(), |l| l.to_string())
                    .on_select(|l: Locale| Message::SettingMsg(SettingsMsg::LocaleSwitch(l.code))),
                text(fl!("settings-logging")).size(SECTION_HEADER_SIZE),
                match self.fonts.as_ref() {
                    Some(f) => Element::from(combo_box(
                        f,
                        &fl!("settings-logging-picker"),
                        self.settings.logging_family(),
                        |fam| { Message::SettingMsg(SettingsMsg::ChangeLoggingFont(fam)) }
                    )),
                    None => text(fl!("loading")).into(),
                },
                // Danger zone
                text(fl!("settings-danger")).size(SECTION_HEADER_SIZE),
                // wrap this in a container so its more visible
                container(
                    column![
                        button(text(fl!("settings-reset")))
                            .style(button::danger)
                            .on_press(Message::SettingMsg(SettingsMsg::DeleteThings(
                                DeleteSomething::SettingsRequest
                            )))
                            .width(250),
                        button(text(fl!("settings-reset-accounts")))
                            .style(button::danger)
                            .on_press(Message::SettingMsg(SettingsMsg::DeleteThings(
                                DeleteSomething::AccountDataRequest
                            )))
                            .width(250),
                    ]
                    .spacing(FORM_SPACING)
                    .padding(PAGE_PADDING)
                )
                .style(container::bordered_box),
            ]
            .padding(PAGE_PADDING)
            .spacing(PAGE_SPACING),
        )
        .into()
    }

    fn view_about(&self) -> Element<'_, Message> {
        let ver = env!("CARGO_PKG_VERSION");

        column![
            text(format!("RustyLauncher {ver}")).size(PAGE_TITLE_SIZE),
            iced(32.0),
            rich_text![
                span(fl!("settings-about-git")).link("https://codeberg.org/herakl/RustyLauncher")
            ]
            .on_link_click(|l| Message::OpenThat(OpenThis::Link(l))),
            button(text(fl!("settings-about-logs"))).on_press(Message::OpenThat(OpenThis::Path(
                self.data_path.join("rusty_logs")
            ))),
            Space::new().height(Fill),
            text(fl!("watermelon")).font(Font::MONOSPACE).size(8.0)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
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
            .spacing(FORM_SPACING)
            .into(),
        )
    }
}
