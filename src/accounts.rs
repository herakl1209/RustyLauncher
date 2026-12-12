use std::io::Cursor;
use std::path::PathBuf;

use crate::fl;
use crate::{DATA_DIR, Error};
use bytes::Bytes;
use iced::task::{Straw, sipper};
use iced::widget::qr_code;
use image::{DynamicImage, ImageFormat, imageops};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const ELY_CLIENT_ID: &str = match option_env!("ELY_CLIENT_ID") {
    Some(id) => id,
    None => "rustylauncher",
};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Account {
    pub username: String,
    pub uuid: Uuid,
    pub method: SigninMethod,
    pub access_token: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum SigninMethod {
    Ely,
    Offline,
}

impl std::fmt::Display for SigninMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ely => write!(f, "Ely.by"),
            Self::Offline => fl!("offline").fmt(f),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceCode {
    pub user_code: String,
    pub device_code: String,
}

const DEVICE_CODE_URL: &str = "https://account.ely.by/api/oauth2/v1/devicecode";

const DEFAULT_TOKEN_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5);

const TOKEN_URL: &str = "https://account.ely.by/api/oauth2/v1/token";

#[derive(Deserialize)]
#[serde(untagged)]
enum TokenPollResponse {
    Success { access_token: String },
    Failure { error: String, message: String },
}

pub fn oauth_step(client: reqwest::Client) -> impl Straw<String, String, Error> {
    sipper(async move |mut output| {
        let device_code: DeviceCode = client
            .post(DEVICE_CODE_URL)
            .form(&[
                ("client_id", ELY_CLIENT_ID),
                ("scope", "minecraft_server_session account_info"),
            ])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        output.send(device_code.user_code.clone()).await;

        let mut polling_interval = DEFAULT_TOKEN_POLL_INTERVAL;

        let access_token = loop {
            tokio::time::sleep(polling_interval).await;

            let response: TokenPollResponse = client
                .post(TOKEN_URL)
                .form(&[
                    ("client_id", ELY_CLIENT_ID),
                    ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                    ("device_code", &device_code.device_code),
                ])
                .send()
                .await?
                .json()
                .await?;

            match response {
                TokenPollResponse::Success { access_token } => break access_token,
                TokenPollResponse::Failure { error, message } => match error.as_str() {
                    "authorization_pending" => {}
                    "slow_down" => {
                        polling_interval =
                            polling_interval.saturating_add(DEFAULT_TOKEN_POLL_INTERVAL)
                    }
                    _ => {
                        log::error!(
                            "failed to acquire access_token. error: {error}, message: {message}."
                        );
                        return Err(Error::Whatever(format!(
                            "failed to acquire access token. error: {error}, message: {message}"
                        )));
                    }
                },
            }
        };

        Ok(access_token)
    })
}

const ACCOUNT_URL: &str = "https://account.ely.by/api/account/v1/info";

#[derive(Deserialize)]
struct ElyProfile {
    username: String,
    uuid: Uuid,
}

pub async fn get_account(access_token: String, client: &reqwest::Client) -> Result<Account, Error> {
    let profile: ElyProfile = client
        .get(ACCOUNT_URL)
        .bearer_auth(&access_token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Ok(Account {
        username: profile.username,
        uuid: profile.uuid,
        method: SigninMethod::Ely,
        access_token: Some(access_token),
    })
}

pub const DEVICE_CODE_USER_URL: &str = "https://account.ely.by/code";

pub fn generate_qr_code_data() -> Option<qr_code::Data> {
    qr_code::Data::new(DEVICE_CODE_USER_URL).ok()
}

pub fn create_offline_account(username: String) -> Account {
    let mut b = md5::compute(format!("OfflinePlayer:{username}")).0;
    b[6] = (b[6] & 0x0f) | 0x30;
    b[8] = (b[8] & 0x3f) | 0x80;

    Account {
        username,
        uuid: Uuid::from_bytes(b),
        method: SigninMethod::Offline,
        access_token: None,
    }
}

#[derive(Deserialize, Serialize, Default, Clone)]
pub struct AccountData {
    pub primary_account: Option<Uuid>,
    pub accounts: IndexMap<Uuid, Account>,
}

impl AccountData {
    pub fn fetch() -> Result<Self, Error> {
        if !Self::path().exists() {
            return Ok(Self::default());
        };

        let data = fs_err::read_to_string(&Self::path())?;
        let data: Self = serde_json::from_str(&data)?;

        Ok(data)
    }

    pub fn save(&self) -> Result<(), Error> {
        let encoded = serde_json::to_string(&self)?;

        fs_err::write(Self::path(), encoded)?;

        Ok(())
    }

    pub fn path() -> PathBuf {
        DATA_DIR.join("accounts.json")
    }

    pub fn primary_account(&self) -> Option<&Account> {
        self.primary_account
            .as_ref()
            .and_then(|uuid| self.accounts.get(uuid))
    }

    pub fn is_primary_ely(&self) -> bool {
        self.primary_account()
            .is_some_and(|account| account.method == SigninMethod::Ely)
    }
}

#[derive(Debug, Clone)]
pub enum OAuthStepMessage {
    UserCodeReceived(String),
    AccessTokenReceived(Result<String, Error>),
    AccountReceived(Result<Account, Error>),
}

pub const NEW_HEAD_WIDTH: u32 = 48;
pub const NEW_HEAD_HEIGHT: u32 = 48;

pub fn process_skin(bytes: Bytes) -> Result<Bytes, Error> {
    let image = image::load_from_memory_with_format(&bytes, ImageFormat::Png)?;

    let mut face = image.crop_imm(8, 8, 8, 8);
    let mut hat = image.crop_imm(40, 8, 8, 8);

    imageops::overlay(&mut face, &mut hat, 0, 0);

    let resize = imageops::resize(
        &face,
        NEW_HEAD_WIDTH,
        NEW_HEAD_HEIGHT,
        imageops::FilterType::Nearest,
    );

    let mut buf = Vec::new();
    DynamicImage::ImageRgba8(resize).write_to(Cursor::new(&mut buf), ImageFormat::Png)?;

    Ok(buf.into())
}

#[derive(Deserialize)]
struct Textures {
    #[serde(rename = "SKIN")]
    skin: TexturesSkin,
}

#[derive(Deserialize)]
struct TexturesSkin {
    url: String,
}

pub async fn get_skin_url(username: &str, client: &reqwest::Client) -> Result<String, Error> {
    let textures: Textures = client
        .get(format!("https://skinsystem.ely.by/textures/{username}"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Ok(textures.skin.url)
}
