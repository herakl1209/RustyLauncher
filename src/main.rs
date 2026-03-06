mod account;
mod ferris;
mod handlers;
mod icons;
mod instances;
mod io;
mod jarva;
mod menus;
mod misc;
mod moyang;
mod ping;
mod settings;
mod themes;
mod utils;

use crate::account::{AccountType, CodeResponseType, OAuthResponseType, Skin};
use crate::ferris::SillyIcon;
use crate::icons::LUCIDE_BYTES;
use crate::instances::{InstanceMetadata, Loader, initialize_required_dirs};
use crate::io::match_load_response;
use crate::jarva::{JavaInstall, find_javas_by_version};
use crate::misc::java_manager::JavaManager;
use crate::moyang::{VersionManifest, VersionType};
use crate::settings::{AccountStore, Settings};
use crate::utils::{themed_button, themed_container, tr};
use iced::time;
use iced::widget::{Space, button, column, container, markdown, row};
use iced::{Element, Fill, Subscription, Task, Theme, clipboard};
use iced_toaster::{ToastId, Toaster, error_toast, success_toast, toaster};
use native_dialog::{DialogBuilder, MessageLevel};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use tracing_appender::rolling;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[macro_use]
extern crate rust_i18n;

i18n!("locales");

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
    .font(LUCIDE_BYTES)
    .run()
}

pub(crate) struct App {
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
    toaster: Toaster<Message>,
    startup_errors: Vec<String>,
    readme_markdown: Vec<markdown::Item>,
    custom_themes: Vec<Theme>,
}

impl Drop for App {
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
    PollEnd(OAuthResponseType),
    CodeStart,
    CodeEnd(CodeResponseType),
    CancelPopup,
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
pub(crate) enum DeleteSomething {
    AccountData,
    Settings,
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    MenuSwitch(MenuInstances),
    ThemeSwitch(Theme),
    Ely(ElyMessage),
    InstancePopup(InstancePopupMessage),
    IconSwitch(SillyIcon),
    SettingsPageSwitch(SettingsPage),
    JavaPopupOpen,
    Java(JavaMsg),
    LocaleSwitch(String),
    Dummy,
    UpdateAllSkins,
    SkinUpdated(String, Skin),
    OfflinePopup(OfflinePopupMessage),
    LinkClicked(String),
    ClipboardCopy(String),
    DismissToast(ToastId),
    HoverToast(ToastId, bool),
    ToastTick,
    DeleteStuff(DeleteSomething),
    ImportTheme,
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
        let mut errors = Vec::new();

        if username.trim().is_empty() {
            errors.push(t!("offline_account_popup_toasts.empty").to_string());
        } else if username.len() < 3 {
            errors.push(t!("offline_account_popup_toasts.too_short").to_string());
        } else if username.len() > 16 {
            errors.push(t!("offline_account_popup_toasts.too_long").to_string());
        } else if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
            errors.push(t!("offline_account_popup_toasts.invalid_character").to_string());
        }

        if skin.is_empty() {
            errors.push(t!("offline_account_popup_toasts.no_skin").to_string());
        }

        self.message = errors.join("\n");
        !errors.is_empty()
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

impl App {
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

        rust_i18n::set_locale(&settings.locale);

        let toaster = toaster().max_toasts(10);

        let readme_raw = include_str!("../README.md");

        Self {
            menu: Menu::InstanceMenu,
            data_path: data_dir.clone(),
            settings: settings,
            cached_timestamps: RefCell::new(HashMap::new()),
            cached_javas: find_javas_by_version(),
            cached_vm: None,
            offline_popup: OfflinePopup::default(),
            ely_popup: ElyPopup::default(),
            instance_popup: InstanceCreationPopup::new(),
            java_popup: JavaManager::default(),
            account_store: account_store,
            toaster: toaster,
            startup_errors: errors,
            readme_markdown: markdown::parse(readme_raw).collect(),
            custom_themes: themes::load_custom_themes(&data_dir),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        let skins =
            time::every(std::time::Duration::from_secs(300)).map(|_| Message::UpdateAllSkins);
        if self.toaster.is_empty() {
            skins
        } else {
            let tick =
                time::every(std::time::Duration::from_millis(200)).map(|_| Message::ToastTick);
            Subscription::batch([skins, tick])
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // Clean startup errors...
        if !self.startup_errors.is_empty() {
            for err in self.startup_errors.drain(..) {
                self.toaster.push(error_toast!(err));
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
            Message::Ely(msg) => self.ely_handler(msg),
            Message::InstancePopup(msg) => self.instance_handler(msg),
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
            Message::LocaleSwitch(locale) => {
                self.settings.locale = locale.clone();
                rust_i18n::set_locale(&locale);
                self.try_save_settings();
                Task::none()
            }
            Message::Dummy => Task::none(),
            Message::UpdateAllSkins => {
                // Clone account data before async
                let accounts: Vec<_> = self
                    .account_store
                    .accounts
                    .iter()
                    .filter(|acc| acc.registered != AccountType::Offline)
                    .map(|acc| {
                        (
                            acc.uuid.clone(),
                            acc.username.clone(),
                            acc.registered.clone(),
                        )
                    })
                    .collect();

                // Spawn tasks for each account
                let tasks: Vec<_> = accounts
                    .into_iter()
                    .map(|(uuid, username, registered)| {
                        Task::perform(
                            async move {
                                let mut skin = Skin::default();
                                let result = skin.update(&username, registered);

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
            Message::OfflinePopup(msg) => self.offline_handler(msg),
            Message::DismissToast(id) => {
                self.toaster.dismiss(id);
                Task::none()
            }
            Message::HoverToast(id, hovered) => {
                self.toaster.set_hovered(id, hovered);
                Task::none()
            }
            Message::ToastTick => {
                self.toaster.dismiss_expired();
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
            Message::ImportTheme => {
                if let Some(theme) = themes::import_theme(&self.data_path) {
                    self.settings.theming.theme = theme.to_string();
                    self.custom_themes.push(theme);
                    self.try_save_settings();
                }
                Task::none()
            }
            Message::DeleteStuff(stuff) => {
                match stuff {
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
                }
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
                button(
                    row![crate::icons::instances(), tr("navbar.instances")]
                        .spacing(5)
                        .align_y(iced::Center)
                )
                .on_press(Message::MenuSwitch(MenuInstances::Instance))
                .style(themed_button(false, 6.0)),
                button(
                    row![crate::icons::settings(), tr("navbar.settings")]
                        .spacing(5)
                        .align_y(iced::Center)
                )
                .on_press(Message::MenuSwitch(MenuInstances::Settings))
                .style(themed_button(false, 6.0)),
                Space::new().width(Fill),
                button(
                    row![crate::icons::user(), tr("navbar.accounts")]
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
        self.toaster
            .view(main, Message::DismissToast, Message::HoverToast)
    }

    fn theme(&self) -> Theme {
        self.settings.resolve_theme(&self.custom_themes)
    }
}
