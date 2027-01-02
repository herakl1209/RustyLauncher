#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod accounts;
mod action;
mod argument_presets;
mod content_reader;
mod download_streamer;
mod ely_patch;
mod error;
mod http_cache;
mod icons;
mod java;
mod launch;
mod loadable;
mod loaders;
mod localize;
mod minecraft_logger;
mod modal;
mod modrinth;
mod mojang;
mod profiles;
mod screen;
mod settings;
mod stylefns;
mod themes;
mod widgets;

use crate::{
    accounts::{Account, AccountData, OAuthStepMessage},
    action::Action,
    argument_presets::ArgumentPreset,
    content_reader::{Content, ContentType},
    download_streamer::{DownloadEntry, DownloadProgress, DownloadRequest, download_entries},
    ely_patch::{AuthlibInjector, authlib_injector_path, ely_authlib_path},
    error::Error,
    http_cache::{CachedToDisk, HttpCache},
    icons::LUCIDE_BYTES,
    launch::{LaunchArgs, NATIVES_DIR},
    loadable::Loadable,
    loaders::{
        fabric_quilt::{self, FabricCache},
        forge_neoforge,
    },
    modal::{Modal, ModalQueue, error::ErrorTitle},
    modrinth::{ModrinthCategory, ModrinthProjectType, ModrinthVersion},
    mojang::{JAVA_PRODUCT_URL, JavaProducts, VersionDetail, VersionManifest},
    profiles::{
        ContentList, Loader, LoaderInstall, MINECRAFT_DIR, Profile, UseElyPatch, create_profile,
        find_profiles, watch_profile_content,
    },
    screen::Screen,
    settings::{DownloadJava, Settings, SidebarPlacement},
    stylefns::{
        ITEM_PADDING, ITEM_SPACING, PAGE_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING,
        TOOLTIP_GAP, TOOLTIP_PADDING, backdrop, modal_style, popover_btn, split_sidebar_style,
        weakest_button, weakest_container,
    },
    toaster::Toast,
};

use fern::colors::{Color, ColoredLevelConfig};
use iced::{
    Backend, Center, Fill, Font,
    Length::Fit,
    PowerPreference, Size, Subscription, Task, Theme, Widget, backend, clipboard,
    font::{self, Family},
    futures::{StreamExt, channel::oneshot},
    keyboard, padding, task, time,
    widget::{
        self, center, column, combo_box, container, image, opaque,
        operation::{focus_next, focus_previous},
        popover, right, row, rule, scrollable, space, stack, text, void,
    },
    window,
};

use iced_split::vertical_split;
use icu::experimental::compactdecimal::CompactDecimalFormatter;
use rustc_hash::FxHashSet;
use sweeten::{button, widget::list};

use sysinfo::System;
use uuid::Uuid;
use which::which;

use fs_err::tokio as fs;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
    time::SystemTime,
};

pub static DATA_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let data_dir = dirs::data_dir().unwrap().join("RustyLauncher").into();
    _ = std::fs::create_dir(&data_dir);
    data_dir
});

pub static PROFILES_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let profiles_dir = DATA_DIR.join("profiles").into();
    _ = std::fs::create_dir(&profiles_dir);
    profiles_dir
});

pub static LIBRARIES_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let libraries_dir = DATA_DIR.join("libraries").into();
    _ = std::fs::create_dir(&libraries_dir);
    libraries_dir
});

pub static ASSETS_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let assets_dir = DATA_DIR.join("assets").into();
    _ = std::fs::create_dir(&assets_dir);
    assets_dir
});

pub static ASSETS_INDEX_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let assets_index_dir = ASSETS_DIR.join("indexes").into();
    _ = std::fs::create_dir(&assets_index_dir);
    assets_index_dir
});

pub static ASSETS_OBJECTS_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let assets_objects_dir = ASSETS_DIR.join("objects").into();
    _ = std::fs::create_dir(&assets_objects_dir);
    assets_objects_dir
});

pub static JAVA_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let java_dir = DATA_DIR.join("java").into();
    _ = std::fs::create_dir(&java_dir);
    java_dir
});

pub static LOGS_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let logs_dir = DATA_DIR.join("logs").into();
    _ = std::fs::create_dir(&logs_dir);
    logs_dir
});

pub static THEMES_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let themes_dir = DATA_DIR.join("themes").into();
    _ = std::fs::create_dir(&themes_dir);
    themes_dir
});

pub static VERSIONS_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let versions_dir = DATA_DIR.join("versions").into();
    _ = std::fs::create_dir(&versions_dir);
    versions_dir
});

pub static CACHE_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let cache_dir = DATA_DIR.join("cache").into();
    _ = std::fs::create_dir(&cache_dir);
    cache_dir
});

pub static SANDBOX_HOME_DIR: LazyLock<Arc<Path>> = LazyLock::new(|| {
    let sandbox_home_dir = DATA_DIR.join("sandbox-home").into();
    _ = std::fs::create_dir(&sandbox_home_dir);
    sandbox_home_dir
});

pub static GEIST_BYTES: &[u8] = include_bytes!("../assets/fonts/Geist.ttf");
pub static GEIST_FONT: Font = Font {
    family: font::Family::Name("Geist"),
    ..Font::DEFAULT
};

pub static GEIST_MONO_BYTES: &[u8] = include_bytes!("../assets/fonts/GeistMono.ttf");
pub static GEIST_MONO_FONT: Font = Font {
    family: font::Family::Name("Geist Mono"),
    ..Font::MONOSPACE
};

const APP_ID: &str = "page.codeberg.rustylauncher.RustyLauncher";

pub const META_SERVER: &str = match option_env!("META_SERVER") {
    Some(server) => server,
    None => "https://rustylauncher.codeberg.page/meta",
};

fn main() -> iced::Result {
    use owo_colors::OwoColorize;

    let lock_file = fs_err::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(DATA_DIR.join(".lock"))
        .unwrap();

    match lock_file.try_lock() {
        Ok(_) => {}
        Err(std::fs::TryLockError::WouldBlock) => panic!("i am already running!!"),
        Err(std::fs::TryLockError::Error(e)) => {
            panic!("failed to acquire file lock to run: {:?}", e)
        }
    };

    if modrinth_sandbox::helper::run_default().is_ok_and(|b| b == true) {
        return Ok(());
    };

    let colors = ColoredLevelConfig::new()
        .error(Color::BrightRed)
        .warn(Color::Yellow)
        .info(Color::BrightGreen)
        .debug(Color::BrightBlue);

    fern::Dispatch::new()
        .format(move |out, message, record| {
            out.finish(format_args!(
                "[{} {} {}] {}",
                humantime::format_rfc3339_seconds(SystemTime::now()).dimmed(),
                colors.color(record.level()),
                record.target().dimmed(),
                message
            ))
        })
        .level(log::LevelFilter::Off)
        .level_for("rustylauncher", log::LevelFilter::Info)
        .chain(std::io::stderr())
        .chain(fern::DateBased::new(
            LOGS_DIR.join("rustylauncher-"),
            "%d-%m-%Y.log",
        ))
        .apply()
        .unwrap();

    let settings = Settings::fetch();
    let hardware_acceleration_enabled = settings
        .as_ref()
        .map(|settings| settings.use_hardware_acceleration)
        .unwrap_or(true);

    iced::daemon(move || App::new(settings.clone()), App::update, App::view)
        .title(App::title)
        .theme(App::theme)
        .subscription(App::subscription)
        .scale_factor(App::scale_factor)
        .settings(iced::Settings {
            power_preference: PowerPreference::HighPerformance,
            backend: if hardware_acceleration_enabled {
                Backend::Hardware(backend::Api::Best)
            } else {
                Backend::Software
            },
            id: Some(APP_ID.into()),
            ..Default::default()
        })
        .fonts([GEIST_BYTES, GEIST_MONO_BYTES, LUCIDE_BYTES])
        .default_font(GEIST_FONT)
        .run()
}

pub struct App {
    screen: Screen,
    modal: Option<Modal>,
    modal_queue: ModalQueue,
    settings: Settings,
    http_cache: HttpCache,
    http_client: reqwest::Client,
    cached_java_installations: Option<Vec<java::Install>>,
    cached_java_products: Loadable<JavaProducts>,
    cached_profiles: Loadable<profiles::Cache>,
    cached_version_manifest: Loadable<VersionManifest>,
    cached_loaders: loaders::Cache,
    cached_modrinth_categories: Loadable<Vec<ModrinthCategory>>,
    account_data: AccountData,
    cached_account_skins: HashMap<Uuid, image::Handle>,
    cached_argument_presets: Loadable<Vec<ArgumentPreset>>,
    cached_path_binaries: FxHashSet<String>,
    patched_authlib_versions: Option<Vec<ely_patch::PatchedVersion>>,
    authlib_injector: Option<AuthlibInjector>,
    toaster: Vec<(widget::Id, Toast)>,
    locale: String,
    theme: Theme,
    custom_themes: Vec<Theme>,
    prep_download_handle: Option<task::Handle>,
    download: Option<Download>,
    download_requests: HashMap<usize, DownloadRequest>,
    next_download_id: usize,
    main_window_id: window::Id,
    running_profiles: HashMap<usize, oneshot::Sender<()>>,
    minecraft_loggers: HashMap<window::Id, minecraft_logger::Logger>,
    fonts: Option<combo_box::State<Family>>,
    monospace_font: Font,
    system: Option<System>,
    oauth_handle: Option<(task::Handle, oneshot::Sender<()>)>,
    scanning_content: FxHashSet<PathBuf>,
    compact_decimal_formatter: Option<CompactDecimalFormatter>,
    update_check_handle: Option<task::Handle>,
    profiles_deleting: HashSet<usize>,
    account_menu_popped: bool,
}

pub struct Download {
    pub id: usize,
    pub progress: DownloadProgress,
    pub handle: task::Handle,
}

