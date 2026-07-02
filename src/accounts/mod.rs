pub mod ely;
pub mod msa;
pub mod offline;
pub mod skin;
pub mod types;

use serde::{Deserialize, Serialize};
use skin::Skin;

use crate::error::Localizable;
use snafu::prelude::*;

// define base types
#[derive(Debug, Clone, Deserialize)]
pub struct DeviceCode {
    pub user_code: String,
    pub device_code: String,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum OAuthType {
    #[default]
    Msa,
    Ely,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub enum AccountType {
    Ely,
    Msa,
    Offline,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct AccountToken {
    pub access_token: String,
    // Ely.by tokens don't expire
    pub refresh_token: Option<String>,
    pub expires_at: Option<u64>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct Account {
    pub token: Option<AccountToken>,
    pub skin: Skin,
    pub uuid: String,
    pub name: String,
    pub kind: AccountType,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum TokenPollResult {
    Success {
        access_token: String,
        refresh_token: Option<String>,
    },
    Error {
        error: String,
        message: Option<String>,
    },
}

const TOKEN_INTERVAL_DURATION: std::time::Duration = std::time::Duration::from_secs(5);

#[derive(Debug, Snafu)]
pub enum OAuthError {
    #[snafu(display("{}", source.localize()))]
    NetworkError { source: reqwest::Error },
    #[snafu(display("image parsing error: {source}"))] // this really shouldn't happen too often
    ImageError { source: image::ImageError },
    #[snafu(whatever, display("{message}"))]
    Whatever { message: String },
}

pub type OAuthResult<T> = Result<T, OAuthError>;
