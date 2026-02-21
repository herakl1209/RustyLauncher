mod account;
mod ferris;
mod jarva;
mod ping;
mod settings;
mod menus;

use crate::account::{ely_oauth, generate_offline_account, ResponseType, Skin, SKIN_LIST};
use crate::ferris::{themed_svg, FERRIS, CORRO, SillyIcon};
use crate::jarva::{find_javas_by_version};
use crate::settings::{Settings, AccountStore};
use iced::widget::{
    Space, button, checkbox, column, container, row,
     svg, text, text_input
};
use iced::time;
use iced::{Color, Element, Fill, Task, Theme, Subscription};
use iced_aw::helpers::card;
use iced_toasts::{ToastContainer, ToastId, ToastLevel, toast, toast_container};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

fn main() -> iced::Result {
    env_logger::init();
    iced::application(App::default, App::update, App::view)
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
    offline_popup: OfflinePopup,
    account_store: AccountStore,
    toasts: ToastContainer<'a, Message>,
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
    Dummy,
    UpdateAllSkins,
    SkinUpdated(String, Skin),
    OfflinePopup(OfflinePopupMessage),
    DismissToast(ToastId),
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
        } else if !username
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_')
        {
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
}

#[derive(Debug, Clone, Copy)]
enum JavaRam {
    Min,
    Max,
}

