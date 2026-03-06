use crate::ferris::SillyIcon;
use crate::utils::{danger_button, page_title, sub_title, sub_title_sized, tr};
use crate::{App, DeleteSomething, JavaMsg, JavaRam, Message, SettingsPage};
use iced::widget::{button, center, column, markdown, pick_list, row, scrollable, slider, stack};
use iced::{Element, Fill, Theme};
use rust_i18n::t;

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
        rust_i18n::available_locales!()
            .iter()
            .map(|code| Locale {
                code: code.to_string(),
                name: locale_display_name(code).to_string(),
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
            SettingsPage::Java => self.view_mod_menu_java(),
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
                page_title(t!("navbar.settings")),
                sub_title_sized(t!("settings_menu.themes"), 18.0),
                // THEMER
                pick_list(
                    self.all_themes(),
                    Some(self.settings.resolve_theme(&self.custom_themes)),
                    Message::ThemeSwitch
                )
                .placeholder(t!("settings_menu.theme_picker")),
                button(tr("settings_menu.import_theme"))
                    .on_press(Message::ImportTheme),
                // I'm feeling Rust(y)
                sub_title_sized(t!("settings_menu.rustacean"), 18.0),
                pick_list(
                    SillyIcon::all(),
                    Some(self.settings.theming.icon),
                    Message::IconSwitch
                )
                .placeholder(t!("settings_menu.rustacean_picker")),
                // Locale
                sub_title_sized(t!("settings_menu.locale"), 18.0),
                pick_list(Locale::all(), current_locale, |l| Message::LocaleSwitch(
                    l.code
                )),
                // Danger zone
                sub_title_sized(t!("settings_menu.danger_zone"), 18.0),
                button(tr("settings_menu.reset_settings"))
                    .style(danger_button(6.0))
                    .on_press(Message::DeleteStuff(DeleteSomething::Settings)),
                button(tr("settings_menu.delete_account_data"))
                    .style(danger_button(6.0))
                    .on_press(Message::DeleteStuff(DeleteSomething::AccountData)),
            ]
            .padding(10)
            .spacing(10),
        )
        .into()
    }

    fn view_mod_menu_java(&self) -> Element<'_, Message> {
        let min = self.settings.java.min_mb;
        let max = self.settings.java.max_mb;

        let (limits, step) = (512..=16384, 512u32);

        let content = scrollable(
            column![
                page_title(t!("settings_menu.java")),
                sub_title_sized(t!("settings_menu.ram_limits"), 18.0),
                column![
                    sub_title(t!("settings_menu.min_ram", value = min)),
                    slider(limits.clone(), min, |v| Message::Java(JavaMsg::MemChange(
                        v,
                        JavaRam::Min
                    )))
                    .step(step),
                ]
                .padding(8)
                .spacing(4),
                column![
                    sub_title(t!("settings_menu.max_ram", value = max)),
                    slider(limits.clone(), max, |v| Message::Java(JavaMsg::MemChange(
                        v,
                        JavaRam::Max
                    )))
                    .step(step),
                ]
                .padding(8)
                .spacing(4),
                button(tr("settings_menu.choose_java")).on_press(Message::JavaPopupOpen),
            ]
            .padding(10)
            .spacing(10),
        );

        let mut stacked = stack![content].height(Fill);

        if self.java_popup.open {
            stacked = stacked.push(center(self.view_java_manager()));
        }

        stacked.into()
    }

    fn view_about(&self) -> Element<'_, Message> {
        scrollable(markdown::view(&self.readme_markdown, self.theme()).map(Message::LinkClicked))
            .into()
    }

    fn view_mod_menu_sidebar(&self) -> Element<'_, Message> {
        // this sidebar will essentially just be a navigation row for the settings, including theming, jvm, etc

        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    &t!("settings_menu.general"),
                    crate::icons::settings(),
                    Message::SettingsPageSwitch(SettingsPage::Theming)
                ),
                self.create_sidebar_button(
                    &t!("settings_menu.java"),
                    crate::icons::coffee(),
                    Message::SettingsPageSwitch(SettingsPage::Java)
                ),
                self.create_sidebar_button(
                    &t!("settings_menu.about"),
                    crate::icons::info(),
                    Message::SettingsPageSwitch(SettingsPage::About)
                ),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }
}
