#![windows_subsystem = "windows"]

mod accounts;
mod download_streamer;
mod icons;
mod instances;
mod io;
mod jarva;
mod launch;
mod localize;
mod menus;
mod moyang;
mod settings;
mod themes;
mod types;
mod utils;
mod widgets;

use crate::accounts::base::AuthResult;
use crate::download_streamer::{DownloadProgress, DownloadProgressMessage};
use crate::handlers::download::{DownloadErrorMsg, DownloadErrorPopup, DownloadMessage};
use crate::handlers::download_prep::{DownloadPrep, PrepMessage};
use crate::handlers::instance_creation::{InstanceCreationPopup, InstancePopupMessage};
use crate::handlers::instance_settings::{InstanceConfMsg, InstanceSettingsMenu};
use crate::handlers::instances::InstanceMsg;
use crate::handlers::logging::{self, MCLogger};
use crate::handlers::settings::{SettingsMsg, SettingsPage};
use crate::icons::LUCIDE_BYTES;
use crate::instances::{Instance, initialize_required_dirs, scan_instances};
use crate::io::match_load_response;
use crate::jarva::{JavaInstall, find_all_javas};
use crate::loaders::forge::{ForgeErrors, ForgeInstallProgress, InstallEvent};
use crate::moyang::VersionManifest;
use crate::settings::{AccountStore, Settings};
use crate::types::*;
use iced::font::Family;
use iced::widget::{Space, button, center, column, combo_box, container, row, space, text};
use iced::{Element, Fill, Subscription, Task, Theme, clipboard, task, window};
use iced::{Font, font, time};
use iced_palace::widget::diffused_text;
use iced_toaster::{ToastId, Toaster, error_toast, success_toast, toaster};
use rfd::{MessageButtons, MessageDialog, MessageLevel};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use tracing_appender::rolling;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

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

    // instance lock because for some reason nothing else works
    let _lock = std::net::TcpListener::bind("127.0.0.1:29170")
        .unwrap_or_else(|_| crash("RustyLauncher is already running!"));

    let log_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("RustyLauncher=debug"));
    let file_appender = rolling::Builder::new()
        .filename_prefix("rustylauncher")
        .filename_suffix("log")
        .rotation(rolling::Rotation::DAILY)
        .build(data_dir.join("rusty_logs"))
        .unwrap();

    tracing_subscriber::registry()
        .with(log_filter)
        .with(fmt::layer())
        .with(fmt::layer().with_writer(file_appender).with_ansi(false))
        .init();

    let data_dir_arc = Arc::new(data_dir);

    iced::daemon(
        move || App::new((*data_dir_arc).clone()),
        App::update,
        App::view,
    )
    .title("RustyLauncher")
    .theme(App::theme)
    .subscription(App::subscription)
    .antialiasing(true)
    .font(LUCIDE_BYTES)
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
    log4r_popup: LoggingPopup,
    loggers: HashMap<window::Id, MCLogger>,
    account_store: AccountStore,
    toaster: Toaster<Message>,
    startup_errors: Vec<String>,
    custom_themes: Vec<Theme>,
    hovered_instance: Option<Instance>,
    hovered_account: Option<String>,
    splash_start: Option<time::Instant>,
    pending_refreshes: usize,
    system_theme: Option<Theme>,
    download_progress: Option<DownloadProgress>,
    download_cancel: Option<task::Handle>,
    base64_cache: RefCell<HashMap<String, iced::widget::image::Handle>>,
    download_error_popup: DownloadErrorPopup,
    download_prep: Option<DownloadPrep>,
    log_window_id: Option<window::Id>,
    main_window_id: Option<window::Id>,
    running_instances: HashMap<PathBuf, RunningInstance>,
    ferry_anim: iced::Animation<f32>,
    forge_popup: ForgeInstallProgress,
    forge_error_popup: ForgeErrors,
    fonts: Option<combo_box::State<Family>>,
}

impl Drop for App {
    fn drop(&mut self) {
        match self.account_store.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => tracing::error!(?e, "failed to save accounts on exit"),
        }

        match self.settings.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => tracing::error!(?e, "failed to save settings on exit"),
        }

        println!("Goodbye!");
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
    Logger(Log4R),
    Logging {
        window: window::Id,
        event: logging::Event,
    },
    WindowCloseRequested(window::Id),
    MinecraftLogging(UniversalLogging),
    ForgeInstall(InstallEvent),
    FerryToggle(bool),
    OpenThat(OpenThis),
    KillSplash,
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
}

