#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accounts;
mod download_streamer;
mod icons;
mod instances;
mod io;
mod jarva;
mod launch;
mod localize;
mod menus;
mod modrinth;
mod moyang;
mod settings;
mod stylefns;
mod themes;
mod utils;
mod widgets;

use crate::accounts::base::AuthResult;
use crate::download_streamer::{DownloadProgress, DownloadProgressMessage};
use crate::handlers::download::{DownloadErrorMsg, DownloadErrorPopup, DownloadMessage};
use crate::handlers::download_prep::{DownloadPrep, PrepMessage};
use crate::handlers::instance_creation::{InstanceCreationPopup, InstancePopupMessage};
use crate::handlers::instance_settings::{InstanceConfMsg, InstanceSettingsMenu};
use crate::handlers::instances::{InstanceMsg, RunningInstance};
use crate::handlers::logging::{self, MCLogger};
use crate::handlers::modrinth::{ModrinthMsg, ModrinthState};
use crate::handlers::settings::{SettingsMsg, SettingsPage};
use crate::icons::LUCIDE_BYTES;
use crate::instances::{Instance, scan_instances};
use crate::jarva::{JavaInstall, find_all_javas};
use crate::loaders::forge::{ForgeErrors, ForgeInstallProgress, InstallEvent};
use crate::moyang::VersionManifest;
use crate::settings::{AccountStore, Settings};
use crate::utils::{PAGE_PADDING, PAGE_SPACING, TIGHT_SPACING};
use iced::Alignment::Center;
use iced::font::Family;
use iced::widget::space::horizontal;
use iced::widget::{Image, button, column, combo_box, container, row, space, text};
use iced::{Element, Fill, Subscription, Task, Theme, clipboard, task, window};
use iced::{Font, time};
use iced_dialog::dialog;
use iced_toaster::{ToastId, Toaster, info_toast, success_toast, toaster};
use rfd::{MessageButtons, MessageDialog, MessageLevel};
use spdlog::prelude::*;
use spdlog::sink::{RotatingFileSink, RotationPolicy};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

pub(crate) use accounts::types::*;
pub(crate) mod handlers;
pub(crate) mod loaders;

#[macro_export]
macro_rules! fl {
    ($message_id:literal) => {{
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id)
    }};
    ($message_id:literal, $($key:ident = $value:expr),*) => {{
        i18n_embed_fl::fl!($crate::localize::LANGUAGE_LOADER, $message_id, $($key = $value),*)
    }};
}

// best function ever
pub(crate) fn crash(message: &str) -> ! {
    let _ = MessageDialog::new()
        .set_level(MessageLevel::Error)
        .set_title("RustyLauncher")
        .set_description(message)
        .set_buttons(MessageButtons::Ok)
        .show();
    std::process::exit(1);
}

pub fn create_core_dirs(data_path: &Path) -> anyhow::Result<()> {
    for path in [
        &data_path.join("java"),
        &data_path.join("libraries"),
        &data_path.join("assets"),
        &data_path.join("instances"),
        &data_path.join("rusty_logs"),
        &data_path.join("themes"),
        &data_path.join("versions"),
        &data_path.join("log4j_config"),
    ] {
        std::fs::create_dir_all(path)?;
    }

    // create launcher_profiles.json so Forge's installer is satisfied
    std::fs::write(data_path.join("launcher_profiles.json"), "{}")?;

    Ok(())
}

#[cfg(target_os = "linux")]
fn check_mangohud_gamemode() -> (bool, bool) {
    (
        which::which("mangohud").is_ok(),
        which::which("gamemoderun").is_ok(),
    )
}

#[cfg(not(target_os = "linux"))]
fn check_mangohud_gamemode() -> (bool, bool) {
    (false, false)
}

static IOSEVKA_TERM_BYTES: &[u8] = include_bytes!("../assets/fonts/IosevkaTerm.ttf");
pub static IOSEVKA_TERM_FONT: Font = Font::new("IosevkaTerm");
pub const SYSTEM_TIME_ZONE: LazyLock<jiff::tz::TimeZone> =
    LazyLock::new(|| jiff::tz::TimeZone::system());

