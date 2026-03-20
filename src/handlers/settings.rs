// settings menu handler, to not scatter it around main.rs

use crate::{
    App, Message,
    settings::{AccountStore, Settings},
    themes,
    types::{DeleteSomething, Menu, SettingsMsg},
};
use iced::{Task, Theme};
use iced_toaster::success_toast;
use native_dialog::{DialogBuilder, MessageLevel};

impl App {
    pub(crate) fn settings_msg_handler(&mut self, msg: SettingsMsg) -> Task<Message> {
        match msg {
            SettingsMsg::ThemeSwitch(theme) => self.settings.theming.theme = theme.to_string(),
            SettingsMsg::IconSwitch(icon) => self.settings.theming.icon = icon,
            SettingsMsg::LocaleSwitch(locale) => {
                self.settings.locale = locale.clone();
                rust_i18n::set_locale(&locale);
            }
            SettingsMsg::ButterSwitch(toggle) => self.settings.buttery_smooth = toggle,
            SettingsMsg::ImportTheme => {
                if let Some(theme) = themes::import_theme(&self.data_path) {
                    self.settings.theming.theme = theme.to_string();
                    self.custom_themes.push(theme);
                }
            }
            SettingsMsg::DeleteThings(stuff) => match stuff {
                DeleteSomething::Settings => {
                    let confirmed = DialogBuilder::message()
                        .set_level(MessageLevel::Warning)
                        .set_text(t!("dialogs.settings_reset_confirm"))
                        .confirm()
                        .show();

                    if let Ok(true) = confirmed {
                        self.settings = Settings::default();
                        self.toaster
                            .push(success_toast!(t!("dialogs.settings_reset_success")));
                    }
                }
                DeleteSomething::AccountData => {
                    let confirmed = DialogBuilder::message()
                        .set_level(MessageLevel::Warning)
                        .set_text(t!("dialogs.account_data_reset_confirm"))
                        .confirm()
                        .show();

                    if let Ok(true) = confirmed {
                        self.account_store = AccountStore::default();
                        self.toaster
                            .push(success_toast!(t!("dialogs.account_data_reset_success")));
                    }
                }
            },
            SettingsMsg::PageSwitch(page) => self.menu = Menu::SettingsMenu { page },
            SettingsMsg::SystemMode(mode) => {
                let theme = match mode {
                    iced::theme::Mode::Dark => Theme::Dark,
                    iced::theme::Mode::Light => Theme::Light,
                    iced::theme::Mode::None => Theme::Light,
                };
                self.system_theme = Some(theme);
            }
        }
        Task::none()
    }
}
