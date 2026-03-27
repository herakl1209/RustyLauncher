use std::sync::{Arc, atomic::AtomicBool};

use iced::{Theme, theme::Mode, widget::qr_code};

use crate::{
    accounts::base::{AuthResult, DeviceCodeResponse, OAuthResponse, OAuthType},
    downloads::{DownloadFailure, DownloadPlan, DownloadRequest},
    ferris::SillyIcon,
    instances::{Instance, InstanceMetadata, Loader},
    jarva::JavaInstall,
    modloaders::fabrquil::FabricVersion,
    moyang::{VersionManifest, VersionType},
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
pub(crate) enum CachedManifest {
    Mojang(Result<VersionManifest, String>),
    Fabric(Result<Vec<FabricVersion>, String>),
    Quilt(Result<Vec<FabricVersion>, String>),
}

#[derive(Debug, Clone)]
pub(crate) enum InstancePopupMessage {
    Open,
    ManifestsLoaded(CachedManifest),
    NameChange(String),
    LoaderChange(Loader),
    VersionChange(String),
    VersionTypeChange(VersionType),
    SearchChange(String),
    Refresh,
    Create,
    Cancel,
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
    SettingsMenu { page: SettingsPage },
    InstanceMenu,
    AccountMenu,
}

#[derive(Default)]
pub struct OfflinePopup {
    pub open: bool,
    pub username: String,
    pub message: String,
}

pub struct InstanceCreationPopup {
    pub open: bool,
    pub name: String,
    pub name_changed: bool, // default version name = version, if the user doesn't change the name then it shall keep changing for each version
    pub meta: InstanceMetadata,
    pub ver_type: VersionType,
    pub ver_search: String,
    pub errors: String,
    pub quilt_versions: Option<Vec<FabricVersion>>,
    pub fabric_versions: Option<Vec<FabricVersion>>,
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

pub struct InstanceSettingsPopup {
    pub open: bool,
    pub selected_instance: Option<Instance>,
    pub page: InstConfPage,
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
            errors: String::new(),
            quilt_versions: None,
            fabric_versions: None,
        }
    }
}

impl InstanceSettingsPopup {
    pub fn new() -> Self {
        Self {
            open: false,
            selected_instance: None,
            page: InstConfPage::Java,
        }
    }
}

impl OfflinePopup {
    pub fn check_errors(&mut self, username: &str) -> bool {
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

pub struct OAuthPopup {
    pub open: bool,
    pub provider: OAuthType,
    pub user_code: String,
    pub qr_code: Option<qr_code::Data>,
    pub cancel: Arc<AtomicBool>,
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