fn main() -> iced::Result {
    // handle directories
    let data_dir = match dirs::data_dir() {
        Some(d) => d.join("RustyLauncher"),
        None => crash("Could not determine your system data directory."),
    };

    let root_exists = data_dir.exists();

    match create_core_dirs(&data_dir) {
        Ok(_) => {}
        Err(e) => crash(&format!("Failed to create directory: {e}")),
    }

    // instance lock because for some reason nothing else works
    let _lock = std::net::TcpListener::bind("127.0.0.1:29170")
        .unwrap_or_else(|_| crash("RustyLauncher is already running!"));

    // let log_filter =
    //     EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("RustyLauncher=debug"));
    // let file_appender = rolling::Builder::new()
    //     .filename_prefix("rustylauncher")
    //     .filename_suffix("log")
    //     .rotation(rolling::Rotation::DAILY)
    //     .build(data_dir.join("rusty_logs"))
    //     .unwrap();

    // tracing_subscriber::registry()
    //     .with(log_filter)
    //     .with(fmt::layer())
    //     .with(fmt::layer().with_writer(file_appender).with_ansi(false))
    //     .init();

    let file_sink = RotatingFileSink::builder()
        .base_path(data_dir.join("rusty_logs/launcher.log"))
        .rotation_policy(RotationPolicy::Daily { hour: 0, minute: 0 })
        .build_arc()
        .unwrap();

    let mut sinks = spdlog::default_logger().sinks().to_vec();
    sinks.push(file_sink);

    let logger = Logger::builder().sinks(sinks).build_arc().unwrap();
    spdlog::set_default_logger(logger);

    let data_dir_arc = Arc::new(data_dir);

    iced::daemon(
        move || App::new((*data_dir_arc).clone(), root_exists),
        App::update,
        App::view,
    )
    .title(App::title)
    .theme(App::theme)
    .subscription(App::subscription)
    .antialiasing(true)
    .font(LUCIDE_BYTES)
    .font(IOSEVKA_TERM_BYTES)
    .run()
}

pub(crate) struct App {
    menu: Menu,
    data_path: PathBuf,
    settings: Settings,
    cached_javas: Option<Vec<JavaInstall>>,
    cached_vm: Option<VersionManifest>,
    cached_instances: Option<Vec<Instance>>,
    cached_fabric_loaders: Vec<String>, // the loader versions
    cached_quilt_loaders: Vec<String>,
    cached_fabric_versions: HashSet<String>, // the game versions for speed
    cached_quilt_versions: HashSet<String>,
    cached_forge_versions: HashMap<String, Vec<String>>,
    cached_neoforge_versions: HashMap<String, Vec<String>>,
    offline_popup: OfflinePopup,
    oauth_popup: OAuthPopup,
    instance_popup: InstanceCreationPopup,
    loggers: HashMap<window::Id, MCLogger>,
    account_store: AccountStore,
    toaster: Toaster<Message>,
    startup_errors: Vec<(String, String)>,
    themes: Vec<Theme>,
    hovered_instance: Option<Instance>,
    is_dragging_instances: bool,
    hovered_account: Option<String>,
    pending_refreshes: usize,
    system_theme: Option<Theme>,
    download_progress: Option<DownloadProgress>,
    download_cancel: Option<task::Handle>,
    base64_cache: RefCell<HashMap<String, iced::widget::image::Handle>>,
    download_error_popup: DownloadErrorPopup,
    download_prep: Option<DownloadPrep>,
    main_window_id: Option<window::Id>,
    running_instances: HashMap<PathBuf, RunningInstance>,
    ferry_anim: iced::Animation<f32>,
    forge_popup: ForgeInstallProgress,
    forge_error_popup: ForgeErrors,
    fonts: Option<combo_box::State<Family>>,
    gamemode_available: bool,
    mangohud_available: bool,
}

impl Drop for App {
    fn drop(&mut self) {
        match self.account_store.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => error!("failed to save accounts on exit: {:?}", e),
        }

