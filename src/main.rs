#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accounts;
mod action;
mod download_streamer;
mod error;
mod http_cache;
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

use crate::{
    download_streamer::{DownloadProgress, DownloadProgressMessage},
    error::DialogError,
    handlers::{
        accounts::AccountMsg,
        download::{DownloadErrorMsg, DownloadErrorPopup, DownloadMessage},
        download_prep::{DownloadPrep, PrepMessage},
        instance_creation::{InstanceCreationPopup, InstancePopupMessage, ManifestLoadable},
        instance_settings::{InstanceConfMsg, InstanceSettingsMenu},
        instances::{InstanceLoadable, InstanceMsg},
        logging::{self, MCLogger},
        modrinth::{ModrinthMsg, ModrinthState},
        settings::{SettingsMsg, SettingsPage},
    },
    http_cache::{HttpIconCache, HttpIconCacheData},
    icons::{PHOSPHOR_BYTES, PHOSPHOR_FONT},
    instances::{Instance, find_instances},
    io::IoError,
    jarva::{JavaInstall, find_all_javas},
    loaders::{
        fabric_quilt::FabricCache,
        forge::{ForgeErrors, ForgeInstallProgress, InstallEvent},
    },
    modrinth::{ModrinthCategoryUnit, ModrinthIconCache},
    moyang::VersionManifest,
    settings::{AccountStore, Settings},
    stylefns::weakest_button,
    utils::{PAGE_PADDING, PAGE_SPACING, TIGHT_SPACING},
    widgets::toast::{self, Toast},
};

use iced::{
    Center, Element, Fill, Font, Subscription, Task, Theme, clipboard,
    font::{self, Family},
    futures::channel::oneshot,
    task, time,
    widget::{button, column, combo_box, container, image, row, space, text, void},
    window,
};

use indexmap::IndexMap;
use rfd::{MessageButtons, MessageDialog, MessageLevel};

use rustc_hash::FxBuildHasher;
use spdlog::{
    prelude::*,
    sink::{RotatingFileSink, RotationPolicy},
};

use std::{
    cell::RefCell,
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

pub(crate) use accounts::types::*;
pub(crate) mod handlers;
pub(crate) mod loaders;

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
        "java",
        "libraries",
        "assets",
        "instances",
        "logs",
        "themes",
        "versions",
        "log4j_config",
        "cache",
        "cache/modrinth",
    ] {
        std::fs::create_dir_all(data_path.join(path))?;
    }

    Ok(())
}

fn check_mangohud_gamemode() -> (bool, bool) {
    #[cfg(target_os = "linux")]
    {
        (
            which::which("mangohud").is_ok(),
            which::which("gamemoderun").is_ok(),
        )
    }

    #[cfg(not(target_os = "linux"))]
    {
        (false, false)
    }
}

pub static SYSTEM_TIME_ZONE: LazyLock<jiff::tz::TimeZone> =
    LazyLock::new(jiff::tz::TimeZone::system);

pub const DEFAULT_THEME: Theme = Theme::CatppuccinFrappe;

pub static FIRAGO_REGULAR_BYTES: &[u8] = include_bytes!("../assets/fonts/FiraGO-Regular.ttf");
pub static FIRAGO_MEDIUM_BYTES: &[u8] = include_bytes!("../assets/fonts/FiraGO-Medium.ttf");

pub static DEFAULT_FONT: Font = Font {
    family: Family::Name("FiraGO"),
    ..Font::DEFAULT
};
pub static DEFAULT_FONT_MEDIUM: Font = Font {
    family: Family::Name("FiraGO"),
    weight: font::Weight::Medium,
    ..Font::DEFAULT
};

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

    let file_sink = RotatingFileSink::builder()
        .base_path(data_dir.join("logs/launcher.log"))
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
    .font(FIRAGO_REGULAR_BYTES)
    .font(FIRAGO_MEDIUM_BYTES)
    .font(PHOSPHOR_BYTES)
    .default_font(DEFAULT_FONT)
    .run()
}

