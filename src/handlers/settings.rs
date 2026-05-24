// settings menu handler, to not scatter it around main.rs

use crate::{
    App, Menu, Message, fl, localize,
    settings::{AccountStore, Settings},
    themes::{self, SillyIcon},
};
use iced::{
    Task, Theme,
    font::{Error, Family},
    widget::combo_box,
};
use iced_toaster::success_toast;
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};

#[derive(Debug, Clone, PartialEq)]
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
    Import(Theme),
    ImportError(String),
    DeleteThings(DeleteSomething),
    PageSwitch(SettingsPage),
    SystemMode(iced::theme::Mode),
    FontsLoaded(Result<Vec<Family>, Error>),
    ChangeLoggingFont(Family),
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
                localize::set_locale(&locale);
                self.settings.locale = locale;
            }
            SettingsMsg::ImportTheme => {
                let data_path = self.data_path.clone();
                return Task::perform(async move { themes::import_theme(&data_path).await }, |r| {
                    match r {
                        Ok(theme) => Message::SettingMsg(SettingsMsg::Import(theme)),
                        Err(e) => Message::SettingMsg(SettingsMsg::ImportError(e.to_string())),
                    }
                });
            }
            SettingsMsg::Import(theme) => {
                self.settings.theming.theme = theme.to_string();
                self.themes.push(theme);
            }
            SettingsMsg::ImportError(e) => self.startup_errors.push(("themes".to_string(), e)),
            SettingsMsg::DeleteThings(stuff) => match stuff {
                DeleteSomething::SettingsRequest => {
                    return Task::perform(
                        async {
                            AsyncMessageDialog::new()
                                .set_level(MessageLevel::Warning)
                                .set_description(fl!("dialogs-setting-reset-confirm"))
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
                        .push(success_toast!(fl!("dialogs-setting-reset")));
                }
                DeleteSomething::AccountDataRequest => {
                    return Task::perform(
                        async {
                            AsyncMessageDialog::new()
                                .set_level(MessageLevel::Warning)
                                .set_description(fl!("dialogs-account-reset-confirm"))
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
                        .push(success_toast!(fl!("dialogs-account-reset")));
                }
            },
            SettingsMsg::PageSwitch(page) => self.menu = Menu::Settings { page },
            SettingsMsg::SystemMode(mode) => {
                let theme = match mode {
                    iced::theme::Mode::Dark => Theme::Dark,
                    iced::theme::Mode::Light => Theme::Light,
                    iced::theme::Mode::None => return Task::none(),
                };

                let dark = theme.palette().is_dark;
                let current_dark = self.current_theme().palette().is_dark;

                if dark && !current_dark || !dark && current_dark {
                    self.settings.theming.theme = theme.to_string();
                }

                self.system_theme = Some(theme);
            }
            SettingsMsg::FontsLoaded(fonts) => match fonts {
                Ok(families) => self.fonts = Some(combo_box::State::new(families)),
                Err(e) => spdlog::error!("failed to load all available system fonts: {:?}", e),
            },
            SettingsMsg::ChangeLoggingFont(family) => match family {
                Family::Name(s) => self.settings.set_logging_font(Some(s.to_owned())),
                _ => {}
            },
        }
        Task::none()
    }
}
