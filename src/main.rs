mod account;
mod ferris;
mod icons;
mod instances;
mod io;
mod jarva;
mod menus;
mod misc;
mod moyang;
mod ping;
mod settings;
mod utils;

use crate::account::{
    CodeResponseType, ElyResponseType, SKIN_LIST, Skin, generate_offline_account,
};
use crate::ferris::SillyIcon;
use crate::instances::{InstanceMetadata, Loader, create_instance, initialize_required_dirs};
use crate::io::match_load_response;
use crate::jarva::{JavaInstall, find_javas_by_version};
use crate::misc::java_manager::JavaManager;
use crate::moyang::{VersionManifest, VersionType};
use crate::settings::{AccountStore, Settings};
use crate::utils::{themed_button, themed_container};
use iced::time;
use iced::widget::{Space, button, checkbox, column, container, row, svg, text, text_input};
use iced::{Element, Fill, Subscription, Task, Theme, clipboard};
use iced_aw::helpers::card;
use iced_toasts::{ToastContainer, ToastId, ToastLevel, toast, toast_container};
use native_dialog::{DialogBuilder, MessageLevel};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::usize;
use tracing_appender::rolling;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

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
    // handle directories
    let data_dir = match dirs::data_dir() {
        Some(d) => d.join("RustyLauncher"),
        None => crash("Could not determine your system data directory."),
    };

    match initialize_required_dirs(&data_dir) {
        Ok(_) => {}
        Err(e) => crash(&format!("Failed to create directory: {e}")),
    }

    let log_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("RustyLauncher=debug"));
    let file_appender = rolling::daily(data_dir.join("rusty_logs"), "rustylauncher.log");

    tracing_subscriber::registry()
        .with(log_filter)
        .with(fmt::layer())
        .with(fmt::layer().with_writer(file_appender))
        .init();

    let data_dir_arc = Arc::new(data_dir);
    iced::application(
        move || App::new((*data_dir_arc).clone()),
        App::update,
        App::view,
    )
    .title("RustyLauncher")
    .theme(App::theme)
    .subscription(App::subscription)
    .run()
}

pub(crate) struct App<'a> {
    menu: Menu,
    data_path: PathBuf,
    settings: Settings,
    cached_timestamps: RefCell<HashMap<u64, String>>,
    cached_javas: BTreeMap<u32, JavaInstall>,
    cached_vm: Option<VersionManifest>,
    offline_popup: OfflinePopup,
    ely_popup: ElyPopup,
    instance_popup: InstanceCreationPopup,
    java_popup: JavaManager,
    account_store: AccountStore,
    toasts: ToastContainer<'a, Message>,
    toast_count: usize,
    startup_errors: Vec<String>,
}

impl Drop for App<'_> {
    fn drop(&mut self) {
        // we save on mutation, but just in case, save on exit...
        // also, since the app is closing toasts are most likely gonna be invisible. So we print instead
        match self.account_store.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => tracing::error!("Failed to save accounts on exit, error: {:?}", e),
        }

        match self.settings.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => tracing::error!("Failed to save settings on exit, error: {:?}", e),
        }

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
pub(crate) enum ElyMessage {
    PollEnd(ElyResponseType),
    CodeStart,
    CodeEnd(CodeResponseType),
}

