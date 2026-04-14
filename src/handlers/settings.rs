// settings menu handler, to not scatter it around main.rs

use crate::{
    App, Menu, Message,
    settings::{AccountStore, Settings},
    themes::{self, SillyIcon},
};
use iced::{Task, Theme};
use iced_toaster::success_toast;
use native_dialog::{DialogBuilder, MessageLevel};

#[derive(Debug, Clone, Copy)]
pub(crate) enum SettingsPage {
    Theming,
    About,
}

#[derive(Debug, Clone)]
pub(crate) enum SettingsMsg {
    ThemeSwitch(Theme),
    IconSwitch(SillyIcon),
    LocaleSwitch(String),
    ImportTheme,
    DeleteThings(DeleteSomething),
    PageSwitch(SettingsPage),
    SystemMode(iced::theme::Mode),
}

#[derive(Debug, Clone)]
pub(crate) enum DeleteSomething {
    AccountDataRequest,
    SettingsRequest,
    AccountData,
    Settings,
}

impl App {
    pub(crate) fn settings_msg_handler(&mut self, msg: SettingsMsg) -> Task<Message> {
        match msg {
            SettingsMsg::ThemeSwitch(theme) => self.settings.theming.theme = theme.to_string(),
            SettingsMsg::IconSwitch(icon) => self.settings.theming.icon = icon,
            SettingsMsg::LocaleSwitch(locale) => {
                self.settings.locale = locale.clone();
                rust_i18n::set_locale(&locale);
            }
            SettingsMsg::ImportTheme => {
                if let Some(theme) = themes::import_theme(&self.data_path) {
                    self.settings.theming.theme = theme.to_string();
                    self.custom_themes.push(theme);
                }
            }
            SettingsMsg::DeleteThings(stuff) => match stuff {
                DeleteSomething::SettingsRequest => {
                    return Task::perform(
                        async {
                            DialogBuilder::message()
                                .set_level(MessageLevel::Warning)
                                .set_text(t!("dialogs.settings_reset_confirm"))
                                .set_title("RustyLauncher")
                                .confirm()
                                .show()
                        },
                        |r| match r {
                            Ok(resp) => {
                                if resp {
                                    Message::SettingMsg(SettingsMsg::DeleteThings(
                                        DeleteSomething::Settings,
                                    ))
                                } else {
                                    Message::Dummy
                                }
                            }
                            Err(e) => {
                                tracing::debug!(?e, "failed to spawn native dialog");
                                Message::Dummy
                            }
                        },
                    );
                }
                DeleteSomething::Settings => {
                    self.settings = Settings::default();
                    self.toaster
                        .push(success_toast!(t!("dialogs.settings_reset_success")));
                }
                DeleteSomething::AccountDataRequest => {
                    return Task::perform(
                        async {
                            DialogBuilder::message()
                                .set_level(MessageLevel::Warning)
                                .set_text(t!("dialogs.account_data_reset_confirm"))
                                .set_title("RustyLauncher")
                                .confirm()
                                .show()
                        },
                        |r| match r {
                            Ok(resp) => {
                                if resp {
                                    Message::SettingMsg(SettingsMsg::DeleteThings(
                                        DeleteSomething::AccountData,
                                    ))
                                } else {
                                    Message::Dummy
                                }
                            }
                            Err(e) => {
                                tracing::debug!(?e, "failed to spawn native dialog");
                                Message::Dummy
                            }
                        },
                    );
                }
                DeleteSomething::AccountData => {
                    self.account_store = AccountStore::default();
                    self.toaster
                        .push(success_toast!(t!("dialogs.account_data_reset_success")));
                }
            },
            SettingsMsg::PageSwitch(page) => self.menu = Menu::Settings { page },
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
