// settings menu handler, to not scatter it around main.rs

use crate::{
    App, Menu, Message,
    error::DialogError,
    fl, localize,
    settings::{AccountStore, Settings},
    themes::{self, SillyIcon, ThemeError},
};
use iced::{
    Task, Theme,
    font::{self, Family},
    widget::combo_box,
};
use iced_toaster::success_toast;
use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SettingsPage {
    General,
    Appearance,
    About,
}

#[derive(Debug, Clone)]
pub(crate) enum SettingsMsg {
    ThemeSwitch(Theme),
    IconSwitch(SillyIcon),
    LocaleSwitch(String),
    ImportTheme,
    ImportThemeResult(Result<Theme, Arc<ThemeError>>),
    DeleteThings(DeleteSomething),
    PageSwitch(SettingsPage),
    LinkDialogToggle(bool),
    FontsLoaded(Result<Vec<Family>, font::Error>),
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
            SettingsMsg::ThemeSwitch(theme) => self.settings.theme = theme.to_string(),
            SettingsMsg::IconSwitch(icon) => self.settings.icon = icon,
            SettingsMsg::LocaleSwitch(locale) => {
                localize::set_locale(&locale);
                self.settings.locale = locale;
            }
            SettingsMsg::ImportTheme => {
                let data_path = self.data_path.clone();

                return Task::perform(
                    async move { themes::import_theme(&data_path).await.map_err(Arc::new) },
                    |r| Message::SettingMsg(SettingsMsg::ImportThemeResult(r)),
                );
            }
            SettingsMsg::ImportThemeResult(Ok(theme)) => {
                self.settings.theme = theme.to_string();
                self.themes.push(theme);
            }
            SettingsMsg::ImportThemeResult(Err(e)) => {
                self.dialog_errors.push(DialogError::Theme(e));
            }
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
            SettingsMsg::LinkDialogToggle(t) => self.settings.no_link_dialog = t,
            SettingsMsg::PageSwitch(page) => self.menu = Menu::Settings { page },
            SettingsMsg::FontsLoaded(r) => match r {
                Ok(fonts) => self.fonts = Some(combo_box::State::new(fonts)),
                Err(e) => spdlog::error!("unable to load all system fonts: {:?}", e),
            },
            SettingsMsg::ChangeLoggingFont(family) => {
                if let Family::Name(s) = family {
                    self.settings.set_logging_font(Some(s.to_owned()));
                }
            }
        }
        Task::none()
    }
}