#[derive(Debug, Clone)]
pub(crate) enum ElyPopupMessage {
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) enum InstancePopupMessage {
    Open,
    ManifestsLoaded(Result<VersionManifest, String>),
    NameChange(String),
    LoaderChange(Loader),
    VersionChange(String),
    VersionTypeChange(VersionType),
    Refresh,
    Create,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) enum JavaMsg {
    MemChange(u32, JavaRam),
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    MenuSwitch(MenuInstances),
    ThemeSwitch(Theme),
    Ely(ElyMessage),
    ElyPopup(ElyPopupMessage),
    InstancePopup(InstancePopupMessage),
    IconSwitch(SillyIcon),
    SettingsPageSwitch(SettingsPage),
    JavaPopupOpen,
    Java(JavaMsg),
    Dummy,
    UpdateAllSkins,
    SkinUpdated(String, Skin),
    OfflinePopup(OfflinePopupMessage),
    DismissToast(ToastId),
    LinkClicked(String),
    ClipboardCopy(String),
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

struct InstanceCreationPopup {
    open: bool,
    name: String,
    meta: InstanceMetadata,
    ver_type: VersionType,
    errors: String,
}

impl InstanceCreationPopup {
    fn new() -> Self {
        Self {
            open: false,
            name: "My profile".to_string(),
            meta: InstanceMetadata::default(),
            ver_type: VersionType::Release,
            errors: String::new(),
        }
    }
}

impl OfflinePopup {
    fn check_errors(&mut self, username: &str, skin: &str) -> bool {
        self.message = String::new();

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

#[derive(Default)]
struct ElyPopup {
    open: bool,
    user_code: String,
    cancel: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum SettingsPage {
    Theming,
    Java,
    About,
}

#[derive(Debug, Clone, Copy)]
enum JavaRam {
    Min,
    Max,
}

impl App<'_> {
    fn new(data_dir: PathBuf) -> Self {
        // create settings
        let (settings, settings_load_response) = Settings::load(&data_dir.as_path());
        let (account_store, account_load_response) = AccountStore::load(&data_dir.as_path());

        let mut errors = Vec::new();

        if let Some(err) = match_load_response(settings_load_response, "settings.toml") {
            errors.push(err);
        }

        if let Some(account_err) = match_load_response(account_load_response, "accounts.json") {
            errors.push(account_err);
        }

        Self {
            menu: Menu::InstanceMenu,
            data_path: data_dir,
            settings: settings,
            cached_timestamps: RefCell::new(HashMap::new()),
            cached_javas: find_javas_by_version(),
            cached_vm: None,
            offline_popup: OfflinePopup::default(),
            ely_popup: ElyPopup::default(),
            instance_popup: InstanceCreationPopup::new(),
            java_popup: JavaManager::default(),
            account_store: account_store,
            toasts: toast_container(Message::DismissToast),
            toast_count: 0,
            startup_errors: errors,
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(std::time::Duration::from_secs(300)).map(|_| Message::UpdateAllSkins)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // Clean startup errors...
        if !self.startup_errors.is_empty() {
            for err in self.startup_errors.drain(..) {
                self.toasts
                    .push(toast(&err).title("RustyLauncher").level(ToastLevel::Error));
                // we're using self.toasts.push, because we need to 100% show all errors no matter what
            }
        }

        match message {
            // Menu switch
            Message::MenuSwitch(instances) => {
                self.switch_menu(instances);
                Task::none()
            }
            Message::ThemeSwitch(theme) => {
                self.settings.theming.theme = theme.to_string();
                Task::none()
            }
            Message::ElyPopup(msg) => match msg {
                ElyPopupMessage::Cancel => {
                    self.ely_popup.cancel.store(true, Ordering::Relaxed);
                    self.ely_popup.open = false;
                    self.ely_popup.user_code = String::new();
                    Task::none()
                }
            },
            Message::Ely(msg) => match msg {
                ElyMessage::CodeStart => {
                    Task::perform(async { account::ely_code_fetch() }, |result| {
                        Message::Ely(ElyMessage::CodeEnd(
                            result.unwrap_or(CodeResponseType::CodeFail),
                        ))
                    })
                }
                ElyMessage::CodeEnd(response) => match response {
                    CodeResponseType::Success(json) => {
                        let device_code = json["device_code"].as_str().unwrap_or("").to_string();
                        let user_code = json["user_code"]
                            .as_str()
                            .unwrap_or("an error has occured...")
                            .to_string();

                        // open popup
                        self.ely_popup.open = true;
                        self.offline_popup = OfflinePopup::default();
                        self.ely_popup.user_code = user_code;
                        self.ely_popup.cancel.store(false, Ordering::Relaxed);

                        let cancel = self.ely_popup.cancel.clone();

                        Task::perform(
                            async move { account::ely_oauth(&device_code, cancel) },
                            |result| Message::Ely(ElyMessage::PollEnd(result)),
                        )
                    }
                    CodeResponseType::CodeFail => {
                        self.toasts.push(
                            toast("Ely.by OAuth failed: Failed to fetch device code")
                                .level(ToastLevel::Error)
                                .title("Account manager"),
                        );
                        Task::none()
                    }
                    CodeResponseType::PingFail => {
                        self.toasts.push(
                            toast("Ely.by OAuth failed: Failed to reach Ely.by; check your internet connection")
                                .level(ToastLevel::Error)
                                .title("Account Manager")
                        );
                        Task::none()
                    }
                },
                ElyMessage::PollEnd(response) => match response {
                    ElyResponseType::Success(client) => {
                        self.account_store.accounts.push(client.clone());
                        self.account_store.active_account = client.uuid.clone().into();
                        self.try_save_accounts();

                        self.ely_popup.open = false;

                        self.push_toast(
                            toast("Successfully added Ely.by account!")
                                .level(ToastLevel::Success)
                                .title("Account manager"),
                        );
                        Task::none()
                    }
                    ElyResponseType::ExchangeFail => {
                        self.toasts.push(
                            toast("Failed to add Ely.by account; Key exchange failed. If your internet connection is stable, contact the developers to fix this.").level(ToastLevel::Error).title("Account manager")
                        );
                        Task::none()
                    }
                    ElyResponseType::InfoFail => {
                        self.toasts.push(
                            toast("Failed to add Ely.by account; Failed to fetch account info. If your internet connection is stable, contact the developers to fix this issue").level(ToastLevel::Error).title("Account manager")
                        );
                        Task::none()
                    }
                    ElyResponseType::InternalFail(err) => {
                        self.toasts.push(
                            toast(&format!("Failed to add Ely.by account; Internal error: {err}. Contact the developers to fix this issue.")).level(ToastLevel::Error).title("Account manager")
                        );
                        Task::none()
                    }
                    ElyResponseType::Cancel => {
                        self.push_toast(
                            toast("Ely.by login cancelled.")
                                .level(ToastLevel::Info)
                                .title("Account manager"),
                        );
                        Task::none()
                    }
                },
            },
            Message::InstancePopup(msg) => match msg {
                InstancePopupMessage::Open => {
                    self.instance_popup.open = true;
                    if self.cached_vm.is_some() {
                        return Task::none();
                    }

                    Task::perform(
                        async { moyang::fetch_version_manifest().map_err(|e| e.to_string()) },
                        |r| Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(r)),
                    )
                }
                InstancePopupMessage::Refresh => {
                    // explicit refresh message requested by user

                    self.cached_vm = None;

                    Task::perform(
                        async { moyang::fetch_version_manifest().map_err(|e| e.to_string()) },
                        |r| Message::InstancePopup(InstancePopupMessage::ManifestsLoaded(r)),
                    )
                }
                InstancePopupMessage::VersionChange(ver) => {
                    self.instance_popup.meta.version = ver.clone();
                    self.instance_popup.name = ver;
                    Task::none()
                }
                InstancePopupMessage::ManifestsLoaded(result) => {
                    match result {
                        Ok(m) => {
                            if self.instance_popup.meta.version.is_empty() {
                                self.instance_popup.meta.version = m.latest.release.clone();
                                self.instance_popup.name = m.latest.release.clone();
                            }
                            self.cached_vm = Some(m);
                        }
                        Err(e) => self.toasts.push(
                            toast(&format!("Failed to fetch minecraft versions, error: {e}"))
                                .level(ToastLevel::Error)
                                .title("Profile manager"),
                        ),
                    }
                    Task::none()
                }
                InstancePopupMessage::NameChange(name) => {
                    self.instance_popup.name = name;

                    Task::none()
                }
                InstancePopupMessage::LoaderChange(modloader) => {
                    self.instance_popup.meta.loader = modloader;
                    Task::none()
                }
                InstancePopupMessage::VersionTypeChange(ver_type) => {
                    self.instance_popup.ver_type = ver_type;
                    Task::none()
                }
                InstancePopupMessage::Create => {
                    // Check errors
                    let mut errors = Vec::new();

                    if self.instance_popup.name.trim().is_empty() {
                        errors.push("Profile name cannot be empty!");
                    }

                    if self.instance_popup.name.len() > 255 {
                        errors.push("Profile name cannot have more than 255 characters!")
                    }

                    if self.instance_popup.name.chars().any(|c| {
                        matches!(
                            c,
                            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0'
                        )
                    }) {
                        errors.push("Profile name contains characters not allowed by the OS!");
                    }

                    #[cfg(target_os = "windows")]
                    {
                        const RESERVED: &[&str] = &[
                            "CON", "PRN", "AUX", "NUL", "COM0", "COM1", "COM2", "COM3", "COM4",
                            "COM5", "COM6", "COM7", "COM8", "COM9", "LPT0", "LPT1", "LPT2", "LPT3",
                            "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "CONIN$", "CONOUT$",
                        ];

                        if RESERVED
                            .iter()
                            .any(|r| self.instance_popup.name.eq_ignore_ascii_case(r))
                        {
                            errors.push("Sorry, Windows blocks your profile name.")
                        };
                    }

                    self.instance_popup.errors = errors.join("\n");

                    if !self.instance_popup.errors.is_empty() {
                        // Do Nothing
                        return Task::none();
                    }
                    // Create the instance
                    match create_instance(
                        &self.data_path.join("instances"),
                        self.instance_popup.meta.clone(),
                        &self.instance_popup.name,
                    ) {
                        Ok(_) => self.push_toast(
                            toast("Successfully created profile!")
                                .title("Profile manager")
                                .level(ToastLevel::Success),
                        ),
                        Err(e) => self.toasts.push(
                            toast(&format!("Failed to create profile; Error: {e}"))
                                .title("Profile manager")
                                .level(ToastLevel::Error),
                        ),
                    }

                    self.instance_popup = InstanceCreationPopup::new();

                    Task::none()
                }
                InstancePopupMessage::Cancel => {
                    self.instance_popup = InstanceCreationPopup::new();
                    Task::none()
                }
            },
            Message::IconSwitch(icon) => {
                self.settings.theming.icon = icon;
                Task::none()
            }
            Message::SettingsPageSwitch(switcheroo) => {
                self.menu = Menu::SettingsMenu { page: switcheroo };
                Task::none()
            }
            Message::Java(msg) => match msg {
                JavaMsg::MemChange(new, value) => {
                    match value {
                        JavaRam::Min => {
                            self.settings.java.min_mb = new.clamp(512, self.settings.java.max_mb)
                        }
                        JavaRam::Max => {
                            self.settings.java.max_mb = new.clamp(self.settings.java.min_mb, 16384)
                        }
                    }
                    Task::none()
                }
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

                                tracing::debug!("Skin update for {}: {:?}", username, result);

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
                    tracing::debug!("Updated skin for account: {}", account.username);
                }
                Task::none()
            }
            Message::OfflinePopup(msg) => {
                match msg {
                    OfflinePopupMessage::Open => {
                        self.offline_popup.open = true;

                        if self.ely_popup.open {
                            self.ely_popup.open = false;
                            self.ely_popup.cancel.store(true, Ordering::Relaxed);
                            self.ely_popup.user_code = String::new();
                        }
                    }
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

                            self.try_save_accounts();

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
            }
            Message::LinkClicked(uri) => {
                match open::that(uri) {
                    Ok(_) => {}
                    Err(err) => tracing::error!("Failed to open link {:?}", err),
                };
                Task::none()
            }
            Message::ClipboardCopy(text) => clipboard::write(text),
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
                button(
                    row![
                        svg::Svg::new(self.theme_svg(crate::icons::INSTANCES))
                            .width(16)
                            .height(16),
                        text("Instances")
                    ]
                    .spacing(5)
                    .align_y(iced::Center)
                )
                .on_press(Message::MenuSwitch(MenuInstances::Instance))
                .style(themed_button(false, 6.0)),
                button(
                    row![
                        svg::Svg::new(self.theme_svg(crate::icons::SETTINGS))
                            .width(16)
                            .height(16),
                        text("Settings")
                    ]
                    .spacing(5)
                    .align_y(iced::Center)
                )
                .on_press(Message::MenuSwitch(MenuInstances::Settings))
                .style(themed_button(false, 6.0)),
                Space::new().width(Fill),
                button(
                    row![
                        svg::Svg::new(self.theme_svg(crate::icons::USER))
                            .width(16)
                            .height(16),
                        text("Accounts")
                    ]
                    .spacing(5)
                    .align_y(iced::Center)
                )
                .on_press(Message::MenuSwitch(MenuInstances::Accounts))
                .style(themed_button(false, 6.0)),
            ]
            .spacing(10)
            .padding(10),
        )
        .width(Fill)
        .style(themed_container(false, 0.0));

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
        self.settings.resolve_theme()
    }
}
