// settings menu handler, to not scatter it around main.rs

use crate::{
    App, Menu,
    error::DialogError,
    fl, localize,
    modrinth::{ModrinthIconCache, ModrinthIconCacheError},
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
    PageSwitch(SettingsPage),
    LinkDialogToggle(bool),
    FontsLoaded(Result<Vec<Family>, font::Error>),
    ChangeLoggingFont(Family),
    Delete(DeleteSomething),
}

#[derive(Debug, Clone)]
pub(crate) enum DeleteSomething {
    AccountData,
    Settings,
    ModrinthCache,
    AccountDataCallback(MessageDialogResult),
    SettingsCallback(MessageDialogResult),
    ModrinthCacheCallback(MessageDialogResult),
    ModrinthCacheDeleteOperationCallback(Result<(), Arc<ModrinthIconCacheError>>),
}

impl App {
    pub(crate) fn settings_msg_handler(&mut self, msg: SettingsMsg) -> Task<SettingsMsg> {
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
                    SettingsMsg::ImportThemeResult,
                );
            }
            SettingsMsg::ImportThemeResult(Ok(theme)) => {
                self.settings.theme = theme.to_string();
                self.themes.push(theme);
            }
            SettingsMsg::ImportThemeResult(Err(e)) => {
                self.dialog_errors.push(DialogError::Theme(e));
            }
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
            SettingsMsg::Delete(dmsg) => match dmsg {
                DeleteSomething::Settings => {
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
                        |r| SettingsMsg::Delete(DeleteSomething::SettingsCallback(r)),
                    );
                }
                DeleteSomething::SettingsCallback(MessageDialogResult::Yes) => {
                    let locale = self.settings.locale.clone();

                    self.settings = Settings::default();
                    self.settings.locale = locale;

                    self.toaster
                        .push(success_toast!(fl!("dialogs-setting-reset")));
                }
                DeleteSomething::SettingsCallback(_) => {
                    spdlog::info!("user declined settings reset dialog");
                }
                DeleteSomething::AccountData => {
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
                        |r| SettingsMsg::Delete(DeleteSomething::AccountDataCallback(r)),
                    );
                }
                DeleteSomething::AccountDataCallback(MessageDialogResult::Yes) => {
                    self.account_store = AccountStore::default();
                    self.toaster
                        .push(success_toast!(fl!("dialogs-account-reset")));
                }
                DeleteSomething::AccountDataCallback(_) => {
                    spdlog::info!("user declined account data reset dialog");
                }
                DeleteSomething::ModrinthCache => {
                    return Task::perform(
                        async {
                            AsyncMessageDialog::new()
                                .set_level(MessageLevel::Warning)
                                .set_description(fl!("dialogs-modrinth-cache-clear-confirm"))
                                .set_title("RustyLauncher")
                                .set_buttons(MessageButtons::YesNo)
                                .show()
                                .await
                        },
                        |r| SettingsMsg::Delete(DeleteSomething::ModrinthCacheCallback(r)),
                    );
                }
                DeleteSomething::ModrinthCacheCallback(MessageDialogResult::Yes) => {
                    self.modrinth_cache_clear_dialog = true;

                    let cache_dir = self.data_path.join("cache/modrinth");
                    return Task::perform(
                        async move {
                            ModrinthIconCache::evict_all(&cache_dir)
                                .await
                                .map_err(Arc::new)
                        },
                        |r| {
                            SettingsMsg::Delete(
                                DeleteSomething::ModrinthCacheDeleteOperationCallback(r),
                            )
                        },
                    );
                }
                DeleteSomething::ModrinthCacheCallback(_) => {
                    spdlog::info!("user declined modrinth cache wipe dialog");
                }
                DeleteSomething::ModrinthCacheDeleteOperationCallback(result) => {
                    self.modrinth_cache_clear_dialog = false;

                    match result {
                        Ok(_) => {
                            self.modrinth_icon_cache.0.clear();
                            self.toaster
                                .push(success_toast!(fl!("dialogs-modrinth-cache-clear")));
                        }
                        Err(e) => {
                            let cache_dir = self.data_path.join("cache/modrinth");

                            if !cache_dir.exists() {
                                self.modrinth_icon_cache.0.clear();
                            }

                            self.dialog_errors
                                .push(DialogError::ModrinthIconCacheClear(e));
                        }
                    }
                }
            },
        }
        Task::none()
    }
}
