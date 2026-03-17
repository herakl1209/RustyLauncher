mod accounts;
mod downloads;
mod ferris;
mod handlers;
mod icons;
mod instances;
mod io;
mod jarva;
mod menus;
mod moyang;
mod settings;
mod themes;
mod utils;

use crate::accounts::base;
use crate::accounts::base::{AuthResult, OAuthType};
use crate::downloads::{
    Batch, BatchLabel, DownloadEntry, DownloadPlan, DownloadProgress, execute_plan,
};
use crate::ferris::SillyIcon;
use crate::icons::LUCIDE_BYTES;
use crate::instances::{
    Instance, InstanceMetadata, Loader, initialize_required_dirs, scan_instances,
};
use crate::io::match_load_response;
use crate::jarva::{JavaInstall, find_javas_by_version};
use crate::moyang::{VersionManifest, VersionType};
use crate::settings::{AccountStore, Settings};
use crate::utils::tr;
use iced::widget::{Space, button, center, column, container, markdown, qr_code, row, text};
use iced::{Element, Fill, Subscription, Task, Theme, clipboard};
use iced::{Font, font, time};
use iced_toaster::{ToastId, Toaster, error_toast, success_toast, toaster};
use native_dialog::{DialogBuilder, MessageLevel};
use rust_i18n::t;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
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
    .font(iced_aw::ICED_AW_FONT_BYTES)
    .run()
}

pub(crate) struct App {
    menu: Menu,
    data_path: PathBuf,
    settings: Settings,
    cached_javas: Option<BTreeMap<u32, JavaInstall>>,
    cached_vm: Option<VersionManifest>,
    cached_instances: Option<Vec<Instance>>,
    offline_popup: OfflinePopup,
    oauth_popup: OAuthPopup,
    instance_popup: InstanceCreationPopup,
    instance_settings_popup: InstanceSettingsPopup,
    account_store: AccountStore,
    toaster: Toaster<Message>,
    startup_errors: Vec<String>,
    readme_markdown: Vec<markdown::Item>,
    custom_themes: Vec<Theme>,
    hovered_instance: Option<PathBuf>,
    splash_text: DiffusedText,
    pending_refreshes: usize,
    system_theme: Option<Theme>,
    download_progress: Option<Arc<Mutex<DownloadProgress>>>,
    download_popup: bool,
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
    Close(bool),
}

#[derive(Debug, Clone)]
pub(crate) enum OAuthMessage {
    PollEnd(base::OAuthResponse),
    AuthEnd(base::AuthResult),
    CodeStart(OAuthType),
    CodeEnd(base::DeviceCodeResponse),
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
    JavaChange(JavaInstall),
}