impl App<'_> {
    fn default() -> Self {
        dotenvy::dotenv().ok(); // initialize .env

        // Make a user data directory...
        let data_dir = dirs::data_dir().unwrap();

        let real_path = data_dir.join("RustyLauncher");
        std::fs::create_dir_all(&real_path).unwrap(); // create the directory at the path!

        let instance_path = real_path.join("instances");
        std::fs::create_dir_all(&instance_path).unwrap(); // create the instances directory if it doesn't exist

        // create settings
        let settings = Settings::load(real_path.as_path());
        let account_store = AccountStore::load(real_path.as_path());

        let javas = find_javas_by_version();

        for (version, java) in javas.iter() {
            println!("{}", version);
        }

        Self {
            menu: Menu::InstanceMenu,
            data_path: real_path,
            real_settings: settings,
            cached_timestamps: RefCell::new(HashMap::new()),
            offline_popup: OfflinePopup::default(),
            account_store: account_store,
            toasts: toast_container(Message::DismissToast),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(std::time::Duration::from_secs(300))
            .map(|_| Message::UpdateAllSkins)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Menu switch
            Message::MenuSwitch(instances) => {
                self.switch_menu(instances);
                Task::none()
            }
            Message::ThemeSwitch(theme) => {
                self.real_settings.theme = theme.to_string();
                Task::none()
            }
            Message::ElyByStart => Task::perform(async { ely_oauth() }, |result| {
                Message::ElyByEnd(result)
            }),
            Message::ElyByEnd(response) => {
                match response {
                    ResponseType::Success(account) => {
                        self.account_store.accounts.push(account.clone());
                        self.account_store.active_account = account.uuid.clone().into();

                        self.account_store.save(&self.data_path);
                        self.toasts.push(
                            toast("Successfully added account!").title("Account manager").level(ToastLevel::Success)
                        )
                    }
                    ResponseType::OAuthFailed => self.toasts.push(
                        toast("Failed to add account; OAuth failure").title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::PingFailed => self.toasts.push(
                        toast("Failed to add account; Ely.by fails to respond. Check your internet connection and try again.").title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::EnvyFailure(err) => self.toasts.push(
                        toast(format!("Failed to add account; Env variable failure: {err}. Please contact the developers to resolve this issue.").as_str()).title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::InfoFetchFail => self.toasts.push(
                        toast("Failed to add account; Failed to fetch user info from OAuth").title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::TokenFailure => self.toasts.push(
                        toast("Failed to add account; Exchange auth key for access key failed.").title("Account manager").level(ToastLevel::Error)
                    ),
                    ResponseType::EdgeCaseFailure => self.toasts.push(
                        toast("Failed to add account; An internal error has occured. Please contact the developers to resolve this issue.").title("Account manager").level(ToastLevel::Error)
                    )
                };
                Task::none()
            }
            Message::IconSwitch(icon) => {
                self.real_settings.icon = icon;
                Task::none()
            }
            Message::SettingsPageSwitch(switcheroo) => {
                self.menu = Menu::SettingsMenu { page: switcheroo };
                Task::none()
            }
            Message::JavaMemChange(mb, min_or_max) => {
                match min_or_max {
                    JavaRam::Min => {
                        if mb > self.real_settings.java_max_mb {
                            self.toasts.push(
                                toast("Cannot go higher than maximum MB!").title("Java settings").level(ToastLevel::Warning)
                            )
                        } else {
                            self.real_settings.java_min_mb = mb;
                            self.real_settings.save(&self.data_path);
                        }
                    }
                    JavaRam::Max => {
                        if mb < self.real_settings.java_min_mb {
                            self.toasts.push(
                                toast("Cannot go lower than minimum MB!").title("Java settings").level(ToastLevel::Warning)
                            )
                        } else {
                            self.real_settings.java_max_mb = mb;
                            self.real_settings.save(&self.data_path);
                        }
                    }
                }
                Task::none()
            }
            Message::JavaFix => {
                self.real_settings.java_advanced_controls =
                    !self.real_settings.java_advanced_controls;
                self.real_settings.fix_jvm_ram();
                self.real_settings.save(&self.data_path);
                Task::none()
            }
            Message::Dummy => {
                Task::none()
            }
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
            },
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
                            return Task::none()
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
                            self.account_store.active_account = generated_account.uuid.clone().into();

                            self.account_store.save(&self.data_path);

                            self.toasts.push(
                                toast("Successfully added offline account!").title("Account manager").level(ToastLevel::Success)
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
        .style(|theme: &Theme| {
            let bg = theme.palette().background;
            container::Style {
                background: Some(iced::Background::Color(iced::Color::from_rgb(
                    bg.r * 0.8,
                    bg.g * 0.8,
                    bg.b * 0.8,
                ))),
                ..Default::default()
            }
        });

        let content = match &self.menu {
            Menu::InstanceMenu => self.view_instance_menu(),
            Menu::SettingsMenu { page } => self.view_mod_menu(*page),
            Menu::AccountMenu => self.view_account_menu(),
        };

        let main = column!(nav, content).height(Fill);
        self.toasts.view(main)
    }

    // global sidebar function, accepts an element to put into the container, like a column

    fn view_sidebar<'a>(&self, element: Element<'a, Message>) -> Element<'a, Message> {
        container(element)
            .style(|theme: &Theme| {
                let bg: Color = theme.palette().background;

                container::Style {
                    background: Some(iced::Background::Color(iced::Color::from_rgb(
                        bg.r * 0.8,
                        bg.g * 0.8,
                        bg.b * 0.8,
                    ))),
                    ..Default::default()
                }
            })
            .height(Fill)
            .padding(10)
            .width(150)
            .into()
    }

    fn create_sidebar_button(
        &self,
        human_readable_text: &str,
        message: impl Into<Option<Message>>,
    ) -> Element<'_, Message> {
        button(text(human_readable_text.to_string()).center().width(Fill))
            .width(Fill)
            .on_press_maybe(message.into())
            .into()
    }

    fn view_offline_popup(&self) -> Element<'_, Message> {
        let skin = self.offline_popup.skin.to_string();

        let skin_buttons = row(SKIN_LIST
            .iter()
            .map(|name| {
                button(*name)
                    .on_press(Message::OfflinePopup(OfflinePopupMessage::Skin(name.to_string())))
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

    // MISC

    fn get_silly_icon(&self) -> Element<'_, Message> {
        let palette = self.theme().palette();
        let (chooser, dark) = match self.real_settings.icon {
            SillyIcon::Ferris => (FERRIS, false),
            SillyIcon::Corro => (CORRO, true),
        };

        svg::Svg::new(themed_svg(chooser, palette.primary, dark))
            .width(Fill)
            .height(100)
            .into()
    }

    fn base64_to_image_handle(&self, base64_string: &str) -> Option<iced::widget::image::Handle> {
        use base64::{Engine, engine::general_purpose};

        let bytes = general_purpose::STANDARD.decode(base64_string).ok()?;

        let img = image::load_from_memory(&bytes).ok()?;
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();

        Some(iced::widget::image::Handle::from_rgba(
            width,
            height,
            rgba.into_raw(),
        ))
    }

    fn spacer(&self) -> Element<'_, Message> {
        // literally just a spacer helper, lol
        Space::new().height(Fill).into()
    }

    fn convert_timestamp(&self, timestamp: &u64) -> String {
        if let Some(cached) = self.cached_timestamps.borrow().get(&timestamp) {
            return cached.clone();
        }

        use chrono::{Local, TimeZone};

        let formatted = Local
            .timestamp_opt(*timestamp as i64, 0)
            .single()
            .map(|dt| dt.format("%d-%m-%Y %H:%M:%S").to_string())
            .unwrap_or_else(
                || "Unknown".to_string());

        self.cached_timestamps
            .borrow_mut()
            .insert(*timestamp, formatted.clone());

        formatted
    }

    fn theme(&self) -> Theme {
        self.real_settings.resolve_theme()
    }
}