impl Drop for App {
    fn drop(&mut self) {
        if let Err(e) = self.settings.save() {
            log::error!("failed to save settings on exit: {:?}", e);
        };

        if let Err(e) = self.account_data.save() {
            log::error!("failed to save account data on exit: {:?}", e);
        }

        if let Err(e) = self.http_cache.save() {
            log::error!("failed to save http cache metadata on exit: {:?}", e);
        }

        if let Some(settings_save_id) = (match &self.screen {
            Screen::ProfileSettings(screen::ProfileSettings { profile_id, .. }) => Some(profile_id),
            Screen::Modrinth(screen::Modrinth { profile_id, .. }) => Some(profile_id),
            _ => None,
        }) && let Some(profile) = self
            .cached_profiles
            .maybe_get()
            .and_then(|c| c.get(settings_save_id))
        {
            if let Err(e) = profile
                .settings
                .save(&profiles::Settings::path(&profile.path))
            {
                log::error!(
                    "failed to save profile settings for profile path {:?}, error: {:?}",
                    &profile.path,
                    e
                );
            }
        }

        if let Some(cache) = self.cached_profiles.maybe_get() {
            for (_, profile) in cache.iter() {
                if let Err(e) = profile
                    .metadata
                    .save(&profiles::Metadata::path(&profile.path))
                {
                    log::error!(
                        "failed to save instance metadata for profile path: {:?}, err: {:?}",
                        &profile.path,
                        e
                    );
                }
            }
        }

        log::info!("exiting...");
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    NavbarScreen(NavbarScreen),
    PopAccountMenu,
    CloseAccountMenu,
    SelectedAccount(Uuid),
    ProfileSettings(screen::profile_settings::Message),
    ProfileSettingsSaved(Result<(), Error>),
    MovedProfileToTrash {
        id: usize,
        result: Result<(), Error>,
    },
    Profiles(screen::profiles::Message),
    Settings(screen::settings::Message),
    Accounts(screen::accounts::Message),
    ProfileCreated(Result<Profile, Error>),
    ProfileVersionDetailRead {
        id: usize,
        result: Result<VersionDetailRead, Error>,
    },
    ProfileNativesExtracted {
        id: usize,
        version_detail: mojang::VersionDetail,
        result: Result<(), Error>,
    },
    ProfileExited {
        id: usize,
        result: Result<(), Error>,
    },
    AnimationTick,
    ProfilesScanned(Result<profiles::Cache, Error>),
    JavaInstallationsScanned(Vec<java::Install>),
    ReceivedJavaProducts(Result<(JavaProducts, CachedToDisk), Error>),
    ManifestLoaded(mojang::ManifestLoaded),
    DownloadEntriesReceived {
        id: usize,
        result: Box<Result<Vec<DownloadEntry>, Error>>,
    },
    DownloadProgress(download_streamer::Message),
    DownloadFinished,
    MinecraftLogger {
        window: window::Id,
        message: minecraft_logger::Message,
    },
    MinecraftLogsUploaded {
        window: window::Id,
        result: Result<minecraft_logger::UploadResponse, Error>,
    },
    WindowCloseRequested(window::Id),
    WindowResized {
        id: window::Id,
        size: Size,
    },
    Modrinth(screen::modrinth::Message),
    ModrinthCategories(Result<Vec<ModrinthCategory>, Error>),
    FontsLoaded(Result<Vec<Family>, font::Error>),
    Modal(modal::Message),
    FocusNext,
    FocusPrevious,
    AccountDataSaved(Result<(), Error>),
    OAuthStep(OAuthStepMessage),
    RefreshAccounts,
    AccountRefreshed {
        launcher_uuid: Uuid,
        result: Result<Account, Error>,
    },
    ReceivedSkinUrl {
        launcher_uuid: Uuid,
        result: Result<String, Error>,
    },
    ReceivedSkin {
        launcher_uuid: Uuid,
        hash: String,
        result: Result<CachedToDisk, Error>,
    },
    ProfileFolderChanges {
        profile_id: usize,
        event: notify::Event,
    },
    ProfileContentScanned {
        profile_id: usize,
        content_type: ContentType,
        path: PathBuf,
        result: Result<Vec<Content>, Error>,
    },
    ReceivedArgumentPresets(Result<Vec<ArgumentPreset>, Error>),
    ReceivedPathResult {
        bin: String,
        exists: bool,
    },
    ReceivedPatchedAuthlibVersions(Result<(Vec<ely_patch::PatchedVersion>, CachedToDisk), Error>),
    ReceivedAuthlibInjector(Result<(AuthlibInjector, CachedToDisk), Error>),
    EvictedHttpCacheEntry(String),
    EvictedAllHttpCacheEntries,
    DismissToast(widget::Id),
    CheckedForUpdates(Result<Vec<ModrinthVersion>, Error>),
    MovedContentToTrash(Result<(), Error>),
    SidebarDrag(f32),
    ProfileMetadataSaved(Result<(), Error>),
    ProfileRinthDownloadTaskDone(Result<(), Error>),
}

#[derive(Debug, Clone, Copy)]
pub enum NavbarScreen {
    Profiles,
    Settings,
    Accounts,
}

#[derive(Debug, Clone)]
pub enum VersionDetailRead {
    Continue(mojang::VersionDetail),
    DownloadPatchedAuthlib(String),
    DownloadAuthlibInjector,
}

enum Instruction {
    Profiles(screen::profiles::Instruction),
    Settings(screen::settings::Instruction),
    Accounts(screen::accounts::Instruction),
    ProfileSettings(screen::profile_settings::Instruction),
    Modrinth(screen::modrinth::Instruction),
    Modal(modal::Instruction),
    MinecraftLogger {
        window: window::Id,
        instruction: minecraft_logger::Instruction,
    },
}

pub const SIDEBAR_MINIMUM_SPLIT: f32 = 0.3;

impl App {
    fn new(settings: Result<Settings, Error>) -> (Self, Task<Message>) {
        let system_locale = localize::localize().language.as_str().to_owned();

        let mut icu_locale = system_locale.parse::<icu::locale::Locale>().ok();

        let mut modal_queue = ModalQueue::default();

        let settings = match settings {
            Ok(settings) => settings,
            Err(error) => {
                log::error!("failed to load settings: {:?}", error);

                modal_queue.push(Modal::Error {
                    title: ErrorTitle::FetchSettings,
                    error,
                });
                Settings::default()
            }
        };

        if let Some(locale) = settings.locale.as_ref() {
            icu_locale = locale.parse::<icu::locale::Locale>().ok();
            localize::set_locale(locale);
        };

        let account_data = match AccountData::fetch() {
            Ok(account_data) => account_data,
            Err(error) => {
                log::error!("failed to load account data: {:?}", error);

                modal_queue.push(Modal::Error {
                    title: ErrorTitle::FetchAccountData,
                    error,
                });
                AccountData::default()
            }
        };

        let http_cache = match HttpCache::load() {
            Ok(http_cache) => http_cache,
            Err(error) => {
                log::error!("failed to load HttpCache meta: {:?}", error);

                modal_queue.push(Modal::Error {
                    title: ErrorTitle::FetchCache,
                    error,
                });
                HttpCache::default()
            }
        };

        let (main_window_id, open_main_window) = window::open(window::Settings {
            min_size: Some(Size::new(700.0, 600.0)),
            size: Size::new(settings.window_size.width, settings.window_size.height),
            ..Default::default()
        });

        let custom_themes = match themes::load_custom_themes() {
            Ok(custom_themes) => custom_themes,
            Err(error) => {
                modal_queue.push(Modal::Error {
                    title: ErrorTitle::LoadThemes,
                    error,
                });
                Vec::new()
            }
        };
        let chosen_theme = settings.appearance.theme.to_iced_theme(&custom_themes);

        let chosen_locale = if let Some(locale) = settings.locale.clone() {
            locale
        } else {
            system_locale
        };

        let monospace_font = settings
            .appearance
            .monospace_font
            .as_ref()
            .map_or(GEIST_MONO_FONT, |f| Font::with_family(f.as_str()));

        let mut system = System::new().ok();

        if let Some(system) = system.as_mut() {
            system.refresh_memory()
        };

        let mut this = Self {
            screen: Screen::Profiles,
            modal: modal_queue.next(),
            modal_queue,
            settings,
            http_client: reqwest::ClientBuilder::new()
                .user_agent(format!("RustyLauncher/{}", env!("CARGO_PKG_VERSION")))
                .build()
                .unwrap(),
            http_cache,
            cached_java_installations: None,
            cached_java_products: Loadable::Loading,
            cached_profiles: Loadable::Loading,
            cached_version_manifest: Loadable::NotAsked,
            cached_loaders: loaders::Cache::new(),
            cached_modrinth_categories: Loadable::NotAsked,
            cached_argument_presets: Loadable::NotAsked,
            cached_path_binaries: FxHashSet::default(),
            patched_authlib_versions: None,
            authlib_injector: None,
            account_data,
            cached_account_skins: HashMap::new(),
            toaster: Vec::new(),
            locale: chosen_locale,
            theme: chosen_theme,
            custom_themes,
            download: None,
            download_requests: HashMap::new(),
            next_download_id: 0,
            prep_download_handle: None,
            main_window_id,
            running_profiles: HashMap::new(),
            minecraft_loggers: HashMap::new(),
            fonts: None,
            monospace_font,
            system,
            oauth_handle: None,
            scanning_content: FxHashSet::default(),
            compact_decimal_formatter: icu_locale.and_then(|icu_locale| {
                CompactDecimalFormatter::try_new_short(icu_locale.into(), Default::default()).ok()
            }),
            update_check_handle: None,
            profiles_deleting: HashSet::new(),
            account_menu_popped: false,
        };

        let account_refresh_tasks = this.update(Message::RefreshAccounts);
        let (ely_client, authlib_client) = (this.http_client.clone(), this.http_client.clone());

        let ely_patch_hash = HttpCache::hash(ely_patch::PATCH_URL);
        let original_ely_patch_entry = this.http_cache.0.get(&ely_patch_hash).cloned();

        let authlib_injector_hash = HttpCache::hash(ely_patch::AUTHLIB_INJECTOR_URL);
        let original_authlib_injector_entry =
            this.http_cache.0.get(&authlib_injector_hash).cloned();

        let fetch_java_products_task = this.fetch_java_products();

        (
            this,
            Task::chain(
                open_main_window.discard(),
                Task::batch([
                    Task::perform(
                        async move { tokio::task::spawn_blocking(move || find_profiles()).await? },
                        Message::ProfilesScanned,
                    ),
                    Task::perform(java::scan_directories(), Message::JavaInstallationsScanned),
                    Task::perform(
                        async move {
                            let cached_to_disk = HttpCache::cache_to_disk(
                                original_ely_patch_entry,
                                ely_patch::PATCH_URL,
                                |bytes| Ok(bytes),
                                &ely_client,
                            )
                            .await?;

                            let patched_versions = fs::read_to_string(&cached_to_disk.path).await?;
                            let patched_versions: Vec<ely_patch::PatchedVersion> =
                                serde_json::from_str(&patched_versions)?;

                            Ok((patched_versions, cached_to_disk))
                        },
                        Message::ReceivedPatchedAuthlibVersions,
                    ),
                    Task::perform(
                        async move {
                            let cached_to_disk = HttpCache::cache_to_disk(
                                original_authlib_injector_entry,
                                ely_patch::AUTHLIB_INJECTOR_URL,
                                |bytes| Ok(bytes),
                                &authlib_client,
                            )
                            .await?;

                            let authlib_injector = fs::read_to_string(&cached_to_disk.path).await?;
                            let authlib_injector: AuthlibInjector =
                                serde_json::from_str(&authlib_injector)?;

                            Ok((authlib_injector, cached_to_disk))
                        },
                        Message::ReceivedAuthlibInjector,
                    ),
                    fetch_java_products_task,
                    font::list().map(Message::FontsLoaded),
                    account_refresh_tasks,
                ]),
            ),
        )
    }

    fn fetch_java_products(&self) -> Task<Message> {
        let client = self.http_client.clone();

        let hash = HttpCache::hash(JAVA_PRODUCT_URL);
        let original_entry = self.http_cache.0.get(&hash).cloned();

        Task::perform(
            async move {
                let cached_to_disk = HttpCache::cache_to_disk(
                    original_entry,
                    JAVA_PRODUCT_URL,
                    |bytes| Ok(bytes),
                    &client,
                )
                .await?;

                let java_products = fs::read_to_string(&cached_to_disk.path).await?;
                let java_products: JavaProducts = serde_json::from_str(&java_products)?;

                Ok((java_products, cached_to_disk))
            },
            Message::ReceivedJavaProducts,
        )
    }