#[derive(Debug, Clone)]
pub(crate) enum DeleteSomething {
    AccountData,
    Settings,
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceConfMsg {
    Open(Instance),
    Java(JavaMsg),
    Page(InstConfPage),
    Close,
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    MenuSwitch(MenuInstances),
    ThemeSwitch(Theme),
    OAuth(OAuthMessage),
    InstancePopup(InstancePopupMessage),
    IconSwitch(SillyIcon),
    SettingsPageSwitch(SettingsPage),
    InstanceConf(InstanceConfMsg),
    LocaleSwitch(String),
    Dummy,
    OfflinePopup(OfflinePopupMessage),
    LinkClicked(String),
    ClipboardCopy(String),
    DismissToast(ToastId),
    HoverToast(ToastId, bool),
    ToastTick,
    DeleteStuff(DeleteSomething),
    ImportTheme,
    HoveredInstance(Option<PathBuf>),
    RefreshTick,
    RefreshResult(String, AuthResult),
    InstancesScanned(Vec<Instance>),
    JavasRefreshed(BTreeMap<u32, JavaInstall>),
    UpdateSplash,
    SystemMode(iced::theme::Mode),
    Download(DownloadMessage),
}

#[derive(Debug, Clone)]
pub(crate) enum DownloadMessage {
    Start,
    Tick,
    Finished,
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
    message: String,
}

struct InstanceCreationPopup {
    open: bool,
    name: String,
    meta: InstanceMetadata,
    ver_type: VersionType,
    errors: String,
}

#[derive(Debug, Clone, Copy)]
pub enum InstConfPage {
    Java,
    Logs,
}

struct InstanceSettingsPopup {
    open: bool,
    selected_instance: Option<Instance>,
    page: InstConfPage,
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

impl InstanceSettingsPopup {
    fn new() -> Self {
        Self {
            open: false,
            selected_instance: None,
            page: InstConfPage::Java,
        }
    }
}

impl OfflinePopup {
    fn check_errors(&mut self, username: &str) -> bool {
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

        self.message = errors.join("\n");
        !errors.is_empty()
    }
}

struct OAuthPopup {
    open: bool,
    provider: OAuthType,
    user_code: String,
    qr_code: Option<qr_code::Data>,
    cancel: Arc<AtomicBool>,
}

impl Default for OAuthPopup {
    fn default() -> Self {
        Self {
            open: false,
            provider: OAuthType::Ely,
            user_code: String::new(),
            qr_code: None,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum SettingsPage {
    Theming,
    About,
}

#[derive(Debug, Clone, Copy)]
enum JavaRam {
    Min,
    Max,
}

struct DiffusedText {
    target: &'static str,
    ticks: u64,
    duration_ms: u64,
    tick_rate: u64,
    current: String,
    resolved: bool,
    linger: u64, // ticks to wait after resolving
    done: bool,
}

impl App {
    fn new(data_dir: PathBuf) -> (Self, Task<Message>) {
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

        let pending_refreshes = 0;

        let instances_dir = data_dir.clone().join("instances");

        let tasks = vec![
            Task::done(Message::RefreshTick), // refresh accounts
            Task::perform(
                blocking::unblock(move || scan_instances(&instances_dir)),
                |i| Message::InstancesScanned(i),
            ), // scan instances
            Task::perform(blocking::unblock(move || find_javas_by_version()), |j| {
                Message::JavasRefreshed(j)
            }), // find javas
            iced::system::theme().map(Message::SystemMode), // match system theme,
        ];

        let splash_target = "RustyLauncher";
        let splash = DiffusedText {
            target: splash_target,
            ticks: 0,
            duration_ms: 600,
            tick_rate: 30,
            current: splash_target
                .chars()
                .map(|c| {
                    if c.is_whitespace() {
                        c
                    } else {
                        fastrand::char('a'..='z')
                    }
                })
                .collect(),
            resolved: false,
            linger: 15, // ~750ms pause after text resolves (15 * 50ms)
            done: false,
        };

        let app = Self {
            menu: Menu::InstanceMenu,
            data_path: data_dir.clone(),
            settings: settings,
            cached_javas: None,
            cached_vm: None,
            cached_instances: None,
            offline_popup: OfflinePopup::default(),
            oauth_popup: OAuthPopup::default(),
            instance_popup: InstanceCreationPopup::new(),
            instance_settings_popup: InstanceSettingsPopup::new(),
            account_store: account_store,
            toaster: toaster,
            startup_errors: errors,
            readme_markdown: markdown::parse(readme_raw).collect(),
            custom_themes: themes::load_custom_themes(&data_dir),
            hovered_instance: None,
            pending_refreshes: pending_refreshes,
            splash_text: splash,
            system_theme: None,
            download_progress: None,
            download_popup: false,
        };

        (app, Task::batch(tasks))
    }

    fn subscription(&self) -> Subscription<Message> {
        let skins = time::every(std::time::Duration::from_secs(300)).map(|_| Message::RefreshTick);

        let mut subs = vec![skins];

        if !self.toaster.is_empty() {
            let tick =
                time::every(std::time::Duration::from_millis(200)).map(|_| Message::ToastTick);
            subs.push(tick);
        };

        if self.download_progress.is_some() {
            let dl_tick = time::every(std::time::Duration::from_millis(200))
                .map(|_| Message::Download(DownloadMessage::Tick));

            subs.push(dl_tick);
        }

        if !self.splash_text.done {
            let splasher =
                time::every(std::time::Duration::from_millis(self.splash_text.tick_rate))
                    .map(|_| Message::UpdateSplash);
            subs.push(splasher);
        }

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // Clean startup errors...
        if !self.startup_errors.is_empty() {
            for err in self.startup_errors.drain(..) {
                tracing::error!("Startup error: {err}");
                self.toaster.push(error_toast!(err));
            }
        }

        match message {
            // Menu switch
            Message::MenuSwitch(instances) => self.switch_menu(instances),
            Message::ThemeSwitch(theme) => {
                self.settings.theming.theme = theme.to_string();
                Task::none()
            }
            Message::OAuth(msg) => self.auth_handler(msg),
            Message::InstancePopup(msg) => self.instance_handler(msg),
            Message::IconSwitch(icon) => {
                self.settings.theming.icon = icon;
                Task::none()
            }
            Message::SettingsPageSwitch(switcheroo) => {
                self.menu = Menu::SettingsMenu { page: switcheroo };
                Task::none()
            }
            Message::InstanceConf(msg) => self.instance_settings_msg_handler(msg),
            Message::LocaleSwitch(locale) => {
                self.settings.locale = locale.clone();
                rust_i18n::set_locale(&locale);
                self.try_save_settings();
                Task::none()
            }
            Message::Dummy => Task::none(),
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
            Message::HoveredInstance(path) => {
                self.hovered_instance = path;
                Task::none()
            }
            Message::RefreshTick => self.refresh_accounts(),
            Message::RefreshResult(uuid, result) => {
                self.pending_refreshes = self.pending_refreshes.saturating_sub(1);
                match result {
                    AuthResult::Success(refreshed) => {
                        if let Some(acc) = self
                            .account_store
                            .accounts
                            .iter_mut()
                            .find(|a| a.uuid == uuid)
                        {
                            acc.token = refreshed.token;
                            acc.skin = refreshed.skin;
                            acc.name = refreshed.name;
                            tracing::debug!("Refreshed account: {}", acc.name);
                        }
                        self.try_save_accounts();
                    }
                    other => {
                        tracing::warn!("Failed to refresh account {uuid}: {other:?}");
                    }
                }
                Task::none()
            }
            Message::InstancesScanned(mut instances) => {
                instances.sort_by(|a, b| a.metadata.created_at.cmp(&b.metadata.created_at));
                self.cached_instances = Some(instances);
                Task::none()
            }
            Message::JavasRefreshed(javas) => {
                self.cached_javas = Some(javas);
                Task::none()
            }
            Message::UpdateSplash => {
                let splash = &mut self.splash_text;
                splash.ticks += 1;

                let progress = (splash.target.len() as f64 / splash.duration_ms as f64
                    * (splash.ticks * splash.tick_rate) as f64)
                    as usize;

                if splash.resolved {
                    splash.linger = splash.linger.saturating_sub(1);
                    if splash.linger == 0 {
                        splash.done = true;
                    }
                    return Task::none();
                }

                if progress >= splash.target.len() {
                    splash.current = splash.target.to_string();
                    splash.resolved = true;
                } else {
                    splash.current = splash
                        .target
                        .chars()
                        .take(progress)
                        .chain(splash.target.chars().skip(progress).map(|c| {
                            if c.is_whitespace() || c == '-' {
                                c
                            } else {
                                fastrand::char('a'..='z')
                            }
                        }))
                        .collect();
                }

                Task::none()
            }
            Message::SystemMode(mode) => {
                let theme = match mode {
                    iced::theme::Mode::Dark => Theme::Dark,
                    iced::theme::Mode::Light => Theme::Light,
                    iced::theme::Mode::None => Theme::Light,
                };
                self.system_theme = Some(theme);
                Task::none()
            }
            Message::Download(msg) => {
                match msg {
                    DownloadMessage::Start => {
                        let real = DownloadPlan {
                            batches: vec![
                                Batch {
                                    label: BatchLabel::Libraries,
                                    entries: vec![
                                        DownloadEntry {
                                            url: "https://libraries.minecraft.net/com/mojang/blocklist/1.0.10/blocklist-1.0.10.jar".to_string(),
                                            path: self.data_path.join("libraries/test/blocklist.jar"),
                                            sha1: Some("5c685c5ffa94c4cd39496c7184c1d122e515ecef".to_string()),
                                            size: Some(964),
                                        },
                                        DownloadEntry {
                                            url: "https://libraries.minecraft.net/org/jspecify/jspecify/1.0.0/jspecify-1.0.0.jar".to_string(),
                                            path: self.data_path.join("libraries/test/jspecify.jar"),
                                            sha1: Some("7425a601c1c7ec76645a78d22b8c6a627edee507".to_string()),
                                            size: Some(3819),
                                        },
                                        DownloadEntry {
                                            url: "https://libraries.minecraft.net/it/unimi/dsi/fastutil/8.5.18/fastutil-8.5.18.jar".to_string(),
                                            path: self.data_path.join("libraries/test/fastutil.jar"),
                                            sha1: Some("a6cff377eecc19c2037bf31568a6d7106b50ba1f".to_string()),
                                            size: Some(23965563),
                                        }
                                    ],
                                    max_parallel: 2
                                }
                            ]
                        };
                        let progress = Arc::new(Mutex::new(DownloadProgress {
                            current_batch: BatchLabel::Empty,
                            batch_index: 0,
                            total_batches: 0,
                            files_done: 0,
                            files_total: 0,
                            bytes_downloaded: 0,
                            bytes_total: 0,
                            current_file: String::new(),
                            failed: Vec::new(),
                            finished: false,
                        }));
                        let p = progress.clone();
                        self.download_progress = Some(progress);

                        return Task::perform(
                            blocking::unblock(move || execute_plan(real, p)),
                            |_| Message::Download(DownloadMessage::Finished),
                        );
                    }
                    DownloadMessage::Tick => {
                        // Force a UI redraw...
                    }
                    DownloadMessage::Finished => {
                        if let Some(ref progress) = self.download_progress {
                            let p = progress.lock().unwrap();
                            if p.failed.is_empty() {
                                self.toaster.push(success_toast!("Downloads complete!"));
                            } else {
                                self.toaster.push(error_toast!(format!(
                                    "{} files failed to download, check logs!",
                                    p.failed.len()
                                )));
                            }
                        }
                        self.download_progress = None;
                    }
                }
                Task::none()
            }
        }
    }

    fn switch_menu(&mut self, target: MenuInstances) -> Task<Message> {
        // another match...
        match target {
            MenuInstances::Instance => {
                let instances_dir = self.data_path.clone().join("instances");
                self.menu = Menu::InstanceMenu;
                return Task::perform(
                    blocking::unblock(move || scan_instances(&instances_dir)),
                    |i| Message::InstancesScanned(i),
                );
            }
            MenuInstances::Settings => {
                self.menu = Menu::SettingsMenu {
                    page: SettingsPage::Theming,
                };
            }
            MenuInstances::Accounts => self.menu = Menu::AccountMenu,
        }
        Task::none()
    }

    // MAIN

    fn view(&self) -> Element<'_, Message> {
        if !self.splash_text.done {
            return center(
                text(&self.splash_text.current)
                    .font(Font {
                        family: font::Family::Monospace,
                        ..Font::default()
                    })
                    .size(64),
            )
            .into();
        }

        let nav = container(
            row![
                button(
                    row![crate::icons::instances(), tr("navbar.instances")]
                        .spacing(5)
                        .align_y(iced::Center)
                )
                .on_press(Message::MenuSwitch(MenuInstances::Instance)),
                button(
                    row![crate::icons::settings(), tr("navbar.settings")]
                        .spacing(5)
                        .align_y(iced::Center)
                )
                .on_press(Message::MenuSwitch(MenuInstances::Settings)),
                Space::new().width(Fill),
                button(
                    row![crate::icons::user(), tr("navbar.accounts")]
                        .spacing(5)
                        .align_y(iced::Center)
                )
                .on_press(Message::MenuSwitch(MenuInstances::Accounts))
            ]
            .spacing(10)
            .padding(10),
        )
        .width(Fill);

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
        let Some(ref fallback) = self.system_theme else {
            return Theme::Light;
        };

        self.settings.resolve_theme(&self.custom_themes, &fallback)
    }
}
