use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::PathBuf,
};

use iced::{Task, Theme, theme::Mode, window};
use sweeten::widget::drag::DragEvent;

use crate::{
    Message,
    accounts::base::{AuthResult, DeviceCodeResponse, OAuthResponse, OAuthType},
    downloads::{DownloadFailure, DownloadPlan, DownloadRequest},
    instances::{Instance, InstanceMetadata, Loader},
    jarva::JavaInstall,
    moyang::{VersionManifest, VersionType},
    themes::SillyIcon,
};

// Extra enums for Messages and structs for Popups for main.rs
#[derive(Debug, Clone)]
pub(crate) enum OfflinePopupMessage {
    Open,
    Username(String),
    Close(bool),
}

#[derive(Debug, Clone)]
pub(crate) enum OAuthMessage {
    PollEnd(OAuthResponse),
    AuthEnd(AuthResult),
    CodeStart(OAuthType),
    CodeEnd(DeviceCodeResponse),
    CancelPopup,
}

#[derive(Debug, Clone)]
pub(crate) enum ManifestKind {
    Mojang(VersionManifest),
    Fabric((HashSet<String>, Vec<String>)),
    Quilt((HashSet<String>, Vec<String>)),
    Forge(HashMap<String, Vec<String>>),
    NeoForge(HashMap<String, Vec<String>>),
}

#[derive(Debug, Clone)]
pub(crate) enum InstancePopupMessage {
    Open,
    ManifestsLoaded(Result<ManifestKind, String>),
    NameChange(String),
    LoaderChange { loader: Loader, version: String },
    VersionChange(String),
    VersionTypeChange(VersionType),
    SearchChange(String),
    Refresh,
    Create,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) enum Log4R {
    Push(String),
    Details(bool),
    Cancel,
}

/// Logging usually consists of a stream with opening that is set directly in the starter function
/// and then, sending either an Error upon the stream's error or End if the process completes.
#[derive(Debug, Clone)]
pub(crate) enum UniversalLogging {
    Error(String),
    End(Option<String>), // additional metadata
}

#[derive(Debug, Clone)]
pub(crate) enum JavaMsg {
    MemChange(u32, JavaRam),
    JavaChange(JavaInstall),
    Term(bool),
    OptimizedDefaults(bool),
}