    fn subscription(&self) -> Subscription<Message> {
        let window_close = window::close_events().map(Message::WindowCloseRequested);

        let window_resize =
            window::resize_events().map(|(id, size)| Message::WindowResized { id, size });

        let keybinds = if self.modal.is_some() {
            Subscription::none()
        } else if let Screen::Modrinth(_) = &self.screen {
            keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key,
                    physical_key,
                    modifiers,
                    ..
                } => {
                    screen::Modrinth::keybinds(key, physical_key, modifiers).map(Message::Modrinth)
                }
                _ => None,
            })
        } else if let Screen::ProfileSettings(_) = &self.screen {
            keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key,
                    physical_key,
                    modifiers,
                    ..
                } => screen::ProfileSettings::keybinds(key, physical_key, modifiers)
                    .map(Message::ProfileSettings),
                _ => None,
            })
        } else {
            Subscription::none()
        };

        let tab_keybind = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Tab),
                modifiers,
                ..
            } => {
                if modifiers.shift() {
                    Some(Message::FocusPrevious)
                } else {
                    Some(Message::FocusNext)
                }
            }
            _ => None,
        });

        let account_refresh_subscription =
            time::every(time::minutes(30)).map(|_| Message::RefreshAccounts);

        let profile_content_subscriptions: Subscription<Message> =
            if let Some(profiles) = self.cached_profiles.maybe_get() {
                Subscription::batch(profiles.iter().filter_map(|(profile_id, profile)| {
                    if self.profiles_deleting.contains(profile_id) {
                        return None;
                    };

                    let minecraft_dir = profile.path.join(MINECRAFT_DIR);
                    let profile_id = *profile_id;

                    Some(Subscription::run_with(
                        (profile_id, minecraft_dir),
                        |(profile_id, minecraft_dir)| {
                            let profile_id = profile_id.clone();

                            watch_profile_content(minecraft_dir.clone()).map(move |event| {
                                Message::ProfileFolderChanges {
                                    profile_id: profile_id.clone(),
                                    event,
                                }
                            })
                        },
                    ))
                }))
            } else {
                Subscription::none()
            };

        Subscription::batch([
            window_close,
            window_resize,
            keybinds,
            tab_keybind,
            account_refresh_subscription,
            profile_content_subscriptions,
        ])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // peel your eyes

        match message {
            Message::NavbarScreen(screen) => match screen {
                NavbarScreen::Profiles => self.screen = Screen::Profiles,
                NavbarScreen::Settings => {
                    self.screen = Screen::Settings(screen::Settings::new(
                        self.settings.appearance.scale_factor,
                        self.custom_themes.clone(),
                    ));
                }
                NavbarScreen::Accounts => {
                    self.account_menu_popped = false;
                    self.screen = Screen::Accounts(screen::Accounts::new())
                }
            },
            Message::PopAccountMenu => {
                self.account_menu_popped = true;
            }
            Message::CloseAccountMenu => {
                self.account_menu_popped = false;
            }
            Message::SelectedAccount(uuid) => {
                self.account_menu_popped = false;
                self.account_data.primary_account = Some(uuid)
            }
            Message::ProfileSettings(profile_settings_message) => {
                let Screen::ProfileSettings(screen) = &mut self.screen else {
                    return Task::none();
                };

                let Some(mut profile) = self
                    .cached_profiles
                    .maybe_get_mut()
                    .and_then(|c| c.get_mut(&screen.profile_id))
                else {
                    return Task::none();
                };

                let action = screen
                    .update(profile_settings_message, &mut profile)
                    .map_instruction(Instruction::ProfileSettings)
                    .map(Message::ProfileSettings);

                let instruction_task = action
                    .instruction
                    .map_or(Task::none(), |instruction| self.perform(instruction));

                return instruction_task.chain(action.task);
            }
            Message::ProfileSettingsSaved(result) => {
                if let Err(error) = result {
                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::SaveProfileSettings,
                        error,
                    });
                }
            }
            Message::MovedProfileToTrash { id, result } => {
                self.profiles_deleting.remove(&id);

                match result {
                    Ok(_) => {
                        if let Some(cache) = self.cached_profiles.maybe_get_mut() {
                            cache.shift_remove(&id);

                            for (i, (_, profile)) in cache.iter_mut().enumerate() {
                                profile.metadata.index = i;
                                // data will be saved on app drop
                            }

                            return self.show_toast(toaster::success(fl!("inst-moved-to-trash")));
                        }
                    }
                    Err(error) => {
                        self.queue_modal(Modal::Error {
                            title: ErrorTitle::MoveToTrash,
                            error,
                        });
                    }
                }
            }
            Message::Modrinth(modrinth_message) => {
                let Screen::Modrinth(screen) = &mut self.screen else {
                    return Task::none();
                };

                let Some(profile) = self
                    .cached_profiles
                    .maybe_get()
                    .and_then(|c| c.get(&screen.profile_id))
                else {
                    return Task::none();
                };

                let action = screen
                    .update(
                        modrinth_message,
                        profile,
                        &mut self.http_cache,
                        &mut self.settings.modrinth.show_amount,
                        &mut self.settings.modrinth.no_ai,
                        &mut self.settings.modrinth.project_info_split,
                    )
                    .map_instruction(Instruction::Modrinth)
                    .map(Message::Modrinth);

                let instruction_task = action
                    .instruction
                    .map_or(Task::none(), |instruction| self.perform(instruction));

                return instruction_task.chain(action.task);
            }
            Message::Profiles(profile_message) => {
                let action = screen::profiles::update(profile_message, &mut self.cached_profiles)
                    .map_instruction(Instruction::Profiles)
                    .map(Message::Profiles);

                let instruction_task = action
                    .instruction
                    .map_or(Task::none(), |instruction| self.perform(instruction));

                return instruction_task.chain(action.task);
            }
            Message::Settings(settings_message) => {
                let Screen::Settings(screen) = &mut self.screen else {
                    return Task::none();
                };

                let action = screen
                    .update(settings_message, &mut self.settings)
                    .map_instruction(Instruction::Settings)
                    .map(Message::Settings);

                let instruction_task = action
                    .instruction
                    .map_or(Task::none(), |instruction| self.perform(instruction));

                return instruction_task.chain(action.task);
            }
            Message::Accounts(accounts_message) => {
                let Screen::Accounts(screen) = &mut self.screen else {
                    return Task::none();
                };

                let action = screen
                    .update(accounts_message, &mut self.account_data)
                    .map_instruction(Instruction::Accounts)
                    .map(Message::Accounts);

                let instruction_task = action
                    .instruction
                    .map_or(Task::none(), |instruction| self.perform(instruction));

                return instruction_task.chain(action.task);
            }
            Message::ProfileCreated(result) => match result {
                Ok(profile) => {
                    let Some(profiles) = self.cached_profiles.maybe_get_mut() else {
                        // this effectively can't happen as the profile creation dialog is disabled before profiles load in
                        return Task::none();
                    };

                    let next_id = profiles.keys().max().map_or(0, |id| id + 1);
                    profiles.insert(next_id, profile);

                    return self.show_toast(toaster::success(fl!("inst-creation-toast-success")));
                }
                Err(error) => {
                    log::error!("failed to create profile: {:?}", error);
                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::CreateProfile,
                        error,
                    });
                }
            },
            Message::ModrinthCategories(data) => match data {
                Ok(categories) => {
                    self.cached_modrinth_categories = Loadable::Loaded(categories);
                }
                Err(e) => {
                    log::error!("failed to load modrinth categories: {:?}", e);
                    self.cached_modrinth_categories = Loadable::Failed(e);
                }
            },
            Message::FontsLoaded(result) => match result {
                Ok(families) => self.fonts = Some(combo_box::State::new(families)),
                Err(e) => {
                    log::error!("failed to load system fonts: {:?}", e);
                }
            },
            Message::ProfileVersionDetailRead { id, result } => match result {
                Ok(version_detail_read) => match version_detail_read {
                    VersionDetailRead::Continue(version_detail) => {
                        let Some(Profile { path, .. }) =
                            self.cached_profiles.maybe_get().and_then(|c| c.get(&id))
                        else {
                            return Task::none();
                        };

                        return launch::extract_natives(
                            &version_detail.libraries,
                            path.join(MINECRAFT_DIR).join(NATIVES_DIR),
                        )
                        .map(move |result| {
                            Message::ProfileNativesExtracted {
                                id,
                                version_detail: version_detail.clone(),
                                result,
                            }
                        });
                    }
                    VersionDetailRead::DownloadPatchedAuthlib(version) => {
                        return self.start_download(DownloadRequest::AuthlibPatch(version));
                    }
                    VersionDetailRead::DownloadAuthlibInjector => {
                        return self.start_download(DownloadRequest::AuthlibInjector);
                    }
                },
                Err(error) => {
                    log::error!("failed to get version detail for profile: {:?}", error);
                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::LaunchingProfile,
                        error,
                    });
                }
            },
            Message::ProfileNativesExtracted {
                id,
                version_detail,
                result,
            } => {
                if let Err(error) = result {
                    log::error!("failed to extract profile natives: {:?}", error);
                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::LaunchingProfile,
                        error,
                    });

                    return Task::none();
                };

                let Some(profile) = self.cached_profiles.maybe_get().and_then(|c| c.get(&id))
                else {
                    return Task::none();
                };

                let java_version =
                    version_detail
                        .java_version
                        .clone()
                        .unwrap_or(mojang::JavaVersion {
                            component: "jre-legacy".into(),
                            major_version: 8,
                        });

                let Some(java_home) = (match profile.settings.java.home.clone() {
                    Some(set_home) => Some(set_home),
                    None => self
                        .cached_java_installations
                        .as_ref()
                        .and_then(|c| {
                            c.iter()
                                .find(|install| install.major == java_version.major_version)
                        })
                        .map(|install| install.home.clone()),
                }) else {
                    if matches!(
                        self.settings.java.download_java,
                        settings::DownloadJava::Always | settings::DownloadJava::RequiredIsMissing
                    ) {
                        return self.start_download(DownloadRequest::Java(java_version.component));
                    };

                    return self.show_toast(toaster::danger(fl!("inst-launch-toast-nojvm")));
                };

                if !java_home.exists()
                    && self.settings.java.download_java == settings::DownloadJava::RequiredIsMissing
                {
                    return self.start_download(DownloadRequest::Java(java_version.component));
                };

                let Some(primary_account) = self.account_data.primary_account() else {
                    return self
                        .show_toast(toaster::danger(fl!("inst-launch-toast-noselectedacc")));
                };

                let launch_args = match LaunchArgs::build(
                    version_detail,
                    primary_account,
                    profile,
                    java_home.clone(),
                    java_version.major_version,
                    self.authlib_injector.clone(),
                ) {
                    Ok(launch_args) => launch_args,
                    Err(error) => {
                        log::error!("failed to build launch arguments: {:?}", error);
                        self.queue_modal(Modal::Error {
                            title: ErrorTitle::LaunchingProfile,
                            error,
                        });

                        return Task::none();
                    }
                };

                let (tx, rx) = oneshot::channel();

                let sipper = launch_args.launch(rx);

                let launch_task = if profile.settings.logging_enabled {
                    let (logger, window_open_task, window_id) = minecraft_logger::Logger::new(id);

                    self.minecraft_loggers.insert(window_id, logger);

                    Task::chain(
                        window_open_task.discard(),
                        Task::sip(
                            sipper,
                            move |m| match m {
                                launch::Message::Log(log) => Message::MinecraftLogger {
                                    window: window_id,
                                    message: minecraft_logger::Message::LogReceived(log),
                                },
                            },
                            move |result| Message::ProfileExited { id, result },
                        ),
                    )
                } else {
                    Task::sip(
                        sipper,
                        |m| match m {
                            launch::Message::Log(_) => {
                                unreachable!("launched in non-logging mode")
                            }
                        },
                        move |result| Message::ProfileExited { id, result },
                    )
                };

                self.running_profiles.insert(id, tx);

                return launch_task;
            }
            Message::ProfileExited { id, result } => {
                self.running_profiles.remove(&id);

                if let Err(error) = result {
                    log::error!(
                        "something went wrong while spawning/listening to profile: {:?}",
                        error
                    );

                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::LaunchingProfile,
                        error,
                    });
                }
            }
            Message::AnimationTick => {}
            Message::DismissToast(id) => {
                if let Some(position) = self.toaster.iter().position(|(iter_id, _)| *iter_id == id)
                {
                    self.toaster.remove(position);
                }
            }
            Message::ProfilesScanned(result) => match result {
                Ok(mut list) => {
                    list.sort_by_key(|_, profile| profile.metadata.index);
                    self.cached_profiles = Loadable::Loaded(list);
                }
                Err(e) => {
                    log::error!("failed to scan profiles: {:?}", e);
                    self.cached_profiles = Loadable::Failed(e);
                }
            },
            Message::JavaInstallationsScanned(installations) => {
                self.cached_java_installations = Some(installations)
            }
            Message::ReceivedJavaProducts(result) => match result {
                Ok((java_products, cached_to_disk)) => {
                    let hash = HttpCache::hash(JAVA_PRODUCT_URL);

                    self.http_cache.0.insert(hash, cached_to_disk.new_entry);

                    self.cached_java_products = Loadable::Loaded(java_products);
                }
                Err(e) => {
                    log::error!("failed to load java products: {:?}", e);

                    self.cached_java_products = Loadable::Failed(e);
                }
            },
            Message::ManifestLoaded(manifest_result) => {
                match manifest_result {
                    mojang::ManifestLoaded::Minecraft(Ok(manifest)) => {
                        if let Some(Modal::ProfileCreation(modal)) = &mut self.modal
                            && modal.version.is_none()
                        {
                            modal.version = Some(manifest.latest.release.clone());
                        };

                        self.cached_version_manifest = Loadable::Loaded(manifest);
                    }
                    mojang::ManifestLoaded::Minecraft(Err(e)) => {
                        log::error!("failed to load mojang version manifest: {:?}", e);
                        self.cached_version_manifest = Loadable::Failed(e);
                    }
                    mojang::ManifestLoaded::Fabric(Ok(manifest)) => {
                        self.cached_loaders.fabric = Loadable::Loaded(manifest);
                    }
                    mojang::ManifestLoaded::Fabric(Err(e)) => {
                        log::error!("failed to load fabric version manifest: {:?}", e);
                        self.cached_loaders.fabric = Loadable::Failed(e);
                    }
                    mojang::ManifestLoaded::Quilt(Ok(manifest)) => {
                        self.cached_loaders.quilt = Loadable::Loaded(manifest);
                    }
                    mojang::ManifestLoaded::Quilt(Err(e)) => {
                        log::error!("failed to load quilt version manifest: {:?}", e);
                        self.cached_loaders.quilt = Loadable::Failed(e);
                    }
                    mojang::ManifestLoaded::NeoForge(Ok(manifest)) => {
                        self.cached_loaders.neoforge = Loadable::Loaded(manifest)
                    }
                    mojang::ManifestLoaded::NeoForge(Err(e)) => {
                        log::error!("failed to load neoforge version manifest: {:?}", e);
                        self.cached_loaders.neoforge = Loadable::Failed(e);
                    }
                    mojang::ManifestLoaded::Forge(Ok(manifest)) => {
                        self.cached_loaders.forge = Loadable::Loaded(manifest)
                    }
                    mojang::ManifestLoaded::Forge(Err(e)) => {
                        log::error!("failed to load forge version manifest: {:?}", e);
                        self.cached_loaders.forge = Loadable::Failed(e);
                    }
                    mojang::ManifestLoaded::Ornithe(Ok(manifest)) => {
                        self.cached_loaders.ornithe = Loadable::Loaded(manifest);
                    }
                    mojang::ManifestLoaded::Ornithe(Err(e)) => {
                        log::error!("failed to load ornithe version manifest: {:?}", e);
                        self.cached_loaders.ornithe = Loadable::Failed(e);
                    }
                };

                // set loader version upon loading
                if let Some(Modal::ProfileCreation(modal::ProfileCreation {
                    install,
                    version: Some(version),
                    ..
                })) = self.modal.as_mut()
                {
                    let loader = install.loader();

                    if loader != Loader::Vanilla
                        && self.cached_loaders.supports_game_version(&loader, &version)
                    {
                        let recommended_loader_version = self
                            .cached_loaders
                            .recommended_loader_version(&loader, &version);

                        *install = LoaderInstall::Pending {
                            loader,
                            loader_version: recommended_loader_version,
                        }
                    }
                }
            }
            Message::DownloadEntriesReceived { id, result } => {
                if matches!(&self.modal, Some(Modal::PreparingForDownload(_))) {
                    self.modal = self.modal_queue.next();
                };

                match *result {
                    Ok(entries) => {
                        let (task, handle) = Task::abortable(Task::sip(
                            download_entries(entries),
                            Message::DownloadProgress,
                            |_| Message::DownloadFinished,
                        ));

                        self.download = Some(Download {
                            id,
                            progress: DownloadProgress::default(),
                            handle,
                        });
                        self.queue_modal(Modal::Downloading);

                        return task;
                    }
                    Err(error) => {
                        log::error!("fail to prep download: {:?}", error);
                        self.queue_modal(Modal::Error {
                            title: ErrorTitle::BuildDownloadEntries,
                            error,
                        });
                    }
                };
            }
            Message::DownloadProgress(msg) => {
                let Some(download) = self.download.as_mut() else {
                    return Task::none();
                };

                match msg {
                    download_streamer::Message::FileDownloaded => {
                        download.progress.files_downloaded += 1
                    }
                    download_streamer::Message::FileFailed(fail) => {
                        download.progress.failed.push(fail)
                    }
                    download_streamer::Message::TotalFilesCalculated(total_files) => {
                        download.progress.files_total = total_files
                    }
                }
            }
            Message::DownloadFinished => {
                let Some(download) = self.download.take() else {
                    return Task::none();
                };

                if matches!(&self.modal, Some(Modal::Downloading)) {
                    self.modal = self.modal_queue.next();
                }

                let toast_task = if download.progress.failed.is_empty() {
                    self.modal = self.modal_queue.next();

                    self.show_toast(toaster::success(fl!("download-toast-success")))
                } else {
                    Task::none()
                };

                let Some(request) = self.download_requests.remove(&download.id) else {
                    return Task::none();
                };

                if !download.progress.failed.is_empty() {
                    self.queue_modal(Modal::DownloadErrors(list::Content::with_items(
                        download.progress.failed,
                    )));

                    return Task::none();
                };

                let task = match request {
                    DownloadRequest::Profile(id) => {
                        let Some(profile) = self
                            .cached_profiles
                            .maybe_get_mut()
                            .and_then(|c| c.get_mut(&id))
                        else {
                            return Task::none();
                        };

                        profile.metadata.install = profile.metadata.install.finish_download();

                        let metadata = profile.metadata.clone();

                        let path = profiles::Metadata::path(&profile.path);

                        Task::chain(
                            Task::perform(
                                async move {
                                    tokio::task::spawn_blocking(move || metadata.save(&path))
                                        .await?
                                },
                                Message::ProfileMetadataSaved,
                            ),
                            (self.settings.java.download_java != DownloadJava::Never)
                                .then(|| {
                                    Task::perform(
                                        java::scan_directories(),
                                        Message::JavaInstallationsScanned,
                                    )
                                })
                                .unwrap_or_default(),
                        )
                    }
                    DownloadRequest::Modrinth {
                        profile_id,
                        versions,
                        project_type,
                    } => {
                        let Some(profile) = self
                            .cached_profiles
                            .maybe_get_mut()
                            .and_then(|c| c.get_mut(&profile_id))
                        else {
                            return Task::none();
                        };

                        let new_metadata = profiles::ModrinthData::resolve_downloads(versions);

                        let project_folder =
                            profile.path.join(MINECRAFT_DIR).join(match project_type {
                                ModrinthProjectType::Mod => "mods",
                                ModrinthProjectType::Resourcepack => "resourcepacks",
                                ModrinthProjectType::Shader => "shaderpacks",
                                other => todo!("add {:?} to project types for mc folder", other),
                            });

                        let paths_for_deletion: Vec<PathBuf> = new_metadata
                            .iter()
                            .filter_map(|(id, new_data)| {
                                if let Some(old_data) = profile.rinth_meta.0.get(id)
                                    && old_data.filename != new_data.filename
                                {
                                    Some(project_folder.join(&old_data.filename))
                                } else {
                                    None
                                }
                            })
                            .collect();

                        profile.rinth_meta.0.extend(new_metadata);

                        let rinth_meta = profile.rinth_meta.clone();

                        let path = profiles::ModrinthData::path(&profile.path);

                        Task::perform(
                            async move {
                                for path in paths_for_deletion {
                                    fs::remove_file(path).await?;
                                }

                                tokio::task::spawn_blocking(move || rinth_meta.save(&path))
                                    .await??;

                                Ok(())
                            },
                            Message::ProfileRinthDownloadTaskDone,
                        )
                    }
                    DownloadRequest::Java(_)
                    | DownloadRequest::AuthlibPatch(_)
                    | DownloadRequest::AuthlibInjector => Task::none(),
                };

                return Task::batch([task, toast_task]);
            }
            Message::WindowCloseRequested(id) => {
                if self.main_window_id == id {
                    return iced::exit();
                }

                self.minecraft_loggers.remove(&id);

                return window::close(id);
            }
            Message::WindowResized { id, size } => {
                if self.main_window_id == id {
                    self.settings.window_size = settings::WindowSize {
                        width: size.width,
                        height: size.height,
                    };
                }
            }
            Message::MinecraftLogger { window, message } => {
                let Some(logger) = self.minecraft_loggers.get_mut(&window) else {
                    return Task::none();
                };

                let action = logger
                    .update(message)
                    .map_instruction(move |instruction| Instruction::MinecraftLogger {
                        window,
                        instruction,
                    })
                    .map(move |message| Message::MinecraftLogger { window, message });

                let instruction_task = action
                    .instruction
                    .map_or(Task::none(), |instruction| self.perform(instruction));

                return instruction_task.chain(action.task);
            }
            Message::MinecraftLogsUploaded { window, result } => match result {
                Ok(minecraft_logger::UploadResponse::Success { url }) => {
                    let Some(logger) = self.minecraft_loggers.get_mut(&window) else {
                        return Task::none();
                    };

                    if let Some(Modal::MinecraftLogsUpload(link)) = self.modal.as_mut() {
                        *link = Some(url);
                    };

                    logger.is_uploading = false;
                }
                Ok(minecraft_logger::UploadResponse::Failure { error }) => {
                    log::warn!("failed to upload logs, mclo.gs returned error: {error}");
                }
                Err(error) => {
                    log::error!("failed to upload logs, internal error: {:?}", error);
                }
            },
            Message::Modal(modal_message) => {
                let Some(modal) = &mut self.modal else {
                    return Task::none();
                };

                let modal_wrapped_action = match modal_message {
                    modal::Message::ProfileCreation(profile_creation_message) => {
                        if let Modal::ProfileCreation(profile_creation_modal) = modal {
                            profile_creation_modal
                                .update(profile_creation_message, &self.cached_loaders)
                                .map(modal::Message::ProfileCreation)
                        } else {
                            Action::none()
                        }
                    }
                    modal::Message::ChangeProfileName(change_profile_name_message) => {
                        if let Modal::ChangeProfileName(change_profile_name_modal) = modal {
                            change_profile_name_modal
                                .update(change_profile_name_message)
                                .map(modal::Message::ChangeProfileName)
                        } else {
                            Action::none()
                        }
                    }
                    modal::Message::OfflineAccountCreation(offline_account_creation_message) => {
                        if let Modal::OfflineAccountCreation(offline_account_creation_modal) = modal
                        {
                            offline_account_creation_modal
                                .update(offline_account_creation_message)
                                .map(modal::Message::OfflineAccountCreation)
                        } else {
                            Action::none()
                        }
                    }
                    modal::Message::JavaPicker(java_picker_message) => {
                        if let Modal::JavaPicker(java_picker_modal) = modal
                            && let Some(profile) = self
                                .cached_profiles
                                .maybe_get_mut()
                                .and_then(|c| c.get_mut(&java_picker_modal.profile_id))
                        {
                            java_picker_modal
                                .update(java_picker_message, &mut profile.settings.java.home)
                                .map(modal::Message::JavaPicker)
                        } else {
                            Action::none()
                        }
                    }
                    modal::Message::ModrinthLink(modrinth_link_message) => {
                        match modrinth_link_message {
                            modal::modrinth_link::Message::Yes => {
                                if let Modal::ModrinthLink(uri) = modal {
                                    let _ = opener::open_browser(&uri);

                                    self.modal = self.modal_queue.next();

                                    return self.show_toast(toaster::primary(fl!("open-link")));
                                };
                            }
                            modal::modrinth_link::Message::No => {
                                self.modal = self.modal_queue.next()
                            }
                            modal::modrinth_link::Message::Toggle(t) => {
                                self.settings.modrinth.no_link_dialog = t
                            }
                        }
                        Action::none()
                    }
                    modal::Message::MinecraftLogsUpload(minecraft_logs_upload_message) => {
                        match minecraft_logs_upload_message {
                            modal::minecraft_logs_upload::Message::Open => {
                                let Modal::MinecraftLogsUpload(Some(link)) = modal else {
                                    return Task::none();
                                };

                                let _ = opener::open_browser(link);
                                Action::none()
                            }
                            modal::minecraft_logs_upload::Message::Copy => {
                                Action::instruction(modal::Instruction::CopyLogLink)
                            }
                            modal::minecraft_logs_upload::Message::Close => {
                                Action::instruction(modal::Instruction::Close)
                            }
                        }
                    }
                    modal::Message::OAuth(oauth_message) => match oauth_message {
                        modal::oauth::Message::Open => {
                            let Modal::OAuth(modal::OAuth::Loaded(link)) = modal else {
                                return Task::none();
                            };

                            let _ = opener::open_browser(link);
                            Action::none()
                        }
                        modal::oauth::Message::Cancel => {
                            Action::instruction(modal::Instruction::Close)
                        }
                    },
                    modal::Message::ArgumentPresets(argument_preset_message) => {
                        if let Modal::ArgumentPresets(argument_presets) = modal {
                            argument_presets
                                .update(argument_preset_message, &self.cached_argument_presets)
                                .map(modal::Message::ArgumentPresets)
                        } else {
                            Action::none()
                        }
                    }
                    modal::Message::KillProfile(kill_profile_message) => match kill_profile_message
                    {
                        modal::kill_profile::Message::Kill => {
                            Action::instruction(modal::Instruction::KillProfile)
                        }
                        modal::kill_profile::Message::Cancel => {
                            Action::instruction(modal::Instruction::Close)
                        }
                    },
                    modal::Message::UpdateCheck(update_check_message) => {
                        if let Modal::UpdateCheck(update_check) = modal {
                            update_check
                                .update(update_check_message)
                                .map(modal::Message::UpdateCheck)
                        } else {
                            Action::none()
                        }
                    }
                    modal::Message::MoveProfileToTrash(move_profile_to_trash_message) => {
                        match move_profile_to_trash_message {
                            modal::move_profile_to_trash::Message::Yes => {
                                Action::instruction(modal::Instruction::MoveProfileToTrash)
                            }
                            modal::move_profile_to_trash::Message::No => {
                                Action::instruction(modal::Instruction::Close)
                            }
                        }
                    }
                    modal::Message::Close => Action::instruction(modal::Instruction::Close),
                };

                let action = modal_wrapped_action
                    .map_instruction(Instruction::Modal)
                    .map(Message::Modal);

                let instruction_task = action
                    .instruction
                    .map_or(Task::none(), |instruction| self.perform(instruction));

                return instruction_task.chain(action.task);
            }
            Message::FocusNext => return focus_next(),
            Message::FocusPrevious => return focus_previous(),
            Message::AccountDataSaved(result) => {
                if let Err(error) = result {
                    log::error!("failed to save account data: {:?}", error);

                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::FetchAccountData,
                        error,
                    });
                }
            }
            Message::OAuthStep(oauth_step_message) => {
                match oauth_step_message {
                    OAuthStepMessage::LinkReceived(link) => {
                        if let Some(Modal::OAuth(oauth_state)) = self.modal.as_mut() {
                            *oauth_state = modal::OAuth::Loaded(link);
                        }
                    }
                    OAuthStepMessage::AccessTokenReceived(result) => match result {
                        Ok(access_token) => {
                            let client = self.http_client.clone();

                            return Task::perform(
                                async move { accounts::get_account(access_token, &client).await },
                                |r| Message::OAuthStep(OAuthStepMessage::AccountReceived(r)),
                            );
                        }
                        Err(error) => {
                            log::error!("failed to get access token: {:?}", error);

                            self.queue_modal(Modal::Error {
                                title: ErrorTitle::AccountAuth,
                                error,
                            });

                            if matches!(self.modal, Some(Modal::OAuth(_))) {
                                self.modal = self.modal_queue.next();
                            };
                        }
                    },
                    OAuthStepMessage::AccountReceived(result) => {
                        if matches!(self.modal, Some(Modal::OAuth(_))) {
                            self.modal = self.modal_queue.next();
                        }

                        self.oauth_handle = None;

                        match result {
                            Ok(account) => {
                                if self.account_data.accounts.iter().any(|(_, iter_account)| {
                                    account.uuid == iter_account.uuid
                                        && account.method == iter_account.method
                                }) {
                                    return self.show_toast(toaster::danger(fl!(
                                        "auth-toast-already-exists",
                                        user = account.username
                                    )));
                                };

                                let launcher_uuid = Uuid::new_v4();

                                if self.account_data.primary_account.is_none() {
                                    self.account_data.primary_account = Some(launcher_uuid);
                                }

                                let username = account.username.clone();
                                let client = self.http_client.clone();

                                self.account_data.accounts.insert(launcher_uuid, account);

                                let account_data = self.account_data.clone();

                                return Task::batch([
                                    self.show_toast(toaster::success(fl!(
                                        "auth-toast-success",
                                        user = username.as_str()
                                    ))),
                                    Task::perform(
                                        async move { accounts::get_skin_url(&username, &client).await },
                                        move |result| Message::ReceivedSkinUrl {
                                            launcher_uuid,
                                            result,
                                        },
                                    ),
                                    Task::perform(
                                        async move {
                                            tokio::task::spawn_blocking(move || {
                                                account_data.save()
                                            })
                                            .await??;

                                            Ok(())
                                        },
                                        Message::AccountDataSaved,
                                    ),
                                ]);
                            }
                            Err(error) => {
                                log::error!("failed to get account: {:?}", error);

                                self.queue_modal(Modal::Error {
                                    title: ErrorTitle::AccountAuth,
                                    error,
                                });
                            }
                        }
                    }
                };
            }
            Message::RefreshAccounts => {
                return Task::batch(self.account_data.accounts.iter().filter_map(
                    |(launcher_uuid, account)| {
                        let Some(token) = account.access_token.clone() else {
                            return None;
                        };

                        let launcher_uuid = launcher_uuid.clone();
                        let client = self.http_client.clone();

                        Some(Task::perform(
                            async move { accounts::get_account(token, &client).await },
                            move |result| Message::AccountRefreshed {
                                launcher_uuid,
                                result,
                            },
                        ))
                    },
                ));
            }
            Message::AccountRefreshed {
                launcher_uuid,
                result,
            } => match result {
                Ok(account) => {
                    let Some(entry) = self.account_data.accounts.get_mut(&launcher_uuid) else {
                        log::warn!(
                            "failed to find account entry to refresh, launcher_uuid: {launcher_uuid}"
                        );
                        return Task::none();
                    };

                    let username = account.username.clone();
                    let client = self.http_client.clone();

                    *entry = account;

                    return Task::perform(
                        async move { accounts::get_skin_url(&username, &client).await },
                        move |result| Message::ReceivedSkinUrl {
                            launcher_uuid,
                            result,
                        },
                    );
                }
                Err(error) => {
                    log::error!("failed to refresh Ely.by account: {:?}", error);
                }
            },
            Message::ReceivedSkinUrl {
                launcher_uuid,
                result,
            } => match result {
                Ok(url) => {
                    let client = self.http_client.clone();
                    let hash = HttpCache::hash(&url);
                    let entry = self.http_cache.0.get(&hash).cloned();

                    return Task::perform(
                        async move {
                            HttpCache::cache_to_disk(entry, &url, accounts::process_skin, &client)
                                .await
                        },
                        move |result| Message::ReceivedSkin {
                            launcher_uuid,
                            hash,
                            result,
                        },
                    );
                }
                Err(error) => {
                    log::error!("failed to get Ely.by skin url: {:?}", error);
                }
            },
            Message::ReceivedSkin {
                launcher_uuid,
                hash,
                result,
            } => match result {
                Ok(cached_to_disk) => {
                    self.http_cache.0.insert(hash, cached_to_disk.new_entry);

                    self.cached_account_skins
                        .insert(launcher_uuid, image::Handle::from_path(cached_to_disk.path));
                }
                Err(error) => {
                    log::error!("failed to grab skin: {:?}", error);
                }
            },
            Message::ProfileFolderChanges { profile_id, event } => {
                let Some(Profile {
                    content_cache,
                    rinth_meta,
                    ..
                }) = self
                    .cached_profiles
                    .maybe_get_mut()
                    .and_then(|c| c.get_mut(&profile_id))
                else {
                    return Task::none();
                };

                match event.kind {
                    notify::EventKind::Remove(_)
                    | notify::EventKind::Modify(notify::event::ModifyKind::Name(
                        notify::event::RenameMode::From,
                    )) => {
                        for path in event.paths.into_iter() {
                            for cache in [
                                &mut content_cache.mods,
                                &mut content_cache.resourcepacks,
                                &mut content_cache.shaderpacks,
                            ]
                            .into_iter()
                            {
                                cache.retain(|_, content| content.path != path);
                            }

                            if let Some(filename) =
                                path.file_name().map(|name| name.to_string_lossy())
                            {
                                rinth_meta.0.retain(|_, item| item.filename != filename);
                            }
                        }
                    }
                    notify::EventKind::Modify(notify::event::ModifyKind::Name(_)) => {
                        return Task::batch(event.paths.into_iter().filter_map(|path| {
                            if path.extension().is_none_or(|ext| ext == "part") {
                                return None;
                            };

                            let Some(parent) = path.parent() else {
                                return None;
                            };

                            let Some(content_type) = ContentType::CORRESPONDING_FOLDERS
                                .into_iter()
                                .find(|(_, folder)| parent.ends_with(folder))
                                .map(|(content_type, _)| *content_type)
                            else {
                                return None;
                            };

                            if content_cache
                                .list(content_type)
                                .iter()
                                .any(|(_, content)| content.path == path)
                                || self.scanning_content.contains(&path)
                            {
                                return None;
                            };

                            self.scanning_content.insert(path.clone());

                            let path_clone = path.clone();

                            Some(Task::perform(
                                async move {
                                    tokio::task::spawn_blocking(move || match content_type {
                                        ContentType::Mod => content_reader::scan_mod(path),
                                        ContentType::Resourcepack => {
                                            content_reader::scan_resourcepack(path).map(|c| vec![c])
                                        }
                                        ContentType::Shaderpack => {
                                            content_reader::scan_shaderpack(path).map(|c| vec![c])
                                        }
                                    })
                                    .await?
                                },
                                move |result| Message::ProfileContentScanned {
                                    profile_id,
                                    content_type,
                                    path: path_clone,
                                    result,
                                },
                            ))
                        }));
                    }
                    _ => {}
                }
            }
            Message::ProfileContentScanned {
                profile_id,
                content_type,
                path,
                result,
            } => {
                self.scanning_content.remove(&path);

                match result {
                    Ok(content) => {
                        let Some(Profile { content_cache, .. }) = self
                            .cached_profiles
                            .maybe_get_mut()
                            .and_then(|c| c.get_mut(&profile_id))
                        else {
                            return Task::none();
                        };

                        content_cache.list_mut(content_type).extend(
                            content
                                .into_iter()
                                .map(|content| (Uuid::new_v4(), content))
                                .collect::<ContentList>(),
                        );
                    }
                    Err(error) => {
                        log::error!("failed to scan profile content, error: {:?}", error);
                    }
                }
            }
            Message::ReceivedArgumentPresets(result) => match result {
                Ok(argument_presets) => {
                    let bin_tasks =
                        Task::batch(argument_presets.iter().flat_map(|argument_preset| {
                            let Some(bin) = argument_preset.requirements.bin.clone() else {
                                return None;
                            };

                            Some(Task::perform(
                                async move {
                                    (
                                        bin.clone(),
                                        tokio::task::spawn_blocking(move || which(&bin).is_ok())
                                            .await
                                            .unwrap(),
                                    )
                                },
                                |(bin, exists)| Message::ReceivedPathResult { bin, exists },
                            ))
                        }));

                    self.cached_argument_presets = Loadable::Loaded(argument_presets);

                    return bin_tasks;
                }
                Err(error) => {
                    log::error!("failed to load argument presets: {:?}", error);
                    self.cached_argument_presets = Loadable::Failed(error);
                }
            },
            Message::ReceivedPathResult { bin, exists } => {
                if exists {
                    self.cached_path_binaries.insert(bin);
                }
            }
            Message::ReceivedPatchedAuthlibVersions(result) => match result {
                Ok((versions, cached_to_disk)) => {
                    let hash = HttpCache::hash(ely_patch::PATCH_URL);

                    self.http_cache.0.insert(hash, cached_to_disk.new_entry);

                    self.patched_authlib_versions = Some(versions);
                }
                Err(error) => {
                    log::error!("failed to load patched authlib versions: {:?}", error);
                }
            },
            Message::ReceivedAuthlibInjector(result) => match result {
                Ok((authlib_injector, cached_to_disk)) => {
                    let hash = HttpCache::hash(ely_patch::AUTHLIB_INJECTOR_URL);

                    self.http_cache.0.insert(hash, cached_to_disk.new_entry);

                    self.authlib_injector = Some(authlib_injector);
                }
                Err(error) => {
                    log::error!("failed to load authlib-injector: {:?}", error);
                }
            },
            Message::EvictedHttpCacheEntry(hash) => {
                self.http_cache.0.remove(&hash);
            }
            Message::EvictedAllHttpCacheEntries => {
                if matches!(self.modal, Some(Modal::HttpCacheClearing)) {
                    self.modal = self.modal_queue.next();
                };

                self.cached_account_skins.clear();

                return Task::batch([
                    self.show_toast(toaster::success(fl!("http-cache-cleared"))),
                    self.update(Message::RefreshAccounts),
                ]);
            }
            Message::CheckedForUpdates(result) => {
                if let Some(handle) = self.update_check_handle.take() {
                    handle.abort();
                }

                match result {
                    Ok(new_versions) => {
                        if let Some(Modal::UpdateCheck(modal::UpdateCheck {
                            check_state, ..
                        })) = &mut self.modal
                        {
                            *check_state = modal::update_check::CheckState::Ready {
                                selected: Vec::new(),
                                versions: new_versions,
                            }
                        }
                    }
                    Err(error) => {
                        log::error!("failed to check for updates: {:?}", error);
                        if let Some(Modal::UpdateCheck(modal::UpdateCheck {
                            check_state, ..
                        })) = &mut self.modal
                        {
                            *check_state = modal::update_check::CheckState::Failed(error);
                        }
                    }
                }
            }
            Message::MovedContentToTrash(result) => match result {
                Ok(_) => {
                    return self.show_toast(toaster::success(fl!("moved-to-trash")));
                }
                Err(error) => {
                    log::error!("failed to move content to trash: {:?}", error);
                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::MoveToTrash,
                        error,
                    });
                }
            },
            Message::SidebarDrag(dragged) => {
                self.settings.appearance.sidebar_split = dragged.max(SIDEBAR_MINIMUM_SPLIT)
            }
            Message::ProfileMetadataSaved(result) => {
                if let Err(error) = result {
                    log::error!("failed to save profile metadata: {:?}", error);
                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::SaveProfileMetadata,
                        error,
                    });
                }
            }
            Message::ProfileRinthDownloadTaskDone(result) => {
                if let Err(error) = result {
                    log::error!("failed to do rinth after-download task: {:?}", error);
                    self.queue_modal(Modal::Error {
                        title: ErrorTitle::DoRinthDownloadTask,
                        error,
                    });
                }
            }
        }
        Task::none()
    }

    fn perform(&mut self, instruction: Instruction) -> Task<Message> {
        match instruction {
            Instruction::Profiles(instruction) => match instruction {
                screen::profiles::Instruction::Hover(hover_instruction) => {
                    match hover_instruction.event {
                        screen::profiles::Event::Play => {
                            let Some(profile) = self
                                .cached_profiles
                                .maybe_get()
                                .and_then(|c| c.get(&hover_instruction.id))
                            else {
                                return Task::none();
                            };

                            let id = hover_instruction.id;

                            let Some(modded_prefix) = profile
                                .metadata
                                .install
                                .version_prefix(&profile.metadata.version)
                            else {
                                // undownloaded
                                return self.start_download(DownloadRequest::Profile(id));
                            };

                            let vanilla_path = VERSIONS_DIR
                                .join(&profile.metadata.version)
                                .join(format!("{}.json", &profile.metadata.version));
                            let modded_path = VERSIONS_DIR
                                .join(&modded_prefix)
                                .join(format!("{modded_prefix}.json"));

                            let prefer_ely_patch = profile.settings.use_ely_patch
                                == UseElyPatch::Always
                                || (profile.settings.use_ely_patch == UseElyPatch::WithElyAccount
                                    && self.account_data.is_primary_ely());

                            let patched_authlib_versions = self.patched_authlib_versions.clone();

                            return Task::perform(
                                async move {
                                    let vanilla_detail = fs::read_to_string(&vanilla_path).await?;
                                    let vanilla_detail: mojang::VersionDetail =
                                        serde_json::from_str(&vanilla_detail)?;

                                    if prefer_ely_patch {
                                        if let Some(version) =
                                            mojang::find_authlib_version(&vanilla_detail.libraries)
                                            && patched_authlib_versions.is_some_and(
                                                |patched_versions| {
                                                    patched_versions
                                                        .iter()
                                                        .any(|patch| patch.version == version)
                                                },
                                            )
                                            && !LIBRARIES_DIR
                                                .join(ely_authlib_path(&version))
                                                .exists()
                                        {
                                            return Ok(VersionDetailRead::DownloadPatchedAuthlib(
                                                version,
                                            ));
                                        } else if !LIBRARIES_DIR
                                            .join(authlib_injector_path())
                                            .exists()
                                        {
                                            return Ok(VersionDetailRead::DownloadAuthlibInjector);
                                        }
                                    }

                                    Ok(VersionDetailRead::Continue(
                                        if vanilla_path != modded_path {
                                            // modding present
                                            let modded_detail =
                                                fs::read_to_string(&modded_path).await?;
                                            let modded_detail: mojang::VersionDetail =
                                                serde_json::from_str(&modded_detail)?;

                                            mojang::merge_version_detail(
                                                vanilla_detail,
                                                modded_detail,
                                            )
                                        } else {
                                            vanilla_detail
                                        },
                                    ))
                                },
                                move |result: Result<VersionDetailRead, Error>| {
                                    Message::ProfileVersionDetailRead { id, result }
                                },
                            );
                        }
                        screen::profiles::Event::Redownload => {
                            return self
                                .start_download(DownloadRequest::Profile(hover_instruction.id));
                        }
                        screen::profiles::Event::Settings => {
                            self.screen = Screen::ProfileSettings(screen::ProfileSettings::new(
                                hover_instruction.id,
                            ));
                        }
                        screen::profiles::Event::Delete => {
                            self.queue_modal(Modal::MoveProfileToTrash(hover_instruction.id));
                        }
                        screen::profiles::Event::Kill => {
                            self.queue_modal(Modal::KillProfile(hover_instruction.id))
                        }
                    }
                }
                screen::profiles::Instruction::OpenProfileCreation => {
                    let mut modal = modal::ProfileCreation::new();

                    let version_manifest_task = if let Some(vm) =
                        self.cached_version_manifest.maybe_get()
                        && modal.version.is_none()
                    {
                        modal.version = Some(vm.latest.release.clone());
                        Task::none()
                    } else if self.cached_version_manifest.not_asked() {
                        let client = self.http_client.clone();

                        Task::perform(
                            async move { mojang::get_version_manifest(&client).await },
                            |r| Message::ManifestLoaded(mojang::ManifestLoaded::Minecraft(r)),
                        )
                    } else {
                        Task::none()
                    };

                    self.queue_modal(Modal::ProfileCreation(modal));
                    return version_manifest_task;
                }
            },
            Instruction::Settings(instruction) => match instruction {
                screen::settings::Instruction::SwitchLocale => {
                    let Some(locale) = self.settings.locale.clone() else {
                        return Task::none();
                    };

                    let icu_locale = locale.parse::<icu::locale::Locale>().ok();

                    self.locale = locale;

                    localize::set_locale(&self.locale);

                    self.compact_decimal_formatter = icu_locale.and_then(|icu_locale| {
                        CompactDecimalFormatter::try_new_short(
                            icu_locale.into(),
                            Default::default(),
                        )
                        .ok()
                    });
                }
                screen::settings::Instruction::SwitchAppTheme => {
                    self.theme = self
                        .settings
                        .appearance
                        .theme
                        .to_iced_theme(&self.custom_themes);
                }
                screen::settings::Instruction::SwitchMonospaceFont => {
                    if let Some(family_name) = self.settings.appearance.monospace_font.as_ref() {
                        self.monospace_font = Font::with_family(family_name.as_str());
                    }
                }
                screen::settings::Instruction::ClearHttpCache => {
                    self.queue_modal(Modal::HttpCacheClearing);

                    let sipper = self.http_cache.evict_all_entries();

                    return Task::sip(sipper, Message::EvictedHttpCacheEntry, |_| {
                        Message::EvictedAllHttpCacheEntries
                    });
                }
            },
            Instruction::Accounts(instruction) => match instruction {
                screen::accounts::Instruction::OpenOfflineAccountCreation => self.queue_modal(
                    Modal::OfflineAccountCreation(modal::OfflineAccountCreation::new()),
                ),
                screen::accounts::Instruction::SigninWithEly => {
                    self.queue_modal(Modal::OAuth(modal::OAuth::Loading));

                    let client = self.http_client.clone();

                    let (tx, rx) = oneshot::channel();

                    let (task, handle) = Task::abortable(
                        Task::sip(
                            accounts::oauth_step(client, rx),
                            OAuthStepMessage::LinkReceived,
                            OAuthStepMessage::AccessTokenReceived,
                        )
                        .map(Message::OAuthStep),
                    );

                    self.oauth_handle = Some((handle, tx));

                    return task;
                }
                screen::accounts::Instruction::ViewSkin(uuid) => {
                    self.queue_modal(Modal::SkinViewer(uuid));
                }
            },
            Instruction::ProfileSettings(instruction) => {
                let Screen::ProfileSettings(profile_settings_screen) = &self.screen else {
                    return Task::none();
                };

                let Some(profile) = self
                    .cached_profiles
                    .maybe_get_mut()
                    .and_then(|c| c.get_mut(&profile_settings_screen.profile_id))
                else {
                    return Task::none();
                };

                let path = profile.path.clone();

                match instruction {
                    screen::profile_settings::Instruction::Close => {
                        let settings = profile.settings.clone();

                        self.screen = Screen::Profiles;

                        return Task::perform(
                            async move { settings.save(&profiles::Settings::path(&path)) },
                            Message::ProfileSettingsSaved,
                        );
                    }
                    screen::profile_settings::Instruction::Modrinth(project_type) => {
                        let (modrinth_screen, modrinth_task) = screen::Modrinth::new(
                            &profile,
                            profile_settings_screen.profile_id,
                            project_type,
                            self.settings.modrinth.show_amount,
                            self.settings.modrinth.no_ai,
                            self.http_client.clone(),
                        );

                        let category_task = if self.cached_modrinth_categories.not_asked() {
                            let client_clone = self.http_client.clone();

                            Task::perform(
                                async move { modrinth::categories(&client_clone).await },
                                Message::ModrinthCategories,
                            )
                        } else {
                            Task::none()
                        };

                        // settings are not saved here, as they will be saved on app drop/when the user fully exits the profile settings menu
                        self.screen = Screen::Modrinth(modrinth_screen);

                        return Task::batch([category_task, modrinth_task.map(Message::Modrinth)]);
                    }
                    screen::profile_settings::Instruction::OpenJavaPicker => {
                        self.queue_modal(Modal::JavaPicker(modal::JavaPicker::new(
                            profile_settings_screen.profile_id,
                        )));
                    }
                    screen::profile_settings::Instruction::ChangeProfileName => {
                        self.queue_modal(Modal::ChangeProfileName(modal::ChangeProfileName::new(
                            profile_settings_screen.profile_id,
                        )))
                    }
                    screen::profile_settings::Instruction::OpenArgumentPresets(argument_kind) => {
                        let argument_task = if self.cached_argument_presets.not_asked() {
                            let client = self.http_client.clone();

                            Task::perform(
                                async move { argument_presets::get_argument_presets(&client).await },
                                Message::ReceivedArgumentPresets,
                            )
                        } else {
                            Task::none()
                        };

                        self.queue_modal(Modal::ArgumentPresets(modal::ArgumentPresets::new(
                            profile_settings_screen.profile_id,
                            argument_kind,
                        )));

                        return argument_task;
                    }
                    screen::profile_settings::Instruction::MoveContentToTrash(paths) => {
                        return Task::perform(
                            async move {
                                tokio::task::spawn_blocking(move || trash::delete_all(paths))
                                    .await??;

                                Ok(())
                            },
                            Message::MovedContentToTrash,
                        );
                    }
                    screen::profile_settings::Instruction::CheckForUpdates {
                        project_type,
                        paths,
                    } => {
                        let version = profile.metadata.version.clone();
                        let loader = (project_type == ModrinthProjectType::Mod)
                            .then_some(profile.metadata.install.loader());
                        let client = self.http_client.clone();
                        let unstable_releases = self.settings.modrinth.unstable_update_releases;

                        let (task, handle) = Task::abortable(Task::perform(
                            async move {
                                modrinth::check_for_updates(
                                    paths,
                                    version,
                                    loader,
                                    unstable_releases,
                                    &client,
                                )
                                .await
                            },
                            Message::CheckedForUpdates,
                        ));

                        self.queue_modal(Modal::UpdateCheck(modal::UpdateCheck::new(
                            profile_settings_screen.profile_id,
                            project_type,
                        )));

                        self.update_check_handle = Some(handle);

                        return task;
                    }
                }
            }
            Instruction::Modrinth(instruction) => {
                let Screen::Modrinth(modrinth_screen) = &mut self.screen else {
                    return Task::none();
                };

                match instruction {
                    screen::modrinth::Instruction::Close => {
                        self.screen = Screen::ProfileSettings(screen::ProfileSettings::new(
                            modrinth_screen.profile_id,
                        ));
                    }
                    screen::modrinth::Instruction::Download => {
                        let request = download_streamer::DownloadRequest::Modrinth {
                            profile_id: modrinth_screen.profile_id,
                            project_type: modrinth_screen.project_type.clone(),
                            versions: modrinth_screen.queue.drain().map(|(_, v)| v).collect(),
                        };

                        return self.start_download(request);
                    }
                    screen::modrinth::Instruction::RetryCategories => {
                        if self.cached_modrinth_categories.error().is_some() {
                            self.cached_modrinth_categories = Loadable::Loading;

                            let client = self.http_client.clone();

                            return Task::perform(
                                async move { modrinth::categories(&client).await },
                                Message::ModrinthCategories,
                            );
                        }
                    }
                    screen::modrinth::Instruction::LinkModal(uri) => {
                        self.queue_modal(Modal::ModrinthLink(uri));
                    }
                    screen::modrinth::Instruction::IconErrorToast(error) => {
                        return self.show_toast(toaster::danger(fl!(
                            "modrinth-icon-error-toast",
                            error = error
                        )));
                    }
                }
            }
            Instruction::Modal(instruction) => match instruction {
                modal::Instruction::Close => {
                    let task = if matches!(&self.modal, Some(Modal::Downloading))
                        && let Some(Download { handle, .. }) = self.download.take()
                    {
                        handle.abort();

                        self.show_toast(toaster::primary(fl!("download-cancel")))
                    } else if matches!(&self.modal, Some(Modal::PreparingForDownload(_)))
                        && let Some(handle) = self.prep_download_handle.take()
                    {
                        handle.abort();

                        self.show_toast(toaster::primary(fl!("download-cancel")))
                    } else if matches!(&self.modal, Some(Modal::OAuth(_)))
                        && let Some((handle, _)) = self.oauth_handle.take()
                    {
                        handle.abort();

                        self.show_toast(toaster::primary(fl!("auth-toast-cancel")))
                    } else if matches!(
                        &self.modal,
                        Some(Modal::UpdateCheck(modal::UpdateCheck {
                            check_state: modal::update_check::CheckState::Checking,
                            ..
                        }))
                    ) && let Some(handle) = self.update_check_handle.take()
                    {
                        handle.abort();

                        Task::none()
                    } else {
                        Task::none()
                    };

                    self.modal = self.modal_queue.next();

                    return task;
                }
                modal::Instruction::RetryMinecraftVersions => {
                    if self.cached_version_manifest.error().is_some() {
                        self.cached_version_manifest = Loadable::Loading;

                        let client = self.http_client.clone();

                        return Task::perform(
                            async move { mojang::get_version_manifest(&client).await },
                            |r| Message::ManifestLoaded(mojang::ManifestLoaded::Minecraft(r)),
                        );
                    }
                }
                modal::Instruction::LoadVersionCache(loader) => {
                    let client = self.http_client.clone();

                    return match loader {
                        Loader::Fabric => Task::perform(
                            async move {
                                FabricCache::get(
                                    fabric_quilt::FABRIC_META,
                                    fabric_quilt::FABRIC_VERSION_LIST,
                                    &client,
                                )
                                .await
                            },
                            mojang::ManifestLoaded::Fabric,
                        ),
                        Loader::Quilt => Task::perform(
                            async move {
                                FabricCache::get(
                                    fabric_quilt::QUILT_META,
                                    fabric_quilt::QUILT_VERSION_LIST,
                                    &client,
                                )
                                .await
                            },
                            mojang::ManifestLoaded::Quilt,
                        ),
                        Loader::NeoForge => Task::perform(
                            async move {
                                forge_neoforge::get_versions(forge_neoforge::NEOFORGE_META, &client)
                                    .await
                            },
                            mojang::ManifestLoaded::NeoForge,
                        ),
                        Loader::Forge => Task::perform(
                            async move {
                                forge_neoforge::get_versions(forge_neoforge::FORGE_META, &client)
                                    .await
                            },
                            mojang::ManifestLoaded::Forge,
                        ),
                        Loader::Ornithe => Task::perform(
                            async move {
                                FabricCache::get(
                                    fabric_quilt::ORNITHE_META,
                                    fabric_quilt::ORNITHE_VERSION_LIST,
                                    &client,
                                )
                                .await
                            },
                            mojang::ManifestLoaded::Ornithe,
                        ),
                        Loader::Vanilla => Task::none(),
                    }
                    .map(Message::ManifestLoaded);
                }
                modal::Instruction::CreateProfile {
                    name,
                    install,
                    version,
                } => {
                    let next_index = self.cached_profiles.maybe_get().map_or(0, |c| {
                        c.iter().map(|(_, p)| p.metadata.index).max().unwrap_or(0) + 1
                    });

                    self.modal = self.modal_queue.next();

                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || {
                                create_profile(name, install, version, next_index)
                            })
                            .await?
                        },
                        Message::ProfileCreated,
                    );
                }
                modal::Instruction::ChangeProfileName => {
                    let toast_task =
                        if let Some(Modal::ChangeProfileName(modal::ChangeProfileName {
                            new_name,
                            profile_id,
                        })) = self.modal.take()
                            && let Some(display_name) = self
                                .cached_profiles
                                .maybe_get_mut()
                                .and_then(|c| c.get_mut(&profile_id))
                                .map(|profile| &mut profile.settings.display_name)
                        {
                            *display_name = new_name;

                            self.show_toast(toaster::success(fl!("change-profile-name-toast")))
                        } else {
                            Task::none()
                        };

                    self.modal = self.modal_queue.next();

                    return toast_task;
                }
                modal::Instruction::AddArguments(new_arguments) => {
                    if let Some(Modal::ArgumentPresets(modal::ArgumentPresets {
                        profile_id,
                        kind,
                        ..
                    })) = self.modal.take()
                        && let Some(profile) = self
                            .cached_profiles
                            .maybe_get_mut()
                            .and_then(|c| c.get_mut(&profile_id))
                    {
                        profile.settings.add_arguments(kind, new_arguments);
                    }

                    self.modal = self.modal_queue.next();
                }
                modal::Instruction::CreateOfflineAccount(account) => {
                    self.modal = self.modal_queue.next();

                    let launcher_uuid = Uuid::new_v4();

                    if self.account_data.primary_account.is_none() {
                        self.account_data.primary_account = Some(launcher_uuid);
                    }

                    self.account_data.accounts.insert(launcher_uuid, account);

                    return self.show_toast(toaster::success(fl!("offline-acc-toast-success")));
                }
                modal::Instruction::CopyLogLink => {
                    let Some(Modal::MinecraftLogsUpload(Some(link))) = self.modal.as_ref() else {
                        return Task::none();
                    };

                    return clipboard::write(link.clone()).discard();
                }
                modal::Instruction::RefreshJavaInstallations => {
                    self.cached_java_installations = None;

                    return Task::perform(
                        java::scan_directories(),
                        Message::JavaInstallationsScanned,
                    );
                }
                modal::Instruction::DownloadJavaComponent(component) => {
                    if matches!(self.modal, Some(Modal::JavaPicker(_))) {
                        self.modal = self.modal_queue.next();
                    };

                    return self.start_download(DownloadRequest::Java(component));
                }
                modal::Instruction::RefreshJavaProducts => {
                    self.cached_java_products = Loadable::Loading;
                    return self.fetch_java_products();
                }
                modal::Instruction::KillProfile => {
                    if let Some(Modal::KillProfile(id)) = self.modal.take()
                        && let Some(sender) = self.running_profiles.remove(&id)
                    {
                        if let Err(error) = sender.send(()) {
                            log::error!(
                                "failed to send kill signal to profile via oneshot: {:?}",
                                error
                            );
                        };
                    }

                    self.modal = self.modal_queue.next();
                }
                modal::Instruction::MoveProfileToTrash => {
                    let task = if let Some(Modal::MoveProfileToTrash(id)) = self.modal.take()
                        && let Some(Profile { path, .. }) =
                            self.cached_profiles.maybe_get().and_then(|c| c.get(&id))
                    {
                        let path = path.clone();

                        self.profiles_deleting.insert(id);

                        Task::perform(
                            async move {
                                tokio::task::spawn_blocking(move || trash::delete(path)).await??;
                                Ok(())
                            },
                            move |result| Message::MovedProfileToTrash { id, result },
                        )
                    } else {
                        Task::none()
                    };

                    self.modal = self.modal_queue.next();

                    return task;
                }
                modal::Instruction::UpdateContent => {
                    let task = if let Some(Modal::UpdateCheck(modal::UpdateCheck {
                        profile_id,
                        project_type,
                        check_state: modal::update_check::CheckState::Ready { selected, versions },
                    })) = self.modal.take()
                    {
                        if selected.is_empty() {
                            return Task::none();
                        };

                        let selected_versions: Vec<ModrinthVersion> = versions
                            .into_iter()
                            .enumerate()
                            .filter(|(idx, _)| selected.contains(&idx))
                            .map(|(_, version)| version)
                            .collect();

                        self.start_download(DownloadRequest::Modrinth {
                            profile_id,
                            project_type,
                            versions: selected_versions,
                        })
                    } else {
                        Task::none()
                    };

                    self.modal = self.modal_queue.next();

                    return task;
                }
            },
            Instruction::MinecraftLogger {
                window,
                instruction,
            } => match instruction {
                minecraft_logger::Instruction::UploadLogs => {
                    let Some(logger) = self.minecraft_loggers.get_mut(&window) else {
                        return Task::none();
                    };

                    let Some(profile) = self
                        .cached_profiles
                        .maybe_get()
                        .and_then(|c| c.get(&logger.profile_id))
                    else {
                        return Task::none();
                    };

                    logger.is_uploading = true;

                    let log_string = logger.logs.clone().into_vec().concat();

                    let upload = minecraft_logger::Upload {
                        content: log_string,
                        source: format!("Minecraft {} log", profile.metadata.version),
                        metadata: vec![
                            minecraft_logger::UploadMetadata {
                                key: "minecraft_version".into(),
                                value: profile.metadata.version.clone(),
                                label: "Minecraft version".into(),
                                visible: true,
                            },
                            minecraft_logger::UploadMetadata {
                                key: "modloader".into(),
                                value: profile.metadata.install.loader().to_string(),
                                label: "Modloader".into(),
                                visible: true,
                            },
                            minecraft_logger::UploadMetadata {
                                key: "modloader_version".into(),
                                value: profile
                                    .metadata
                                    .install
                                    .loader_version()
                                    .unwrap_or("No modloader version")
                                    .into(),
                                label: "Modloader version".into(),
                                visible: true,
                            },
                        ],
                    };

                    self.queue_modal(Modal::MinecraftLogsUpload(None));

                    let client = self.http_client.clone();

                    return Task::perform(
                        async move { minecraft_logger::upload_logs(upload, &client).await },
                        move |result| Message::MinecraftLogsUploaded { window, result },
                    );
                }
            },
        }
        Task::none()
    }

    fn queue_modal(&mut self, modal: Modal) {
        self.modal_queue.push(modal);

        if self.modal.is_none() {
            self.modal = self.modal_queue.next();
        }
    }

    fn show_toast(&mut self, toast: Toast) -> Task<Message> {
        let id = widget::Id::unique();

        self.toaster.push((id.clone(), toast));

        return Task::perform(
            tokio::time::sleep(time::seconds(toaster::TOAST_TIMEOUT_SECS)),
            move |_| Message::DismissToast(id),
        );
    }

    fn theme(&self, _: window::Id) -> Theme {
        self.theme.clone()
    }

    fn title(&self, id: window::Id) -> String {
        if let Some(logger) = self.minecraft_loggers.get(&id) {
            let Some(profile_name) = self
                .cached_profiles
                .maybe_get()
                .and_then(|c| c.get(&logger.profile_id))
                .map(|profile| profile.settings.display_name.as_str())
            else {
                return String::new();
            };

            let running = self.running_profiles.contains_key(&logger.profile_id);

            logger.title(profile_name, running)
        } else {
            let title = match &self.screen {
                Screen::Profiles => screen::profiles::title(),
                Screen::Settings(settings) => settings.title(),
                Screen::Accounts(accounts) => accounts.title(),
                Screen::Modrinth(modrinth) => modrinth.title(),
                Screen::ProfileSettings(profile_settings) => profile_settings.title(),
            };

            format!("{title} • RustyLauncher")
        }
    }

    fn scale_factor(&self, _: window::Id) -> f32 {
        self.settings.appearance.scale_factor
    }

    fn view(&self, id: window::Id) -> impl Widget<Message> {
        if let Some(logger) = self.minecraft_loggers.get(&id) {
            let Some(profile_name) = self
                .cached_profiles
                .maybe_get()
                .and_then(|c| c.get(&logger.profile_id))
                .map(|profile| profile.settings.display_name.as_str())
            else {
                return void().boxed();
            };

            return logger
                .view(profile_name, self.monospace_font.clone())
                .map(move |message| Message::MinecraftLogger {
                    window: id,
                    message,
                })
                .boxed();
        };

        let screen_view = match &self.screen {
            Screen::Profiles => screen::profiles::view(
                &self.cached_profiles,
                &self.running_profiles,
                self.monospace_font.clone(),
                self.settings.appearance.sidebar_placement,
            )
            .map(Message::Profiles)
            .boxed(),
            Screen::Settings(screen) => screen
                .view(
                    &self.settings,
                    &self.theme,
                    self.monospace_font.clone(),
                    &self.locale,
                    &self.fonts,
                )
                .map(Message::Settings)
                .boxed(),
            Screen::Accounts(screen) => screen
                .view(
                    &self.account_data,
                    &self.cached_account_skins,
                    self.settings.appearance.sidebar_placement,
                )
                .map(Message::Accounts)
                .boxed(),
            Screen::ProfileSettings(screen) => {
                if let Some(inst) = self
                    .cached_profiles
                    .maybe_get()
                    .and_then(|c| c.get(&screen.profile_id))
                {
                    screen
                        .view(
                            inst,
                            self.monospace_font.clone(),
                            self.system
                                .as_ref()
                                .map(|system| system.total_memory() / (1024 * 1024)),
                        )
                        .map(Message::ProfileSettings)
                        .boxed()
                } else {
                    void().boxed()
                }
            }
            Screen::Modrinth(screen) => {
                if let Some(inst) = self
                    .cached_profiles
                    .maybe_get()
                    .and_then(|c| c.get(&screen.profile_id))
                {
                    screen
                        .view(
                            self.monospace_font.clone(),
                            self.theme(self.main_window_id),
                            &inst.rinth_meta,
                            &self.cached_modrinth_categories,
                            self.settings.modrinth.show_amount,
                            self.settings.modrinth.no_ai,
                            self.settings.modrinth.project_info_split,
                            self.settings.appearance.sidebar_placement,
                            &self.compact_decimal_formatter,
                        )
                        .map(Message::Modrinth)
                        .boxed()
                } else {
                    void().boxed()
                }
            }
        };

        let screen_sidebar = match &self.screen {
            Screen::Profiles => Some(
                screen::profiles::sidebar(
                    &self.settings.appearance.icon,
                    self.cached_profiles.is_loading(),
                )
                .map(Message::Profiles)
                .boxed(),
            ),
            Screen::Settings(screen) => Some(
                screen
                    .sidebar(&self.settings.appearance.icon)
                    .map(Message::Settings)
                    .boxed(),
            ),
            Screen::Accounts(screen) => Some(
                screen
                    .sidebar(&self.settings.appearance.icon)
                    .map(Message::Accounts)
                    .boxed(),
            ),
            Screen::ProfileSettings(screen) => {
                if let Some(profile) = self
                    .cached_profiles
                    .maybe_get()
                    .and_then(|c| c.get(&screen.profile_id))
                {
                    Some(
                        screen
                            .sidebar(
                                profile,
                                self.settings.appearance.sidebar_placement,
                                &self.settings.appearance.icon,
                            )
                            .map(Message::ProfileSettings)
                            .boxed(),
                    )
                } else {
                    None
                }
            }
            Screen::Modrinth(_) => None, // modrinth doesn't have a sidebar
        }
        .map(|sidebar| {
            container(sidebar)
                .style(weakest_container)
                .padding(PAGE_PADDING)
        });

        let nav_btn = |icon, txt, message, selected| {
            button(row![icon, text(txt)].spacing(PAIR_SPACING).align_y(Center))
                .on_press(message)
                .style(if selected {
                    button::primary
                } else {
                    weakest_button
                })
        };

        let back_btn = |txt, message| {
            button(
                container(
                    row![icons::arrow_left().view(), text(txt)]
                        .spacing(PAIR_SPACING)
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

        let navbar = container(match &self.screen {
            Screen::ProfileSettings(_) => back_btn(
                fl!("navbar-profiles"),
                Message::ProfileSettings(screen::profile_settings::Message::Close),
            )
            .boxed(),
            Screen::Modrinth(_) => back_btn(
                fl!("inst-settings-back-title"),
                Message::Modrinth(screen::modrinth::Message::Close),
            )
            .boxed(),
            _ => {
                let (accounts_text, accounts_icon) = if let Some(launcher_uuid) =
                    &self.account_data.primary_account
                    && let Some(Account { username, .. }) =
                        self.account_data.accounts.get(launcher_uuid)
                {
                    (
                        username.to_string(),
                        self.cached_account_skins
                            .get(launcher_uuid)
                            .map(|skin| {
                                image(skin)
                                    .width(icons::DEFAULT_SIZE)
                                    .height(icons::DEFAULT_SIZE)
                                    .boxed()
                            })
                            .unwrap_or_else(|| icons::user().view().boxed()),
                    )
                } else {
                    (fl!("navbar-accounts"), icons::user().view().boxed())
                };

                row![
                    nav_btn(
                        icons::profiles().view().boxed(),
                        fl!("navbar-profiles"),
                        Message::NavbarScreen(NavbarScreen::Profiles),
                        matches!(self.screen, Screen::Profiles)
                    ),
                    nav_btn(
                        icons::settings().view().boxed(),
                        fl!("navbar-settings"),
                        Message::NavbarScreen(NavbarScreen::Settings),
                        matches!(self.screen, Screen::Settings { .. })
                    ),
                    space::horizontal(),
                    popover(
                        nav_btn(
                            accounts_icon,
                            accounts_text,
                            if self.account_data.accounts.len() <= 1
                                || matches!(self.screen, Screen::Accounts(_))
                            {
                                Message::NavbarScreen(NavbarScreen::Accounts)
                            } else {
                                Message::PopAccountMenu
                            },
                            self.account_menu_popped || matches!(self.screen, Screen::Accounts(_))
                        ),
                        self.account_menu_popped.then(|| {
                            container(
                                column![
                                    scrollable(column(self.account_data.accounts.iter().map(
                                        |(uuid, account)| {
                                            popover_btn(
                                                Some(
                                                    if let Some(skin) =
                                                        self.cached_account_skins.get(&uuid)
                                                    {
                                                        image(skin).height(32).width(32).boxed()
                                                    } else {
                                                        icons::user().size(32.0).view().boxed()
                                                    },
                                                ),
                                                &account.username,
                                            )
                                            .on_press(Message::SelectedAccount(*uuid))
                                            .height(48)
                                        }
                                    )))
                                    .height(Fit.max(96)),
                                    rule::horizontal(1),
                                    popover_btn(Some(icons::user().view()), fl!("navbar-accounts"))
                                        .on_press(Message::NavbarScreen(NavbarScreen::Accounts))
                                ]
                                .spacing(PAIR_SPACING),
                            )
                            .padding(TOOLTIP_PADDING)
                            .style(container::bordered_box)
                            .width(200)
                            .height(Fit.max(250))
                        })
                    )
                    .on_close(Message::CloseAccountMenu)
                    .gap(TOOLTIP_GAP)
                    .position(popover::Position::Bottom)
                ]
                .spacing(PAGE_SPACING)
                .boxed()
            }
        })
        .padding(ITEM_PADDING)
        .width(Fill);

        let content = if let Some(sidebar) = screen_sidebar {
            match self.settings.appearance.sidebar_placement {
                SidebarPlacement::Left => vertical_split(
                    sidebar,
                    column![navbar, screen_view],
                    self.settings.appearance.sidebar_split,
                    Message::SidebarDrag,
                )
                .style(split_sidebar_style)
                .boxed(),
                SidebarPlacement::Right => vertical_split(
                    column![navbar, screen_view],
                    sidebar,
                    1.0 - self.settings.appearance.sidebar_split,
                    |s| Message::SidebarDrag(1.0 - s),
                )
                .style(split_sidebar_style)
                .boxed(),
            }
        } else {
            column![navbar, screen_view].boxed()
        };

        let toasts = right(
            scrollable(
                container(
                    column(self.toaster.iter().map(|(id, toast)| {
                        container(
                            row![
                                container(void())
                                    .height(Fill)
                                    .width(4)
                                    .style(match toast.status {
                                        toaster::Status::Primary => container::primary,
                                        toaster::Status::Success => container::success,
                                        toaster::Status::Warning => container::warning,
                                        toaster::Status::Danger => container::danger,
                                    }),
                                text(&toast.body)
                                    .width(120)
                                    .height(56)
                                    .ellipsis(text::Ellipsis::End)
                                    .wrapping(text::Wrapping::WordOrGlyph)
                                    .center(),
                                button(icons::x().view())
                                    .on_press_with(|| Message::DismissToast(id.clone()))
                                    .style(button::text)
                                    .padding(padding::right(4))
                            ]
                            .align_y(Center)
                            .spacing(ITEM_SPACING),
                        )
                        .style(container::bordered_box)
                        .width(170)
                        .height(64)
                    }))
                    .spacing(PAGE_SPACING)
                    .padding(PAGE_PADDING),
                )
                .align_bottom(Fill),
            )
            .spacing(SCROLLABLE_SPACING)
            .anchor_bottom(),
        );

        let mut view = stack![content, toasts];

        if let Some(active_modal) = &self.modal {
            view = view.extend([
                opaque(container(void()).height(Fill).width(Fill).style(backdrop)).boxed(),
                center(
                    container(
                        match active_modal {
                            Modal::ProfileCreation(modal) => modal
                                .view(
                                    &self.cached_version_manifest,
                                    &self.cached_loaders,
                                    self.monospace_font.clone(),
                                )
                                .map(modal::Message::ProfileCreation)
                                .boxed(),
                            Modal::ChangeProfileName(modal) => {
                                modal.view().map(modal::Message::ChangeProfileName).boxed()
                            }
                            Modal::OfflineAccountCreation(modal) => modal
                                .view()
                                .map(modal::Message::OfflineAccountCreation)
                                .boxed(),
                            Modal::JavaPicker(modal) => {
                                if let Some(profile) = self
                                    .cached_profiles
                                    .maybe_get()
                                    .and_then(|c| c.get(&modal.profile_id))
                                {
                                    modal
                                        .view(
                                            self.cached_java_installations.as_deref(),
                                            &self.cached_java_products,
                                            profile.settings.java.home.as_ref(),
                                            self.monospace_font.clone(),
                                        )
                                        .map(modal::Message::JavaPicker)
                                        .boxed()
                                } else {
                                    void().boxed()
                                }
                            }
                            Modal::ModrinthLink(uri) => modal::modrinth_link::view(
                                &uri,
                                self.settings.modrinth.no_link_dialog,
                            )
                            .map(modal::Message::ModrinthLink)
                            .boxed(),
                            Modal::Error { title, error } => {
                                modal::error::view(&title, &error, self.monospace_font.clone())
                                    .boxed()
                            }
                            Modal::MinecraftLogsUpload(link) => {
                                modal::minecraft_logs_upload::view(link.as_ref())
                                    .map(modal::Message::MinecraftLogsUpload)
                                    .boxed()
                            }
                            Modal::OAuth(oauth) => oauth.view().map(modal::Message::OAuth).boxed(),
                            Modal::PreparingForDownload(title) => {
                                modal::downloading::view_prep(&title).boxed()
                            }
                            Modal::Downloading => {
                                if let Some(Download { id, progress, .. }) = self.download.as_ref()
                                    && let Some(request) = self.download_requests.get(&id)
                                {
                                    modal::downloading::view_progress(
                                        progress.files_downloaded,
                                        progress.files_total,
                                        self.monospace_font.clone(),
                                        &request,
                                    )
                                    .boxed()
                                } else {
                                    void().boxed()
                                }
                            }
                            Modal::DownloadErrors(errors) => {
                                modal::downloading::view_errors(errors, self.monospace_font.clone())
                                    .boxed()
                            }
                            Modal::ArgumentPresets(argument_presets) => argument_presets
                                .view(
                                    &self.cached_argument_presets,
                                    &self.cached_path_binaries,
                                    self.monospace_font.clone(),
                                    if let Some(java_installations) =
                                        &self.cached_java_installations
                                    {
                                        self.cached_profiles
                                            .maybe_get()
                                            .and_then(|c| {
                                                let home = c
                                                    .get(&argument_presets.profile_id)?
                                                    .settings
                                                    .java
                                                    .home
                                                    .clone()?;
                                                java_installations
                                                    .iter()
                                                    .find(|installation| installation.home == home)
                                            })
                                            .map(|installation| installation.major)
                                    } else {
                                        None
                                    },
                                )
                                .map(modal::Message::ArgumentPresets)
                                .boxed(),
                            Modal::SkinViewer(uuid) => {
                                if let Some(handle) = self.cached_account_skins.get(uuid).cloned() {
                                    modal::skin_viewer::view(handle).boxed()
                                } else {
                                    void().boxed()
                                }
                            }
                            Modal::HttpCacheClearing => modal::http_cache_clearing::view().boxed(),
                            Modal::KillProfile(_) => modal::kill_profile::view()
                                .map(modal::Message::KillProfile)
                                .boxed(),
                            Modal::UpdateCheck(update_check) => {
                                if let Some(Profile { rinth_meta, .. }) = self
                                    .cached_profiles
                                    .maybe_get()
                                    .and_then(|c| c.get(&update_check.profile_id))
                                {
                                    update_check
                                        .view(&rinth_meta, self.monospace_font.clone())
                                        .map(modal::Message::UpdateCheck)
                                        .boxed()
                                } else {
                                    void().boxed()
                                }
                            }
                            Modal::MoveProfileToTrash(_) => modal::move_profile_to_trash::view()
                                .map(modal::Message::MoveProfileToTrash)
                                .boxed(),
                        }
                        .map(Message::Modal),
                    )
                    .style(modal_style),
                )
                .boxed(),
            ]);
        }

        view.boxed()
    }

    fn start_download(&mut self, request: DownloadRequest) -> Task<Message> {
        let client = self.http_client.clone();

        let prep_download_title = match &request {
            DownloadRequest::Profile(_) => modal::downloading::PrepTitle::Minecraft,
            DownloadRequest::Java(_) => modal::downloading::PrepTitle::Java,
            DownloadRequest::Modrinth { .. } => modal::downloading::PrepTitle::Modrinth,
            DownloadRequest::AuthlibPatch(_) | DownloadRequest::AuthlibInjector => {
                modal::downloading::PrepTitle::ElyPatch
            }
        };

        let id = self.next_download_id;
        self.next_download_id += 1;

        let (task, handle) = Task::abortable(match &request {
            DownloadRequest::Profile(profile_id) => {
                let Some(profile) = self
                    .cached_profiles
                    .maybe_get()
                    .and_then(|c| c.get(profile_id))
                else {
                    return Task::none();
                };

                let version = profile.metadata.version.clone();
                let install = profile.metadata.install.clone();

                let version_detail_data = self
                    .cached_version_manifest
                    .maybe_get()
                    .and_then(|c| c.versions.iter().find(|v| *v.id == version))
                    .cloned();

                let prefer_ely_patch = profile.settings.use_ely_patch == UseElyPatch::Always
                    || (profile.settings.use_ely_patch == UseElyPatch::WithElyAccount
                        && self.account_data.is_primary_ely());

                let auto_java_install_preferred = self.settings.java.download_java
                    == settings::DownloadJava::Always
                    || (self.settings.java.download_java
                        == settings::DownloadJava::RequiredIsMissing
                        && profile.settings.java.home.is_none());
                let available_java_installs =
                    self.cached_java_installations
                        .as_ref()
                        .map(|installations| {
                            installations
                                .iter()
                                .map(|install| install.major)
                                .collect::<Vec<u16>>()
                        });
                let java_products = self.cached_java_products.maybe_get().cloned();
                let patched_authlib_versions = self.patched_authlib_versions.clone();
                let authlib_injector = self.authlib_injector.clone();

                Task::perform(
                    async move {
                        // check if version detail is already cached
                        let version_detail_path =
                            VERSIONS_DIR.join(&version).join(format!("{version}.json"));

                        let redownload_version_detail = if version_detail_path.exists()
                            && let Some(mojang::Version {
                                sha1: expected_checksum,
                                ..
                            }) = version_detail_data.as_ref()
                        {
                            use sha1::{Digest, Sha1};

                            let bytes = fs::read(&version_detail_path).await?;

                            let digest = Sha1::digest(bytes);
                            let checksum: String =
                                digest.iter().map(|b| format!("{b:02x}")).collect();

                            *expected_checksum != checksum
                        } else {
                            true
                        };

                        let version_detail: VersionDetail = if !redownload_version_detail {
                            let detail = fs::read_to_string(&version_detail_path).await?;
                            serde_json::from_str(&detail)?
                        } else {
                            let version_detail_url = if let Some(found_url) =
                                version_detail_data.map(|data| data.url)
                            {
                                found_url
                            } else {
                                let version_manifest =
                                    mojang::get_version_manifest(&client).await?;

                                version_manifest.versions.into_iter().find(|v| v.id == version).map(|v| v.url).ok_or(Error::Whatever(format!("failed to find version detail url for version {version}. check game files")))?
                            };

                            let detail: VersionDetail = client
                                .get(&version_detail_url)
                                .send()
                                .await?
                                .error_for_status()?
                                .json()
                                .await?;

                            let detail_str = serde_json::to_string(&detail)?;

                            if let Some(parent) = version_detail_path.parent() {
                                fs::create_dir_all(parent).await?;
                            }

                            fs::write(&version_detail_path, detail_str).await?;

                            detail
                        };

                        let java_version =
                            if let Some(java_version) = version_detail.java_version.clone() {
                                java_version
                            } else {
                                mojang::JavaVersion {
                                    component: "jre-legacy".into(),
                                    major_version: 8,
                                }
                            };

                        let minecraft_download_entries = mojang::get_minecraft_entries(
                            version_detail,
                            &client,
                            prefer_ely_patch,
                            &patched_authlib_versions,
                            &authlib_injector,
                        )
                        .await?;

                        let mut entries = minecraft_download_entries;

                        if let LoaderInstall::Pending {
                            loader,
                            loader_version: Some(loader_version),
                        } = install
                        {
                            async fn fabric_process(
                                meta: &'static str,
                                additional_libraries: Option<&'static str>,
                                version: &str,
                                loader_version: String,
                                client: &reqwest::Client,
                            ) -> Result<(Vec<DownloadEntry>, VersionDetail), Error>
                            {
                                let version_detail = fabric_quilt::get_version_detail(
                                    meta,
                                    additional_libraries,
                                    &version,
                                    &loader_version,
                                    &client,
                                )
                                .await?;

                                Ok((
                                    fabric_quilt::get_download_entries(&version_detail),
                                    version_detail,
                                ))
                            }

                            async fn forge_process(
                                meta: &'static str,
                                loader_version: &str,
                                client: &reqwest::Client,
                            ) -> Result<(Vec<DownloadEntry>, VersionDetail), Error>
                            {
                                let version_detail = forge_neoforge::get_version_detail(
                                    meta,
                                    loader_version,
                                    client,
                                )
                                .await?;

                                Ok((
                                    forge_neoforge::get_download_entries(&version_detail),
                                    version_detail,
                                ))
                            }

                            match loader {
                                Loader::Fabric => {
                                    let prefix =
                                        format!("fabric-loader-{loader_version}-{version}");

                                    let (new_entries, version_detail) = fabric_process(
                                        fabric_quilt::FABRIC_META,
                                        None,
                                        &version,
                                        loader_version,
                                        &client,
                                    )
                                    .await?;

                                    entries.extend(new_entries);

                                    let folder = VERSIONS_DIR.join(&prefix);

                                    fs::create_dir_all(&folder).await?;

                                    let version_detail = serde_json::to_string(&version_detail)?;

                                    fs::write(folder.join(format!("{prefix}.json")), version_detail)
                                        .await?
                                }
                                Loader::Quilt => {
                                    let prefix = format!("quilt-loader-{loader_version}-{version}");

                                    let (new_entries, version_detail) = fabric_process(
                                        fabric_quilt::QUILT_META,
                                        None,
                                        &version,
                                        loader_version,
                                        &client,
                                    )
                                    .await?;

                                    entries.extend(new_entries);

                                    let folder = VERSIONS_DIR.join(&prefix);

                                    fs::create_dir_all(&folder).await?;

                                    let version_detail = serde_json::to_string(&version_detail)?;

                                    fs::write(
                                        folder.join(format!("{prefix}.json")),
                                        version_detail,
                                    )
                                    .await?;
                                }
                                Loader::NeoForge => {
                                    let prefix = format!("neoforge-{loader_version}");

                                    let (new_entries, version_detail) = forge_process(
                                        forge_neoforge::NEOFORGE_META,
                                        &loader_version,
                                        &client,
                                    )
                                    .await?;

                                    entries.extend(new_entries);

                                    let folder = VERSIONS_DIR.join(&prefix);

                                    fs::create_dir_all(&folder).await?;

                                    let version_detail = serde_json::to_string(&version_detail)?;

                                    fs::write(
                                        folder.join(format!("{prefix}.json")),
                                        version_detail,
                                    )
                                    .await?;
                                }
                                Loader::Forge => {
                                    let prefix = format!("{version}-forge-{loader_version}");

                                    let (new_entries, version_detail) = forge_process(
                                        forge_neoforge::FORGE_META,
                                        &loader_version,
                                        &client,
                                    )
                                    .await?;

                                    entries.extend(new_entries);

                                    let folder = VERSIONS_DIR.join(&prefix);

                                    fs::create_dir_all(&folder).await?;

                                    let version_detail = serde_json::to_string(&version_detail)?;

                                    fs::write(
                                        folder.join(format!("{prefix}.json")),
                                        version_detail,
                                    )
                                    .await?;
                                }
                                Loader::Ornithe => {
                                    let prefix =
                                        format!("ornithe-loader-{loader_version}-{version}");

                                    let (new_entries, version_detail) = fabric_process(
                                        fabric_quilt::ORNITHE_META,
                                        Some(fabric_quilt::ORNITHE_ADDITIONAL_LIBRARIES),
                                        &version,
                                        loader_version,
                                        &client,
                                    )
                                    .await?;

                                    entries.extend(new_entries);

                                    let folder = VERSIONS_DIR.join(&prefix);

                                    fs::create_dir_all(&folder).await?;

                                    let version_detail = serde_json::to_string(&version_detail)?;

                                    fs::write(
                                        folder.join(format!("{prefix}.json")),
                                        version_detail,
                                    )
                                    .await?;
                                }
                                Loader::Vanilla => {}
                            }
                        };

                        if auto_java_install_preferred
                            && available_java_installs.is_some_and(|installs| {
                                !installs.contains(&java_version.major_version)
                            })
                        {
                            let java_entries = mojang::get_java_entries(
                                java_version.component,
                                java_products,
                                &client,
                            )
                            .await?;

                            entries.extend(java_entries);
                        };

                        Ok(entries)
                    },
                    move |result: Result<Vec<DownloadEntry>, Error>| {
                        Message::DownloadEntriesReceived {
                            id,
                            result: Box::new(result),
                        }
                    },
                )
            }
            DownloadRequest::Java(component) => {
                let component = component.clone();
                let products = self.cached_java_products.maybe_get().cloned();

                Task::perform(
                    async move { Ok(mojang::get_java_entries(component, products, &client).await?) },
                    move |result: Result<Vec<DownloadEntry>, Error>| {
                        Message::DownloadEntriesReceived {
                            id,
                            result: Box::new(result),
                        }
                    },
                )
            }
            DownloadRequest::Modrinth {
                profile_id,
                project_type,
                versions,
            } => {
                let Some(Profile { path, .. }) = self
                    .cached_profiles
                    .maybe_get()
                    .and_then(|c| c.get(profile_id))
                else {
                    return Task::none();
                };

                let project_folder = path.join(MINECRAFT_DIR).join(match project_type {
                    ModrinthProjectType::Mod => "mods",
                    ModrinthProjectType::Resourcepack => "resourcepacks",
                    ModrinthProjectType::Shader => "shaderpacks",
                    other => todo!(
                        "project download path for modrinth not implemented. project type: {:?}",
                        other
                    ),
                });

                let entries = modrinth::versions_to_batch(versions, &project_folder);

                Task::done(Message::DownloadEntriesReceived {
                    id,
                    result: Box::new(Ok(entries)),
                })
            }
            DownloadRequest::AuthlibPatch(version) => {
                let version = version.clone();

                let Some(patched_authlib_versions) = &self.patched_authlib_versions else {
                    return Task::none();
                };

                let result = ely_patch::get_entry_for_authlib(&version, patched_authlib_versions);

                Task::done(Message::DownloadEntriesReceived {
                    id,
                    result: Box::new(result.map(|entry| vec![entry])),
                })
            }
            DownloadRequest::AuthlibInjector => {
                let Some(authlib_injector) = &self.authlib_injector else {
                    return Task::none();
                };

                Task::done(Message::DownloadEntriesReceived {
                    id,
                    result: Box::new(Ok(vec![ely_patch::get_authlib_injector_entry(
                        authlib_injector,
                    )])),
                })
            }
        });

        self.download_requests.insert(id, request);

        self.prep_download_handle = Some(handle);

        self.queue_modal(Modal::PreparingForDownload(prep_download_title));

        task
    }
}

pub mod toaster {
    pub struct Toast {
        pub body: String,
        pub status: Status,
    }

    pub enum Status {
        Primary,
        Success,
        Warning,
        Danger,
    }

    pub const TOAST_TIMEOUT_SECS: u64 = 5;

    pub fn primary(body: impl ToString) -> Toast {
        Toast {
            body: body.to_string(),
            status: Status::Primary,
        }
    }

    pub fn success(body: impl ToString) -> Toast {
        Toast {
            body: body.to_string(),
            status: Status::Success,
        }
    }

    pub fn warning(body: impl ToString) -> Toast {
        Toast {
            body: body.to_string(),
            status: Status::Warning,
        }
    }

    pub fn danger(body: impl ToString) -> Toast {
        Toast {
            body: body.to_string(),
            status: Status::Danger,
        }
    }
}