impl App {
    fn new(data_dir: PathBuf) -> (Self, Task<Message>) {
        // create settings
        let (settings, settings_load_response) = Settings::load(data_dir.as_path());
        let (account_store, account_load_response) = AccountStore::load(data_dir.as_path());

        let mut errors = Vec::new();

        if let Some(err) = match_load_response(settings_load_response, "settings.toml") {
            errors.push(err);
        }

        if let Some(account_err) = match_load_response(account_load_response, "accounts.json") {
            errors.push(account_err);
        }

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
            iced::system::theme().map(|m| Message::SettingMsg(SettingsMsg::SystemMode(m))), // match system theme,
            Task::perform(
                async { tokio::time::sleep(tokio::time::Duration::from_millis(750)).await },
                |_| Message::KillSplash,
            ),
            iced::font::list().map(|r| Message::SettingMsg(SettingsMsg::FontsLoaded(r))),
        ];

        let ferry_anim = iced::Animation::new(1.0).quick();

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
            log4r_popup: LoggingPopup::new(),
            loggers: HashMap::new(),
            account_store,
            toaster,
            startup_errors: errors,
            custom_themes: themes::load_custom_themes(&data_dir),
            hovered_instance: None,
            hovered_account: None,
            pending_refreshes,
            splash_start: Some(time::Instant::now()),
            system_theme: None,
            download_progress: None,
            download_cancel: None,
            base64_cache: RefCell::new(HashMap::new()),
            download_error_popup: DownloadErrorPopup::new(),
            download_prep: None,
            log_window_id: None,
            main_window_id: Some(id),
            running_instances: HashMap::new(),
            ferry_anim: ferry_anim,
            forge_popup: ForgeInstallProgress::default(),
            forge_error_popup: ForgeErrors::default(),
            fonts: None,
        };

        (app, Task::batch(tasks))
    }

    fn subscription(&self) -> Subscription<Message> {
        // Make skin subscription refresh a bit less, people rarely change their skins
        let skins = time::every(time::Duration::from_secs(1800)).map(|_| Message::RefreshTick);
        let now = time::Instant::now();

        let mut subs = vec![skins];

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
        // Clean startup errors...
        if !self.startup_errors.is_empty() {
            for err in self.startup_errors.drain(..) {
                tracing::error!(?err, "startup error");
                self.toaster.push(error_toast!(err));
            }
        }

        // Half of these are just return handler(msg) lmao
        match message {
            // Menu switch
            Message::MenuSwitch(instances) => return self.switch_menu(instances),
            Message::OAuth(msg) => return self.auth_handler(msg),
            Message::InstancePopup(msg) => return self.instance_handler(msg),
            Message::InstanceConf(msg) => return self.instance_settings_handler(msg),
            Message::InstanceMsg(msg) => return self.instance_msg_handler(msg),
            Message::SettingMsg(msg) => return self.settings_msg_handler(msg),
            Message::Dummy => {}
            Message::OfflinePopup(msg) => return self.offline_handler(msg),
            Message::Logger(msg) => return self.log4r_message_handler(msg),
            Message::DismissToast(id) => {
                self.toaster.dismiss(id);
            }
            Message::HoverToast(id, hovered) => {
                self.toaster.set_hovered(id, hovered);
            }
            Message::ToastTick => {
                self.toaster.dismiss_expired();
            }
            Message::OpenThat(this) => match this {
                OpenThis::Link(uri) => match open::that(&uri) {
                    Ok(_) => {
                        self.toaster.push(success_toast!(fl!("open-link")));
                    }
                    Err(err) => {
                        tracing::warn!(error = ?err, link = %uri, "failed to open");
                        self.toaster.push(error_toast!(fl!(
                            "link-open-err",
                            error = format!("{err:#}")
                        )));
                    }
                },
                OpenThis::Path(path) => match open::that(&path) {
                    Ok(_) => {}
                    Err(err) => {
                        tracing::warn!(error = ?err, path = ?path, "failed to open path");
                        self.toaster.push(error_toast!(fl!(
                            "folder-open-err",
                            folder = path.to_string_lossy().to_owned(),
                            error = format!("{err:#}")
                        )));
                    }
                },
            },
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
                            tracing::debug!(%acc.name, "refreshed account");
                        }
                        self.try_save_accounts();
                    }
                    other => {
                        tracing::warn!(%uuid, ?other, "failed to refresh account");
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
                    tracing::warn!("tried to set primary account while none was hovered");
                    return Task::none();
                };
                self.account_store.active_account = Some(uuid.clone());
                self.try_save_accounts();
            }
            Message::WindowCloseRequested(id) => {
                if self.main_window_id == Some(id) {
                    return iced::exit();
                }

                if let Some((id, state)) = self.loggers.iter_mut().find(|a| a.0 == &id) {
                    return state.update(logging::Event::Close, id).discard();
                }

                return Task::none();
            }
            Message::ForgeInstall(msg) => return self.handle_forge_install(msg),
            Message::MinecraftLogging(msg) => return self.handle_logging_minecraft(msg),
            Message::Logging { window, event } => return self.handle_logging(window, event),
            Message::FerryToggle(switch) => {
                if switch {
                    self.ferry_anim = self.ferry_anim.clone().go(0.0, time::Instant::now());
                } else {
                    self.ferry_anim = self.ferry_anim.clone().go(1.0, time::Instant::now());
                }
            }
            Message::KillSplash => {
                self.splash_start = None;
            }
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

    // MAIN

    fn view(&self, id: window::Id) -> Element<'_, Message> {
        if let Some(state) = self.loggers.get(&id) {
            let Some(inst) = self
                .cached_instances
                .as_ref()
                .and_then(|a| a.iter().find(|i| i.path == state.path))
            else {
                tracing::error!("failed to get instance for logging...");
                return space().into();
            };

            let font = match self.settings.logging_family() {
                Some(f) => Font::with_family(*f),
                None => Font::MONOSPACE,
            };

            let theme = self.current_theme();
            let seed = theme.seed();

            state
                .view(inst, font, &seed)
                .map(move |event| Message::Logging { window: id, event })
        } else {
            if self.splash_start.is_some() {
                return center(
                    diffused_text("RustyLauncher")
                        .font(Font {
                            family: font::Family::Monospace,
                            ..Font::default()
                        })
                        .size(64),
                )
                .into();
            }

            let acc_btn_content: Element<'_, Message> = if let Some(acc) = self.active_account() {
                row![
                    if !acc.skin.head.is_empty() {
                        if let Some(handle) = self.base64_to_image_handle(&acc.skin.head) {
                            iced::widget::Image::new(handle).width(20).height(20).into()
                        } else {
                            self.get_thinking_icon()
                        }
                    } else {
                        self.get_thinking_icon()
                    },
                    text(&acc.name)
                ]
                .align_y(iced::Center)
                .spacing(5)
                .into()
            } else {
                row![crate::icons::user(), text(fl!("navbar-accounts"))]
                    .align_y(iced::Center)
                    .spacing(5)
                    .into()
            };

            let nav = container(
                row![
                    button(
                        row![crate::icons::instances(), text(fl!("navbar-instances"))]
                            .spacing(5)
                            .align_y(iced::Center)
                    )
                    .on_press(Message::MenuSwitch(MenuInstances::Instance)),
                    button(
                        row![crate::icons::settings(), text(fl!("navbar-settings"))]
                            .spacing(5)
                            .align_y(iced::Center)
                    )
                    .on_press(Message::MenuSwitch(MenuInstances::Settings)),
                    Space::new().width(Fill),
                    button(acc_btn_content).on_press(Message::MenuSwitch(MenuInstances::Accounts))
                ]
                .spacing(10)
                .padding(10),
            )
            .width(Fill);

            let back_btn: Element<'_, Message> = button(
                row![crate::icons::back(), text(fl!("back"))]
                    .spacing(5)
                    .align_y(iced::Center),
            )
            .on_press(Message::InstanceConf(InstanceConfMsg::Close))
            .into();

            let (content, show_nav) = match &self.menu {
                Menu::Instance => (self.view_instance_menu(), true),
                Menu::Settings { page } => (self.view_mod_menu(*page), true),
                Menu::Account => (self.view_account_menu(), true),
                Menu::InstanceSettings(menu) => {
                    // find instance
                    (self.view_instance_settings(menu), false)
                }
            };

            let top_element: Element<'_, Message> = if show_nav {
                nav.into()
            } else {
                container(back_btn).padding(10).width(Fill).into()
            };

            let main = column![top_element, content].height(Fill);
            self.toaster
                .view(main, Message::DismissToast, Message::HoverToast)
        }
    }

    fn current_theme(&self) -> Theme {
        let Some(ref fallback) = self.system_theme else {
            return Theme::Light;
        };

        self.settings.resolve_theme(&self.custom_themes, fallback)
    }

    fn theme(&self, _: window::Id) -> Theme {
        self.current_theme()
    }
}