pub(crate) struct App {
    menu: Menu,
    data_path: PathBuf,
    cache_path: PathBuf,
    settings: Settings,
    modrinth_icon_cache: HttpIconCacheData,
    cached_javas: Option<Vec<JavaInstall>>,
    cached_instances: InstanceLoadable,
    cached_vm: ManifestLoadable<VersionManifest>,
    cached_fabric_versions: ManifestLoadable<FabricCache>,
    cached_quilt_versions: ManifestLoadable<FabricCache>,
    cached_forge_versions: ManifestLoadable<HashMap<String, Vec<String>>>,
    cached_neoforge_versions: ManifestLoadable<HashMap<String, Vec<String>>>,
    cached_modrinth_categories: handlers::modrinth::Loadable<Vec<ModrinthCategoryUnit>>,
    offline_popup: OfflinePopup,
    oauth_popup: OAuthPopup,
    instance_popup: InstanceCreationPopup,
    loggers: HashMap<window::Id, MCLogger>,
    account_store: AccountStore,
    toaster: Vec<Toast>,
    dialog_errors: Vec<DialogError>,
    themes: Vec<Theme>,
    hovered_instance: Option<usize>,
    is_dragging_instances: bool,
    hovered_account: Option<String>,
    download_progress: Option<DownloadProgress>,
    download_cancel: Option<task::Handle>,
    base64_cache: RefCell<HashMap<String, image::Handle>>,
    download_error_popup: DownloadErrorPopup,
    download_prep: Option<DownloadPrep>,
    main_window_id: Option<window::Id>,
    running_instances: HashMap<usize, oneshot::Sender<()>>,
    ferry_anim: iced::Animation<bool>,
    forge_popup: ForgeInstallProgress,
    forge_error_popup: ForgeErrors,
    modrinth_cache_clear_dialog: bool,
    fonts: Option<combo_box::State<Family>>,
    gamemode_available: bool,
    mangohud_available: bool,
}

