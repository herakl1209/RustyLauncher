mod account;
mod ferris;
mod jarva;
mod menus;
mod misc;
mod ping;
mod settings;
mod instances;

use crate::account::{ResponseType, SKIN_LIST, Skin, ely_oauth, generate_offline_account};
use crate::ferris::SillyIcon;
use crate::jarva::{JavaInstall, find_javas_by_version};
use crate::settings::{AccountStore, Settings};
use crate::misc::utilities::{themed_container};
use crate::misc::java_manager::JavaManager;
use iced::time;
use iced::widget::{Space, button, checkbox, column, container, row, text, text_input};
use iced::{Element, Fill, Subscription, Task, Theme};
use iced_aw::helpers::card;
use iced_toasts::{Toast, ToastContainer, ToastId, ToastLevel, toast, toast_container};
use std::cell::RefCell;
use std::collections::{HashMap, BTreeMap};
use std::path::PathBuf;
use std::usize;
use native_dialog::{MessageLevel, DialogBuilder};

const RELEASE_NAME: &str = "Rogue Rustacean"; 

// best function ever
pub(crate) fn crash(message: &str) -> ! {
    let _ = DialogBuilder::message()
        .set_level(MessageLevel::Error)
        .set_title("RustyLauncher")
        .set_text(&message)
        .alert()
        .show();
    std::process::exit(1);
}

fn main() -> iced::Result {
    env_logger::init();
    dotenvy::dotenv().ok();

    // handle ENCRYPTION_KEY
    if std::env::var("ENCRYPTION_KEY").unwrap_or_default().is_empty() {
        crash("ENCRYPTION_KEY variable is empty.\nContact the developers.")
    }

    // handle directories
    let data_dir = match dirs::data_dir() {
        Some(d) => d.join("RustyLauncher"),
        None => crash("Could not determine your system data directory."),
    };

    for path in [&data_dir, &data_dir.join("instances")] {
        if let Err(e) = std::fs::create_dir_all(path) {
            crash(&format!("Failed to create directory:\n{}\n\nError: {}", path.display(), e));
        }
    }

   let data_dir_arc = std::sync::Arc::new(data_dir);
    iced::application(move || App::new((*data_dir_arc).clone()), App::update, App::view)
        .title("RustyLauncher")
        .theme(App::theme)
        .subscription(App::subscription)
        .run()
}

pub(crate) struct App<'a> {
    menu: Menu,
    data_path: PathBuf,
    real_settings: Settings,
    cached_timestamps: RefCell<HashMap<u64, String>>,
    cached_javas: BTreeMap<u32, JavaInstall>,
    offline_popup: OfflinePopup,
    java_popup: JavaManager,
    account_store: AccountStore,
    toasts: ToastContainer<'a, Message>,
    toast_count: usize,
}

impl Drop for App<'_> {
    fn drop(&mut self) {
        // we save on mutation, but just in case, save on exit...
        self.real_settings.save(&self.data_path);
        self.account_store.save(&self.data_path);
        println!("Goodbye!");
    }
}

#[derive(Debug, Clone)]
pub(crate) enum OfflinePopupMessage {
    Open,
    Username(String),
    Skin(String),
    Slim(bool),
    Close(bool),
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    MenuSwitch(MenuInstances),
    ThemeSwitch(Theme),
    ElyByStart,
    ElyByEnd(ResponseType),
    IconSwitch(SillyIcon),
    SettingsPageSwitch(SettingsPage),
    JavaMemChange(u32, JavaRam),
    JavaFix,
    JavaPopupOpen,
    Dummy,
    UpdateAllSkins,
    SkinUpdated(String, Skin),
    OfflinePopup(OfflinePopupMessage),
    DismissToast(ToastId),
    LinkClicked(String)
}

#[derive(Debug, Clone, Copy)]
enum MenuInstances {
    Instance,
    Settings,
    Accounts,
}

enum Menu {
    SettingsMenu { page: SettingsPage },
    InstanceMenu,
    AccountMenu,
}

#[derive(Default)]
struct OfflinePopup {
    open: bool,
    username: String,
    skin: String,
    slim: bool,
    message: String,
}

impl OfflinePopup {
    fn check_errors(&mut self, username: &str, skin: &str) -> bool {
        self.message = "".to_string();

        if username.trim().is_empty() {
            self.message.push_str("\nUsername cannot be empty!");
            return true;
        } else if username.len() < 3 {
            self.message
                .push_str("\nUsername cannot be shorter than 3 characters!");
            return true;
        } else if username.len() > 16 {
            self.message
                .push_str("\nUsername cannot be longer than 16 characters!");
            return true;
        } else if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
            self.message
                .push_str("\nUsername can only contain letters, numbers, and underscores!");
            return true;
        }

        if skin.is_empty() {
            self.message.push_str("\nPlease select a skin!");
            return true;
        }