        match self.settings.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => error!("failed to save settings on exit: {:?}", e),
        }

        info!("Goodbye!");
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    MenuSwitch(MenuInstances),
    SettingMsg(SettingsMsg),
    OAuth(OAuthMessage),
    InstancePopup(InstancePopupMessage),
    InstanceConf(InstanceConfMsg),
    InstanceMsg(InstanceMsg),
    Dummy,
    OfflinePopup(OfflinePopupMessage),
    ClipboardCopy(String),
    DismissToast(ToastId),
    HoverToast(ToastId, bool),
    ToastTick,
    RefreshTick,
    RefreshResult(String, AuthResult),
    InstancesScanned(Vec<Instance>),
    JavasRefreshed(Vec<JavaInstall>),
    Download(DownloadMessage),
    DownloadProgress(DownloadProgressMessage),
    DownloadErrors(DownloadErrorMsg),
    PrepMessage(PrepMessage),
    HoverAccount(Option<String>),
    SelectAccount,
    Logging {
        window: window::Id,
        event: logging::Event,
    },
    WindowCloseRequested(window::Id),
    ForgeInstall(InstallEvent),
    FerryToggle(bool),
    OpenPath(PathBuf),
    OpenLink(String),
    ModrinthMsg(ModrinthMsg),
    DismissStartupError(String),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum MenuInstances {
    Instance,
    Settings,
    Accounts,
}

pub(crate) enum Menu {
    Settings { page: SettingsPage },
    Instance,
    Account,
    InstanceSettings(InstanceSettingsMenu),
    Rinth(ModrinthState),
}