#[derive(Debug, Clone)]
pub(crate) enum DeleteSomething {
    AccountDataRequest,
    SettingsRequest,
    AccountData,
    Settings,
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceConfMsg {
    Open(Instance),
    OpenDelete(Instance),
    Java(JavaMsg),
    Page(InstConfPage),
    AddonPage(InstConfAddon),
    DeleteInput(String),
    DeleteConfirm,
    Close,
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceMsg {
    Play,
    HoveredInstance(Option<Instance>),
    ReorderInstances(DragEvent),
    KillRequest,
    Kill(PathBuf),
}

#[derive(Debug, Clone)]
pub(crate) enum DownloadMessage {
    Start {
        plan: DownloadPlan,
        request: DownloadRequest,
    },
    Tick,
    Finished,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) enum PrepMessage {
    Start(DownloadRequest),
    Ready {
        plan: DownloadPlan,
        request: DownloadRequest,
    },
    Failed(String),
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct DownloadErrorPopup {
    pub open: bool,
    pub failures: Vec<DownloadFailure>,
    pub show_details: bool,
}

impl DownloadErrorPopup {
    pub fn new() -> Self {
        Self {
            open: false,
            failures: Vec::new(),
            show_details: false,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum DownloadErrorMsg {
    ShowDetails(bool),
    Cancel,
}

#[derive(Debug, Clone, Copy)]
pub enum MenuInstances {
    Instance,
    Settings,
    Accounts,
}

pub enum Menu {
    Settings {
        page: SettingsPage,
    },
    Instance,
    Account,
    InstanceSettings {
        page: InstConfPage,
        instance: Option<Instance>,
    },
}

#[derive(Default)]
pub struct OfflinePopup {
    pub open: bool,
    pub username: String,
    pub error_key: Option<&'static str>,
}

impl OfflinePopup {
    pub fn check_errors(&mut self, username: &str) -> bool {
        self.error_key = if username.trim().is_empty() {
            Some("offline_account_popup_toasts.empty")
        } else if username.len() < 3 {
            Some("offline_account_popup_toasts.too_short")
        } else if username.len() > 16 {
            Some("offline_account_popup_toasts.too_long")
        } else if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
            Some("offline_account_popup_toasts.invalid_character")
        } else {
            None
        };

        self.error_key.is_some()
    }
}

pub struct InstanceCreationPopup {
    pub open: bool,
    pub name: String,
    pub name_changed: bool, // default version name = version, if the user doesn't change the name then it shall keep changing for each version
    pub meta: InstanceMetadata,
    pub ver_type: VersionType,
    pub ver_search: String,
    pub errors: Vec<&'static str>,
}

#[derive(Debug, Clone)]
pub enum InstConfPage {
    Java,
    Addons(InstConfAddon), // serves as basically the entire mods, shaderpacks, resourcepacks entry,
    Delete { input: String, error: bool }, // hidden page for the download button
}

#[derive(Debug, Clone, Copy)]
pub enum InstConfAddon {
    Mods,
    Shaderpacks,
    Resourcepacks,
}

#[derive(Debug, Clone)]
pub enum OpenThis {
    Link(String),
    Path(PathBuf),
}

impl InstanceCreationPopup {
    pub fn new() -> Self {
        Self {
            open: false,
            name: "My profile".to_string(),
            name_changed: true,
            meta: InstanceMetadata::default(),
            ver_type: VersionType::Release,
            ver_search: String::new(),
            errors: Vec::new(),
        }
    }
}

pub struct OAuthPopup {
    pub open: bool,
    pub provider: OAuthType,
    pub user_code: String,
    pub cancel: Option<iced::task::Handle>,
}

impl Default for OAuthPopup {
    fn default() -> Self {
        Self {
            open: false,
            provider: OAuthType::Ely,
            user_code: String::new(),
            cancel: None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum SettingsPage {
    Theming,
    About,
}

#[derive(Debug, Clone)]
pub(crate) enum SettingsMsg {
    ThemeSwitch(Theme),
    IconSwitch(SillyIcon),
    LocaleSwitch(String),
    ImportTheme,
    DeleteThings(DeleteSomething),
    PageSwitch(SettingsPage),
    SystemMode(Mode),
}

#[derive(Debug, Clone, Copy)]
pub enum JavaRam {
    Min,
    Max,
}

pub struct DiffusedText {
    pub target: &'static str,
    pub ticks: u64,
    pub duration_ms: u64,
    pub tick_rate: u64,
    pub current: String,
    pub resolved: bool,
    pub linger: u64, // ticks to wait after resolving
    pub done: bool,
}

pub enum LogLevel {
    Info,
    Warn,
    Error,
    Unknown,
}

pub(crate) struct LoggingPopup {
    pub title: String,
    pub lines: VecDeque<String>,
    pub capacity: usize,
    pub detailed: bool,
    pub target_instance: Option<PathBuf>,
    pub cancel_handle: Option<iced::task::Handle>,
}

impl LoggingPopup {
    pub fn new() -> Self {
        Self {
            title: "".into(),
            lines: VecDeque::new(),
            capacity: 1000, // capped limit for now
            detailed: false,
            target_instance: None,
            cancel_handle: None,
        }
    }

    pub fn start(&mut self, title: String, target: PathBuf) -> (window::Id, Task<Message>) {
        self.title = title;
        self.target_instance = Some(target);
        self.lines.clear();
        self.detailed = false;

        let (id, task) = window::open(window::Settings {
            size: iced::Size::new(600.0, 400.0),
            ..Default::default()
        });
        (id, task.discard())
    }

    pub fn parse_level(line: &str) -> LogLevel {
        if line.contains("/ERROR]") {
            LogLevel::Error
        } else if line.contains("/WARN]") {
            LogLevel::Warn
        } else if line.contains("/INFO]") {
            LogLevel::Info
        } else {
            LogLevel::Unknown
        }
    }

    pub fn push(&mut self, line: String) {
        if self.lines.len() == self.capacity {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }
}

pub(crate) enum RunningInstance {
    Silent(std::process::Child),
    Streaming(tokio::process::Child, iced::task::Handle),
}

pub(crate) struct DownloadPrep {
    pub label: TranslationKey,
    pub cancel: Option<iced::task::Handle>,
}

pub(crate) enum PipeEvent {
    Line(String),
    End(Option<String>), // optional metadata
}

// used for when you need translation but need another variable (only one sadly)
pub(crate) enum TranslationKey {
    Static(&'static str),
    WithName { key: &'static str, var: String },
}

impl TranslationKey {
    pub fn resolve(&self) -> String {
        match *self {
            Self::Static(k) => t!(k).to_string(),
            Self::WithName { key, ref var } => t!(key, var = var).to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum InstallEvent {
    Progress { step: usize, total: usize },
    Done,
    Error(String),
    Cancel,
}

#[derive(Default)]
pub(crate) struct ForgeInstallProgress {
    pub open: bool,
    pub title: String,
    pub step: usize,
    pub total: usize,
    pub cancel: Option<iced::task::Handle>,
}

#[derive(Default)]
pub(crate) struct ForgeErrors {
    pub open: bool,
    pub title: String,
    pub error: String,
}
