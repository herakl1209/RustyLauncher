// settings menu handler, to not scatter it around main.rs

use crate::{
    App, Menu, Message,
    settings::{AccountStore, Settings},
    themes::{self, SillyIcon},
};
use iced::{Task, Theme};
use iced_toaster::success_toast;
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};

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
    ImportThemeFinal(Option<Theme>),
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
                let data_path = self.data_path.clone();
                return Task::perform(async move { themes::import_theme(&data_path).await }, |r| {
                    Message::SettingMsg(SettingsMsg::ImportThemeFinal(r))
                });
            }
            SettingsMsg::ImportThemeFinal(r) => match r {
                Some(t) => {
                    self.settings.theming.theme = t.to_string();
                    self.custom_themes.push(t);
                }
                None => {}
            },
            SettingsMsg::DeleteThings(stuff) => match stuff {
                DeleteSomething::SettingsRequest => {
                    return Task::perform(
                        async {
                            AsyncMessageDialog::new()
                                .set_level(MessageLevel::Warning)
                                .set_description(t!("dialogs.settings_reset_confirm"))
                                .set_title("RustyLauncher")
                                .set_buttons(MessageButtons::YesNo)
                                .show()
                                .await
                        },
                        |r| match r {
                            MessageDialogResult::Yes => Message::SettingMsg(
                                SettingsMsg::DeleteThings(DeleteSomething::Settings),
                            ),
                            _ => Message::Dummy,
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
                            AsyncMessageDialog::new()
                                .set_level(MessageLevel::Warning)
                                .set_description(t!("dialogs.account_data_reset_confirm"))
                                .set_title("RustyLauncher")
                                .set_buttons(MessageButtons::YesNo)
                                .show()
                                .await
                        },
                        |r| match r {
                            MessageDialogResult::Yes => Message::SettingMsg(
                                SettingsMsg::DeleteThings(DeleteSomething::AccountData),
                            ),
                            _ => Message::Dummy,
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
