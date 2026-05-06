use iced::widget::qr_code;

use crate::accounts::base::{AuthResult, DeviceCodeResponse, OAuthResponse, OAuthType};

pub(crate) struct OAuthPopup {
    pub open: bool,
    pub provider: OAuthType,
    pub user_code: String,
    pub qr_code: Option<qr_code::Data>,
    pub cancel: Option<iced::task::Handle>,
}

impl Default for OAuthPopup {
    fn default() -> Self {
        Self {
            open: false,
            provider: OAuthType::Ely,
            user_code: String::new(),
            qr_code: None,
            cancel: None,
        }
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
    PollEnd(OAuthResponse),
    AuthEnd(AuthResult),
    CodeStart(OAuthType),
    CodeEnd(DeviceCodeResponse),
    CancelPopup,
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
            Some("empty")
        } else if username.len() < 3 {
            Some("short")
        } else if username.len() > 16 {
            Some("long")
        } else if !username.chars().all(|c| c.is_alphanumeric() || c == '_') {
            Some("invalid")
        } else {
            None
        };

        self.error_key.is_some()
    }
}