impl Drop for App {
    fn drop(&mut self) {
        if let Err(e) = self.account_store.save(&self.data_path) {
            error!("failed to save account data on exit: {:?}", e);
        }

        if let Err(e) = self.settings.save(&self.data_path) {
            error!("failed to save settings on exit: {:?}", e);
        }

        if let Err(e) = self
            .modrinth_icon_cache
            .save(&self.cache_path, ModrinthIconCache::FILENAME)
        {
            error!("failed to save modrinth disk cache on exit: {:?}", e);
        }

        if let Some(cache) = self.cached_instances.maybe_get() {
            for (_, instance) in cache.iter() {
                if let Err(e) = instance.metadata.save(&instance.path) {
                    error!(
                        "failed to save instance metadata for instance path: {:?}, err: {:?}",
                        &instance.path, e
                    );
                }
            }
        }

        info!("Goodbye!");
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    MenuSwitch(MenuInstances),
    SettingsMsg(SettingsMsg),
    OAuth(OAuthMessage),
    InstancePopup(InstancePopupMessage),
    InstanceConf(InstanceConfMsg),
    InstanceMsg(InstanceMsg),
    AnimationTick,
    OfflinePopup(OfflinePopupMessage),
    ClipboardCopy(String),
    ClipboardResult(Result<(), clipboard::Error>),
    DismissToast(usize),
    InstancesScanned(Result<IndexMap<usize, Instance, FxBuildHasher>, Arc<IoError>>),
    JavasRefreshed(Vec<JavaInstall>),
    Download(DownloadMessage),
    DownloadProgress(DownloadProgressMessage),
    DownloadErrors(DownloadErrorMsg),
    PrepMessage(PrepMessage),
    Account(AccountMsg),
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
    DismissDialogError,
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
    fn new(data_path: PathBuf, root_existed: bool) -> (Self, Task<Message>) {
        let mut errors: Vec<DialogError> = Vec::new();
        let cache_path = data_path.join("cache");

        let settings = match Settings::load(&data_path).map_err(Arc::new) {
            Ok(settings) => settings,
            Err(e) => {
                if root_existed {
                    errors.push(DialogError::Settings(e));
                }
                Settings::default()
            }
        };

        let account_store = match AccountStore::load(&data_path).map_err(Arc::new) {
            Ok(account_store) => account_store,
            Err(e) => {
                if root_existed {
                    errors.push(DialogError::AccountData(e));
                }
                AccountStore::default()
            }
        };

        let modrinth_icon_cache =
            match HttpIconCacheData::load(&cache_path, ModrinthIconCache::FILENAME)
                .map_err(Arc::new)
            {
                Ok(modrinth_icon_cache) => modrinth_icon_cache,
                Err(e) => {
                    if root_existed {
                        errors.push(DialogError::ModrinthIconCache(e));
                    }
                    HttpIconCacheData::default()
                }
            };

        localize::localize();
        localize::set_locale(&settings.locale);

        let instances_dir = data_path.join("instances");

        let (id, open) = window::open(window::Settings {
            min_size: Some(iced::Size::new(700.0, 600.0)),
            size: iced::Size::new(950.0, 700.0),
            ..Default::default()
        });

        let tasks = [
            open.discard(),
            Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || {
                        find_instances(&instances_dir).map_err(Arc::new)
                    })
                    .await
                    .unwrap()
                },
                Message::InstancesScanned,
            ), // scan instances
            Task::perform(
                async { tokio::task::spawn_blocking(find_all_javas).await.unwrap() },
                Message::JavasRefreshed,
            ), // find javas
            iced::font::list().map(|r| Message::SettingsMsg(SettingsMsg::FontsLoaded(r))),
        ];

        let ferry_anim = iced::Animation::new(false)
            .easing(iced::animation::Easing::EaseOut)
            .quick();

        let (mangohud_available, gamemode_available) = check_mangohud_gamemode();

        let mut theme_vec = Theme::ALL.to_vec();
        match themes::load_custom_themes(&data_path).map_err(Arc::new) {
            Ok(custom_themes) => theme_vec.extend(custom_themes),
            Err(e) => {
                errors.push(DialogError::Theme(e));
            }
        };

        let app = Self {
            menu: Menu::Instance,
            data_path,
            cache_path,
            settings,
            modrinth_icon_cache,
            cached_javas: None,
            cached_instances: InstanceLoadable::NotAsked,
            cached_vm: ManifestLoadable::NotAsked,
            cached_fabric_versions: ManifestLoadable::NotAsked,
            cached_quilt_versions: ManifestLoadable::NotAsked,
            cached_forge_versions: ManifestLoadable::NotAsked,
            cached_neoforge_versions: ManifestLoadable::NotAsked,
            cached_modrinth_categories: handlers::modrinth::Loadable::NotAsked,
            offline_popup: OfflinePopup::default(),
            oauth_popup: OAuthPopup::default(),
            instance_popup: InstanceCreationPopup::new(),
            loggers: HashMap::new(),
            account_store,
            toaster: Vec::new(),
            dialog_errors: errors,
            themes: theme_vec,
            hovered_instance: None,
            is_dragging_instances: false,
            hovered_account: None,
            download_progress: None,
            download_cancel: None,
            base64_cache: RefCell::new(HashMap::new()),
            download_error_popup: DownloadErrorPopup::default(),
            download_prep: None,
            main_window_id: Some(id),
            running_instances: HashMap::new(),
            ferry_anim,
            forge_popup: ForgeInstallProgress::default(),
            forge_error_popup: ForgeErrors::default(),
            modrinth_cache_clear_dialog: false,
            fonts: None,
            mangohud_available,
            gamemode_available,
        };

        (app, Task::batch(tasks))
    }

    fn subscription(&self) -> Subscription<Message> {
        let now = time::Instant::now();

        let window_close = window::close_events().map(Message::WindowCloseRequested);

        let mut subs = vec![window_close];

        if self.ferry_anim.is_animating(now) {
            subs.push(
                time::every(time::Duration::from_secs_f32(0.05)).map(|_| Message::AnimationTick),
            )
        }

        if let Menu::InstanceSettings(menu) = &self.menu
            && menu.delete.is_animating(now)
        {
            subs.push(
                time::every(time::Duration::from_secs_f32(0.5)).map(|_| Message::AnimationTick),
            )
        }

        Subscription::batch(subs)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // peel your eyes

        match message {
            Message::MenuSwitch(instances) => return self.switch_menu(instances),
            Message::OAuth(msg) => return self.auth_handler(msg).map(Message::OAuth),
            Message::InstancePopup(msg) => return self.instance_handler(msg),
            Message::InstanceConf(msg) => return self.instance_settings_handler(msg),
            Message::ModrinthMsg(msg) => return self.handle_modrinth_message(msg),
            Message::InstanceMsg(msg) => return self.instance_msg_handler(msg),
            Message::SettingsMsg(msg) => {
                return self.settings_msg_handler(msg).map(Message::SettingsMsg);
            }
            Message::AnimationTick => {}
            Message::OfflinePopup(msg) => return self.offline_handler(msg),
            Message::DismissToast(idx) => {
                self.toaster.remove(idx);
            }
            Message::ClipboardCopy(text) => {
                return clipboard::write(text).map(Message::ClipboardResult);
            }
            Message::ClipboardResult(r) => match r {
                Ok(_) => {
                    self.toaster.push(Toast::success(fl!("clipboard-copied")));
                }
                Err(e) => {
                    spdlog::error!("failed to copy text to clipboard: {:?}", e);
                }
            },
            Message::InstancesScanned(result) => match result {
                Ok(mut list) => {
                    list.sort_by_key(|_, i| i.metadata.index);
                    self.cached_instances = InstanceLoadable::Loaded(list);
                }
                Err(e) => {
                    error!("failed to scan instances: {:?}", e);
                    self.cached_instances = InstanceLoadable::Failed(e);
                }
            },
            Message::JavasRefreshed(javas) => {
                self.cached_javas = Some(javas);
            }
            Message::Download(msg) => return self.download_message_handler(msg),
            Message::DownloadProgress(msg) => return self.download_progress_handler(msg),
            Message::DownloadErrors(msg) => match msg {
                DownloadErrorMsg::ShowDetails(t) => self.download_error_popup.show_details = t,
                DownloadErrorMsg::Cancel => {
                    self.download_error_popup = DownloadErrorPopup::default()
                }
            },
            Message::PrepMessage(msg) => return self.prep_message_handler(msg),
            Message::Account(msg) => return self.handle_account_msg(msg),
            Message::WindowCloseRequested(id) => {
                if self.main_window_id == Some(id) {
                    return iced::exit();
                }

                let Some((id, _)) = self.loggers.iter().find(|a| a.0 == &id) else {
                    return Task::none();
                };

                let id_clone = *id;

                self.loggers.remove(&id_clone);

                return window::close(id_clone);
            }
            Message::ForgeInstall(msg) => return self.handle_forge_install(msg),
            Message::Logging { window, event } => return self.handle_logging(window, event),
            Message::FerryToggle(hovered) => {
                self.ferry_anim.go_mut(hovered, time::Instant::now());
            }
            Message::OpenLink(url) => {
                let _ = open::that_in_background(&url);
                self.toaster.push(Toast::info(fl!("open-link")));
            }
            Message::OpenPath(path) => {
                let _ = open::that_in_background(&path);
            }
            Message::DismissDialogError => {
                // Just in Case
                if !self.dialog_errors.is_empty() {
                    self.dialog_errors.remove(0);
                }
            }
        }
        Task::none()
    }

    fn switch_menu(&mut self, target: MenuInstances) -> Task<Message> {
        // another match...
        match target {
            MenuInstances::Instance => {
                self.menu = Menu::Instance;
                if self.cached_instances.not_asked() {
                    let instances_dir = self.data_path.join("instances");
                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || {
                                find_instances(&instances_dir).map_err(Arc::new)
                            })
                            .await
                            .unwrap()
                        },
                        Message::InstancesScanned,
                    );
                }
            }
            MenuInstances::Settings => {
                self.menu = Menu::Settings {
                    page: SettingsPage::General,
                };
            }
            MenuInstances::Accounts => self.menu = Menu::Account,
        }
        Task::none()
    }

    fn construct_account_btn_content(&self) -> Element<'_, Message> {
        if let Some(account) = self.active_account() {
            row![
                self.base64_to_image_handle(&account.skin.head)
                    .map(|handle| Element::from(image(handle).width(20).height(20)))
                    .unwrap_or(self.get_thinking_icon(20.0, 20.0).map(iced::never)),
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
                .maybe_get()
                .and_then(|c| c.get(&state.instance_id))
            else {
                error!(
                    "failed to get instance for logging: inst:{}",
                    state.instance_id
                );
                return void().into();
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
            Menu::Rinth(state) => self.view_modrinth(state),
        };

        let nav_btn = |icon, txt, message, selected| {
            button(row![icon, text(txt)].spacing(TIGHT_SPACING).align_y(Center))
                .on_press(message)
                .style(if selected {
                    button::primary
                } else {
                    weakest_button
                })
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
                crate::icons::arrow_left(),
                fl!("navbar-instances"),
                Message::InstanceConf(InstanceConfMsg::Close),
            )),
            Menu::Rinth(_) => back_btn(
                crate::icons::arrow_left(),
                fl!("inst-settings-back-title"),
                Message::ModrinthMsg(ModrinthMsg::Close),
            )
            .into(),
            _ => row![
                nav_btn(
                    crate::icons::instances(),
                    fl!("navbar-instances"),
                    Message::MenuSwitch(MenuInstances::Instance),
                    matches!(self.menu, Menu::Instance)
                ),
                nav_btn(
                    crate::icons::settings(),
                    fl!("navbar-settings"),
                    Message::MenuSwitch(MenuInstances::Settings),
                    matches!(self.menu, Menu::Settings { .. })
                ),
                space::horizontal(),
                button(self.construct_account_btn_content())
                    .on_press(Message::MenuSwitch(MenuInstances::Accounts))
                    .style(if matches!(self.menu, Menu::Account) {
                        button::primary
                    } else {
                        weakest_button
                    })
            ]
            .spacing(PAGE_SPACING)
            .into(),
        })
        .padding(PAGE_PADDING)
        .width(Fill);
        let main = column![navbar, content].height(Fill);

        let error_dialog_view = self.view_dialog_errors(main);
        let download_dialog_view = self.overlay_download_dialogs(error_dialog_view);
        let view = self.view_modrinth_cache_clear_dialog(download_dialog_view);

        toast::manager(
            view,
            &self.toaster,
            Message::DismissToast,
            toast::Settings {
                close_icon: char::from_u32(0xE4F6).unwrap(),
                close_size: 20.8,
                close_font: PHOSPHOR_FONT,
                text_size: 14.0,
                text_font: Font::DEFAULT,
            },
        )
        .into()
    }

    fn current_theme(&self) -> Theme {
        self.settings.resolve_theme(&self.themes, &DEFAULT_THEME)
    }

    fn theme(&self, _: window::Id) -> Theme {
        self.current_theme()
    }

    fn title(&self, id: window::Id) -> String {
        if let Some(state) = self.loggers.get(&id) {
            let Some(inst) = self
                .cached_instances
                .maybe_get()
                .and_then(|c| c.get(&state.instance_id))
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
            // make the title dynamic :)
            let suffix = match &self.menu {
                Menu::Instance => fl!("navbar-instances"),
                Menu::Settings { .. } => fl!("navbar-settings"),
                Menu::Account => fl!("navbar-accounts"),
                Menu::InstanceSettings(state) => {
                    if let Some(inst) = self
                        .cached_instances
                        .maybe_get()
                        .and_then(|c| c.get(&state.instance_id))
                    {
                        state.title(&inst)
                    } else {
                        return String::new();
                    }
                }
                Menu::Rinth(state) => state.title(),
            };

            format!("RustyLauncher • {suffix}")
        }
    }
}
