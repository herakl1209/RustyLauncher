use std::collections::HashMap;
use std::io::Cursor;
use std::path::PathBuf;
use std::time::Duration;

use crate::fl;
use crate::{DATA_DIR, Error};
use bytes::Bytes;
use iced::futures::channel::oneshot;
use iced::task::{Straw, sipper};
use image::{DynamicImage, ImageFormat, imageops};
use indexmap::IndexMap;
use oauth2::basic::BasicClient;
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, CsrfToken, PkceCodeChallenge, RedirectUrl, Scope,
    TokenUrl,
};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use tiny_http::{Header, Response, Server, StatusCode};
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

const AUTH_URL: &str = "https://account.ely.by/oauth2/v1";
const TOKEN_URL: &str = "https://account.ely.by/api/oauth2/v1/token";

const AUTH_TIMEOUT: Duration = Duration::from_mins(5);

const SUCCESS_REDIRECT_URL: &str = match option_env!("AUTH_SUCCESS_REDIRECT_URL") {
    Some(success_redirect_url) => success_redirect_url,
    None => "https://rustylauncher.codeberg.page/oauth/success.html",
};

const FAIL_REDIRECT_URL: &str = match option_env!("AUTH_FAIL_REDIRECT_URL") {
    Some(fail_redirect_url) => fail_redirect_url,
    None => "https://rustylauncher.codeberg.page/oauth/fail.html",
};

pub fn oauth_step(
    client: reqwest::Client,
    mut cancel: oneshot::Receiver<()>,
) -> impl Straw<String, String, Error> {
    sipper(async move |mut output| {
        use oauth2::TokenResponse;

        let device_code_listener =
            Server::http("127.0.0.1:0").map_err(|e| Error::Whatever(e.to_string()))?;
        let Some(device_code_ip) = device_code_listener.server_addr().to_ip() else {
            return Err(Error::Whatever(
                "failed to get device code listener port".into(),
            ));
        };

        let device_code_redirect = format!("http://{device_code_ip}/callback");

        let oauth_client = BasicClient::new(ClientId::new(ELY_CLIENT_ID.into()))
            .set_auth_uri(AuthUrl::new(AUTH_URL.into())?)
            .set_token_uri(TokenUrl::new(TOKEN_URL.into())?)
            .set_redirect_uri(RedirectUrl::new(device_code_redirect)?);

        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();

        let (auth_url, csrf) = oauth_client
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new("minecraft_server_session account_info".into()))
            .set_pkce_challenge(challenge)
            .url();

        output.send(auth_url.to_string()).await;

        let code = tokio::task::spawn_blocking(move || -> Result<String, Error> {
            while cancel.try_recv().is_ok() {
                let Some(request) = device_code_listener.recv_timeout(AUTH_TIMEOUT)? else {
                    continue;
                };

                let url = Url::parse("http://127.0.0.1")?.join(request.url())?;

                let params: HashMap<String, String> = url.query_pairs().into_owned().collect();

                let failed_response = |request: tiny_http::Request| -> Result<(), std::io::Error> {
                    request.respond(
                        Response::empty(StatusCode::from(302)).with_header(
                            Header::from_bytes("Location", FAIL_REDIRECT_URL)
                                .expect("failed to create header for oauth fail"),
                        ),
                    )
                };

                if params
                    .get("state")
                    .is_none_or(|state| state != csrf.secret())
                {
                    failed_response(request)?;

                    return Err(Error::Whatever("callback's state doesn't match".into()));
                }

                if let Some(error) = params.get("error") {
                    failed_response(request)?;

                    return Err(Error::Whatever(format!("oauth failed with error: {error}")));
                }

                let Some(code) = params.get("code").cloned() else {
                    failed_response(request)?;

                    return Err(Error::Whatever("callback returned no code".into()));
                };

                request.respond(
                    Response::empty(StatusCode::from(302)).with_header(
                        Header::from_bytes("Location", SUCCESS_REDIRECT_URL)
                            .expect("failed to create header for oauth success"),
                    ),
                )?;

                return Ok(code);
            }

            Err(Error::Whatever("cancelled".into()))
        })
        .await??;

        let oauth_http_client = oauth2_reqwest::ReqwestClient::from(client);

        let token = oauth_client
            .exchange_code(AuthorizationCode::new(code))
            .set_pkce_verifier(verifier)
            .request_async(&oauth_http_client)
            .await?;

        Ok(token.access_token().secret().clone())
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
    LinkReceived(String),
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