impl App {
    fn new(data_dir: PathBuf, root_existed: bool) -> (Self, Task<Message>) {
        let mut errors = Vec::new();

        let settings = match Settings::load(data_dir.as_path()) {
            Ok(settings) => settings,
            Err(e) => {
                if root_existed {
                    errors.push(("settings".to_string(), e.to_string()));
                }
                Settings::default()
            }
        };

        let account_store = match AccountStore::load(data_dir.as_path()) {
            Ok(account_store) => account_store,
            Err(e) => {
                if root_existed {
                    errors.push(("account-store".to_string(), e.to_string()));
                }
                AccountStore::default()
            }
        };

        localize::localize();
        localize::set_locale(&settings.locale);

        let toaster = toaster().max_toasts(10);

        let pending_refreshes = 0;

        let instances_dir = data_dir.clone().join("instances");

        let (id, open) = window::open(window::Settings {
            min_size: Some(iced::Size::new(700.0, 600.0)),
            size: iced::Size::new(900.0, 700.0),
            ..Default::default()
        });

        let tasks = vec![
            open.discard(),                   // open da main window
            Task::done(Message::RefreshTick), // refresh accounts
            Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || scan_instances(&instances_dir))
                        .await
                        .unwrap()
                },
                Message::InstancesScanned,
            ), // scan instances
            Task::perform(
                async { tokio::task::spawn_blocking(find_all_javas).await.unwrap() },
                Message::JavasRefreshed,
            ), // find javas
            iced::system::theme().map(|mode| Message::SettingMsg(SettingsMsg::SystemMode(mode))), // match system theme,
            iced::font::list().map(|r| Message::SettingMsg(SettingsMsg::FontsLoaded(r))),
        ];

        let ferry_anim = iced::Animation::new(1.0)
            .easing(iced::animation::Easing::EaseOut)
            .quick();

        let (mangohud_available, gamemode_available) = check_mangohud_gamemode();

        let mut theme_vec = Theme::ALL.to_vec();
        match themes::load_custom_themes(&data_dir) {
            Ok(custom_themes) => theme_vec.extend(custom_themes),
            Err(e) => errors.push(("themes".to_string(), e.to_string())),
        };

        let app = Self {
            menu: Menu::Instance,
            data_path: data_dir.clone(),
            settings,
            cached_javas: None,
            cached_vm: None,
            cached_instances: None,
            cached_fabric_loaders: Vec::new(),
            cached_quilt_loaders: Vec::new(),
            cached_fabric_versions: HashSet::new(),
            cached_quilt_versions: HashSet::new(),
            cached_forge_versions: HashMap::new(),
            cached_neoforge_versions: HashMap::new(),
            offline_popup: OfflinePopup::default(),
            oauth_popup: OAuthPopup::default(),
            instance_popup: InstanceCreationPopup::new(),
            loggers: HashMap::new(),
            account_store,
            toaster,
            startup_errors: errors,
            themes: theme_vec,
            hovered_instance: None,
            is_dragging_instances: false,
            hovered_account: None,
            pending_refreshes,
            system_theme: None,
            download_progress: None,
            download_cancel: None,
            base64_cache: RefCell::new(HashMap::new()),
            download_error_popup: DownloadErrorPopup::new(),
            download_prep: None,
            main_window_id: Some(id),
            running_instances: HashMap::new(),
            ferry_anim,
            forge_popup: ForgeInstallProgress::default(),
            forge_error_popup: ForgeErrors::default(),
            fonts: None,
            mangohud_available,
            gamemode_available,
        };

        (app, Task::batch(tasks))
    }

    fn subscription(&self) -> Subscription<Message> {
        // Make skin subscription refresh a bit less, people rarely change their skins
        let skins = time::every(time::Duration::from_secs(1800)).map(|_| Message::RefreshTick);
        let now = time::Instant::now();

        let theme_change = iced::system::theme_changes()
            .map(|mode| Message::SettingMsg(SettingsMsg::SystemMode(mode)));

        let mut subs = vec![skins, theme_change];

        if !self.toaster.is_empty() {
            let tick = time::every(time::Duration::from_millis(200)).map(|_| Message::ToastTick);
            subs.push(tick);
        };

        if self.download_progress.is_some() {
            let dl_tick = time::every(time::Duration::from_millis(200))
                .map(|_| Message::Download(DownloadMessage::Tick));

            subs.push(dl_tick);
        }

        if self.ferry_anim.is_animating(now) {
            subs.push(time::every(time::Duration::from_secs_f32(0.05)).map(|_| Message::Dummy))
        }

        if let Menu::InstanceSettings(menu) = &self.menu {
            if menu.delete.is_animating(now) {
                subs.push(time::every(time::Duration::from_secs_f32(0.5)).map(|_| Message::Dummy))
            }
        }

        subs.push(window::close_events().map(Message::WindowCloseRequested));

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // peel your eyes

        match message {
            Message::MenuSwitch(instances) => return self.switch_menu(instances),
            Message::OAuth(msg) => return self.auth_handler(msg),
            Message::InstancePopup(msg) => return self.instance_handler(msg),
            Message::InstanceConf(msg) => return self.instance_settings_handler(msg),
            Message::ModrinthMsg(msg) => return self.handle_modrinth_message(msg),
            Message::InstanceMsg(msg) => return self.instance_msg_handler(msg),
            Message::SettingMsg(msg) => return self.settings_msg_handler(msg),
            Message::Dummy => {}
            Message::OfflinePopup(msg) => return self.offline_handler(msg),
            Message::DismissToast(id) => {
                self.toaster.dismiss(id);
            }
            Message::HoverToast(id, hovered) => {
                self.toaster.set_hovered(id, hovered);
            }
            Message::ToastTick => {
                self.toaster.dismiss_expired();
            }
            Message::ClipboardCopy(text) => return clipboard::write(text).map(|_| Message::Dummy),
            Message::RefreshTick => return self.refresh_accounts(),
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
                            info!("refreshed account: {}", acc.name);
                        }
                        self.try_save_accounts();
                    }
                    other => {
                        warn!(
                            "failed to refresh account: uuid={}, result={:?}",
                            uuid, other
                        );
                    }
                }
            }
            Message::InstancesScanned(mut instances) => {
                instances.sort_by_key(|i| i.metadata.index);
                self.cached_instances = Some(instances);
            }
            Message::JavasRefreshed(javas) => {
                self.cached_javas = Some(javas);
            }
            Message::Download(msg) => return self.download_message_handler(msg),
            Message::DownloadProgress(msg) => return self.download_progress_handler(msg),
            Message::DownloadErrors(msg) => match msg {
                DownloadErrorMsg::ShowDetails(t) => self.download_error_popup.show_details = t,
                DownloadErrorMsg::Cancel => self.download_error_popup = DownloadErrorPopup::new(),
            },
            Message::PrepMessage(msg) => return self.prep_message_handler(msg),
            Message::HoverAccount(acc) => self.hovered_account = acc,
            Message::SelectAccount => {
                let Some(ref uuid) = self.hovered_account else {
                    warn!("tried to set primary account while none were hovered");
                    return Task::none();
                };
                self.account_store.active_account = Some(uuid.clone());
                self.try_save_accounts();
            }
            Message::WindowCloseRequested(id) => {
                if self.main_window_id == Some(id) {
                    return iced::exit();
                }

                // drop unused loggers after the window closes
                let id_clone;
                let path_clone;

                // create a scope so self.loggers.iter_mut() can be dropped and we can safely remove
                let task = {
                    let Some((id, state)) = self.loggers.iter_mut().find(|a| a.0 == &id) else {
                        return Task::none();
                    };

                    id_clone = id.clone();
                    path_clone = state.path.clone();

                    state.update(logging::Event::Close, &id_clone).discard()
                };

                self.loggers.remove(&id_clone);

                if let Some(RunningInstance::Streaming { handle, .. }) =
                    self.running_instances.get(&path_clone)
                {
                    info!("aborted sipper task for logging window: {}", id);
                    handle.abort();
                };

                return task;
            }
            Message::ForgeInstall(msg) => return self.handle_forge_install(msg),
            Message::Logging { window, event } => return self.handle_logging(window, event),
            Message::FerryToggle(switch) => {
                if switch {
                    self.ferry_anim = self.ferry_anim.clone().go(0.0, time::Instant::now());
                } else {
                    self.ferry_anim = self.ferry_anim.clone().go(1.0, time::Instant::now());
                }
            }
            Message::OpenLink(url) => {
                let _ = open::that(&url);
                self.toaster.push(info_toast!(fl!("open-link")));
            }
            Message::OpenPath(path) => {
                let _ = open::that(&path);
            }
            Message::DismissStartupError(key) => self.startup_errors.retain(|i| i.0 != key),
        }
        Task::none()
    }

    fn switch_menu(&mut self, target: MenuInstances) -> Task<Message> {
        // another match...
        match target {
            MenuInstances::Instance => {
                self.menu = Menu::Instance;
                if self.cached_instances.is_none() {
                    let instances_dir = self.data_path.clone().join("instances");
                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || scan_instances(&instances_dir))
                                .await
                                .unwrap()
                        },
                        Message::InstancesScanned,
                    );
                }
            }
            MenuInstances::Settings => {
                self.menu = Menu::Settings {
                    page: SettingsPage::Theming,
                };
            }
            MenuInstances::Accounts => self.menu = Menu::Account,
        }
        Task::none()
    }

    fn construct_account_btn_content(&self) -> Element<'_, Message> {
        if let Some(account) = self.active_account()
            && !account.skin.head.is_empty()
        {
            row![
                self.base64_to_image_handle(&account.skin.head)
                    .map(|handle| Element::from(Image::new(handle).width(20).height(20)))
                    .unwrap_or(self.get_thinking_icon(20.0, 20.0)),
                text(&account.name)
            ]
        } else {
            row![crate::icons::user(), text(fl!("navbar-accounts"))]
        }
        .spacing(TIGHT_SPACING)
        .align_y(Center)
        .into()
    }

    // MAIN

    fn view(&self, id: window::Id) -> Element<'_, Message> {
        if let Some(state) = self.loggers.get(&id) {
            let Some(inst) = self
                .cached_instances
                .as_ref()
                .and_then(|a| a.iter().find(|i| i.path == state.path))
            else {
                error!("failed to get instance for logging: path={:?}", state.path);
                return space().into();
            };

            return state
                .view(inst, self.monospace_font())
                .map(move |event| Message::Logging { window: id, event });
        };

        let content = match &self.menu {
            Menu::Instance => self.view_instance_menu(),
            Menu::Settings { page } => self.view_settings_menu(page),
            Menu::Account => self.view_account_menu(),
            Menu::InstanceSettings(menu) => self.view_instance_settings(menu),
            Menu::Rinth(state) => {
                // find held instance
                if let Some(cache) = self.cached_instances.as_ref()
                    && let Some(inst) = cache.iter().find(|a| a.path == state.selected_instance)
                {
                    state
                        .view(self.monospace_font(), self.current_theme(), inst)
                        .map(Message::ModrinthMsg)
                } else {
                    space().into()
                }
            }
        };

        let nav_btn = |icon, txt, message| {
            button(row![icon, text(txt)].spacing(TIGHT_SPACING).align_y(Center)).on_press(message)
        };

        let back_btn = |icon: crate::icons::Icon, txt, message| {
            button(
                container(
                    row![icon.size(16.0), text(txt).size(16.0)]
                        .spacing(TIGHT_SPACING)
                        .align_y(Center),
                )
                .style(|theme: &Theme| {
                    let seed = theme.seed();
                    let mut style = container::transparent(theme);
                    style.text_color = Some(seed.primary);
                    style
                }),
            )
            .style(button::text)
            .on_press(message)
        };

        // also match
        let navbar = container(match &self.menu {
            Menu::InstanceSettings(_) => Element::from(back_btn(
                crate::icons::back(),
                fl!("navbar-instances"),
                Message::InstanceConf(InstanceConfMsg::Close),
            )),
            Menu::Rinth(_) => back_btn(
                crate::icons::back(),
                fl!("inst-settings-back-title"),
                Message::ModrinthMsg(ModrinthMsg::Close),
            )
            .into(),
            _ => row![
                nav_btn(
                    crate::icons::instances(),
                    fl!("navbar-instances"),
                    Message::MenuSwitch(MenuInstances::Instance)
                ),
                nav_btn(
                    crate::icons::settings(),
                    fl!("navbar-settings"),
                    Message::MenuSwitch(MenuInstances::Settings)
                ),
                horizontal(),
                button(self.construct_account_btn_content())
                    .on_press(Message::MenuSwitch(MenuInstances::Accounts))
            ]
            .spacing(PAGE_SPACING)
            .into(),
        })
        .padding(PAGE_PADDING)
        .width(Fill);
        let main = column![navbar, content].height(Fill);

        let view: Element<'_, Message> = if let Some(error) = self.startup_errors.first() {
            dialog(true, main, text(&error.1).font(self.monospace_font()))
                .title(fl!("io-startup-error", kind = error.0.as_str()))
                .push_button(iced_dialog::button(
                    "OK",
                    Message::DismissStartupError(error.0.clone()),
                ))
                .into()
        } else {
            main.into()
        };

        self.toaster
            .view(view, Message::DismissToast, Message::HoverToast)
    }

    fn current_theme(&self) -> Theme {
        let fallback = self.system_theme.as_ref().unwrap_or(&Theme::Light);

        self.settings.resolve_theme(&self.themes, fallback)
    }

    fn theme(&self, _: window::Id) -> Theme {
        self.current_theme()
    }

    fn title(&self, id: window::Id) -> String {
        if let Some(state) = self.loggers.get(&id) {
            let Some(inst) = self
                .cached_instances
                .as_ref()
                .and_then(|cache| cache.iter().find(|a| a.path == state.path))
            else {
                return String::new();
            };

            let display = inst.metadata.display_name.as_str();

            if state.is_alive {
                fl!("log-window-title", instance = display)
            } else {
                fl!("log-window-title-stopped", instance = display)
            }
        } else {
            String::from("RustyLauncher")
        }
    }
}