        false
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum SettingsPage {
    Theming,
    Java,
    About
}

#[derive(Debug, Clone, Copy)]
enum JavaRam {
    Min,
    Max,
}

impl App<'_> {
    fn new(data_dir: PathBuf) -> Self {
        // create settings
        let settings = Settings::load(&data_dir.as_path());
        let account_store = AccountStore::load(&data_dir.as_path());

        Self {
            menu: Menu::InstanceMenu,
            data_path: data_dir,
            real_settings: settings,
            cached_timestamps: RefCell::new(HashMap::new()),
            cached_javas: find_javas_by_version(),
            offline_popup: OfflinePopup::default(),
            java_popup: JavaManager::default(),
            account_store: account_store,
            toasts: toast_container(Message::DismissToast),
            toast_count: 0,
        }
    }

    fn push_toast(&mut self, t: Toast<Message>) {
        if self.toast_count < 5 {
            self.toast_count += 1;
            self.toasts.push(t);
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(std::time::Duration::from_secs(300)).map(|_| Message::UpdateAllSkins)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Menu switch
            Message::MenuSwitch(instances) => {
                self.switch_menu(instances);
                Task::none()
            }
            Message::ThemeSwitch(theme) => {
                self.real_settings.theming.theme = theme.to_string();
                Task::none()
            }
            Message::ElyByStart => {
                Task::perform(async { ely_oauth() }, |result| Message::ElyByEnd(result))
            }
            Message::ElyByEnd(response) => {
                match response {
                    ResponseType::Success(account) => {
                        self.account_store.accounts.push(account.clone());
                        self.account_store.active_account = account.uuid.clone().into();

                        self.account_store.save(&self.data_path);
                        self.push_toast(
                            toast("Successfully added account!").title("Account manager").level(ToastLevel::Success)
                        )
                    }
                    ResponseType::OAuthFailed => self.push_toast(
                        toast("Failed to add account; OAuth failure").title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::PingFailed => self.push_toast(
                        toast("Failed to add account; Ely.by fails to respond. Check your internet connection and try again.").title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::EnvyFailure(err) => self.push_toast(
                        toast(format!("Failed to add account; Env variable failure: {err}. Please contact the developers to resolve this issue.").as_str()).title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::InfoFetchFail => self.push_toast(
                        toast("Failed to add account; Failed to fetch user info from OAuth").title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::TokenFailure => self.push_toast(
                        toast("Failed to add account; Exchange auth key for access key failed.").title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::EdgeCaseFailure => self.push_toast(
                        toast("Failed to add account; An internal error has occured. Please contact the developers to resolve this issue.").title("Account manager").level(ToastLevel::Error)
                    )
                };
                Task::none()
            }
            Message::IconSwitch(icon) => {
                self.real_settings.theming.icon = icon;
                Task::none()
            }
            Message::SettingsPageSwitch(switcheroo) => {
                self.menu = Menu::SettingsMenu { page: switcheroo };
                Task::none()
            }
            Message::JavaMemChange(mb, min_or_max) => {
                match min_or_max {
                    JavaRam::Min => {
                        if mb > self.real_settings.java.max_mb {
                            self.push_toast(
                                toast("Cannot go higher than maximum MB!")
                                    .title("Java settings")
                                    .level(ToastLevel::Warning),
                            )
                        } else {
                            self.real_settings.java.min_mb = mb;
                            self.real_settings.save(&self.data_path);
                        }
                    }
                    JavaRam::Max => {
                        if mb < self.real_settings.java.min_mb {
                            self.push_toast(
                                toast("Cannot go lower than minimum MB!")
                                    .title("Java settings")
                                    .level(ToastLevel::Warning),
                            )
                        } else {
                            self.real_settings.java.max_mb = mb;
                            self.real_settings.save(&self.data_path);
                        }
                    }
                }
                Task::none()
            }
            Message::JavaFix => {
                self.real_settings.java.advanced = !self.real_settings.java.advanced;
                self.real_settings.fix_jvm_ram();
                self.real_settings.save(&self.data_path);
                Task::none()
            },
            Message::JavaPopupOpen => {
                self.cached_javas = find_javas_by_version();
                self.java_popup.open = !self.java_popup.open;
                Task::none()
            }
            Message::Dummy => Task::none(),
            Message::UpdateAllSkins => {
                // Clone account data before async
                let accounts: Vec<_> = self
                    .account_store
                    .accounts
                    .iter()
                    .filter(|acc| !acc.offline)
                    .map(|acc| (acc.uuid.clone(), acc.username.clone()))
                    .collect();

                // Spawn tasks for each account
                let tasks: Vec<_> = accounts
                    .into_iter()
                    .map(|(uuid, username)| {
                        Task::perform(
                            async move {
                                let mut skin = Skin::default();
                                let result = skin.update(&username);

                                log::debug!("Skin update for {}: {:?}", username, result);

                                (uuid, skin)
                            },
                            |(uuid, skin)| Message::SkinUpdated(uuid, skin),
                        )
                    })
                    .collect();

                Task::batch(tasks)
            }
            Message::SkinUpdated(uuid, skin) => {
                // Find the account and update its skin
                if let Some(account) = self
                    .account_store
                    .accounts
                    .iter_mut()
                    .find(|acc| acc.uuid == uuid)
                {
                    account.skin = skin;
                    log::debug!("Updated skin for account: {}", account.username);
                }
                Task::none()
            }
            Message::OfflinePopup(msg) => {
                match msg {
                    OfflinePopupMessage::Open => self.offline_popup.open = true,
                    OfflinePopupMessage::Slim(thing) => self.offline_popup.slim = thing,
                    OfflinePopupMessage::Skin(skin) => self.offline_popup.skin = skin,
                    OfflinePopupMessage::Username(nick) => self.offline_popup.username = nick,
                    OfflinePopupMessage::Close(thing) => {
                        if !thing {
                            // user pressed Cancel
                            self.offline_popup = OfflinePopup::default();
                            return Task::none();
                        }

                        let skin = self.offline_popup.skin.clone();
                        let username = self.offline_popup.username.clone();
                        let slim = self.offline_popup.slim;

                        // checkeroo...

                        let has_errors = self.offline_popup.check_errors(&username, &skin);

                        if !has_errors {
                            self.offline_popup.open = false;

                            let generated_account =
                                generate_offline_account(&username, &skin.to_lowercase(), slim);

                            self.account_store.accounts.push(generated_account.clone());
                            self.account_store.active_account =
                                generated_account.uuid.clone().into();

                            self.account_store.save(&self.data_path);

                            self.push_toast(
                                toast("Successfully added offline account!")
                                    .title("Account manager")
                                    .level(ToastLevel::Success),
                            );

                            // reset values back to their defaults
                            self.offline_popup = OfflinePopup::default();
                        };
                    }
                }
                Task::none()
            }
            Message::DismissToast(id) => {
                self.toasts.dismiss(id);
                self.toast_count = self.toast_count.saturating_sub(1);
                Task::none()
            },
            Message::LinkClicked(uri) => {
                match open::that(uri) {
                    Ok(_) => {},
                    Err(err) => log::error!("Failed to open link {:?}", err)
                };
                Task::none()
            }
        }
    }

    fn switch_menu(&mut self, target: MenuInstances) {
        // another match...
        match target {
            MenuInstances::Instance => self.menu = Menu::InstanceMenu,
            MenuInstances::Settings => {
                self.menu = Menu::SettingsMenu {
                    page: SettingsPage::Theming,
                }
            }
            MenuInstances::Accounts => self.menu = Menu::AccountMenu,
        }
    }

    // MAIN

    fn view(&self) -> Element<'_, Message> {
        let nav = container(
            row![
                button("Profiles").on_press(Message::MenuSwitch(MenuInstances::Instance)),
                button("Settings").on_press(Message::MenuSwitch(MenuInstances::Settings)),
                Space::new().width(Fill),
                button("Accounts").on_press(Message::MenuSwitch(MenuInstances::Accounts))
            ]
            .spacing(10)
            .padding(10),
        )
        .width(Fill)
        .style(themed_container(0.8, false));

        let content = match &self.menu {
            Menu::InstanceMenu => self.view_instance_menu(),
            Menu::SettingsMenu { page } => self.view_mod_menu(*page),
            Menu::AccountMenu => self.view_account_menu(),
        };

        let main = column!(nav, content).height(Fill);
        self.toasts.view(main)
    }

    fn view_offline_popup(&self) -> Element<'_, Message> {
        let skin = self.offline_popup.skin.to_string();

        let skin_buttons = row(SKIN_LIST
            .iter()
            .map(|name| {
                button(*name)
                    .on_press(Message::OfflinePopup(OfflinePopupMessage::Skin(
                        name.to_string(),
                    )))
                    .into()
            })
            .collect::<Vec<Element<Message>>>())
        .spacing(3);

        card(
            text("Create an offline account"),
            column![
                row![
                    text("Username"),
                    text_input("Enter your username here...", &self.offline_popup.username)
                        .on_input(|s| Message::OfflinePopup(OfflinePopupMessage::Username(s)))
                ]
                .spacing(10),
                text(format!("Skin: {skin}")),
                skin_buttons,
                row![
                    text("Slim"),
                    checkbox(self.offline_popup.slim)
                        .on_toggle(|s| Message::OfflinePopup(OfflinePopupMessage::Slim(s)))
                ]
                .spacing(5),
                row![
                    button("OK").on_press(Message::OfflinePopup(OfflinePopupMessage::Close(true))),
                    button("Cancel")
                        .on_press(Message::OfflinePopup(OfflinePopupMessage::Close(false))),
                    text(&self.offline_popup.message)
                ]
                .spacing(5)
            ]
            .spacing(10),
        )
        .width(550)
        .into()
    }

    fn theme(&self) -> Theme {
        self.real_settings.resolve_theme()
    }
}