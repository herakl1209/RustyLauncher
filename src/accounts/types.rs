use iced::widget::qr_code;

use super::{Account, AccountToken, DeviceCode, OAuthError, OAuthType};
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct OAuthPopup {
    pub open: bool,
    pub provider: OAuthType,
    pub user_code: Option<String>,
    pub qr_code: Option<qr_code::Data>,
    pub cancel: Option<iced::task::Handle>,
}

#[derive(Debug, Clone)]
pub(crate) enum OfflinePopupMessage {
    Open,
    Username(String),
    Close(bool),
}

pub type ArcOAuthResult<T> = Result<T, Arc<OAuthError>>;

#[derive(Debug, Clone)]
pub(crate) enum OAuthMessage {
    Start(OAuthType),
    CodeCallback(ArcOAuthResult<DeviceCode>),
    TokenCallback(ArcOAuthResult<AccountToken>),
    AccountCallback(ArcOAuthResult<Account>),
    Cancel,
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
