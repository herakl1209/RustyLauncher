// Account struct and API handler

use crate::ping::*;
use crate::crash;
use base64::{Engine, engine::general_purpose};
use url::Url;
use std::collections::HashMap;
use std::sync::LazyLock;
use serde::{Serialize, Deserialize};
use image::{imageops};
use std::io::Read;

#[derive(Debug, Clone)]
pub enum ResponseType {
    Success(Account),
    PingFailed,
    OAuthFailed,
    EnvyFailure(String),
    InfoFetchFail,
    TokenFailure,
    EdgeCaseFailure,
}

#[derive(Debug, Clone)]
pub enum SkinResponseType {
    Success,
    TexturesNotFound,
    SkinNotFound
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct AccessToken {
    pub access_token: String,
    pub token_type: String
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Skin {
    pub skin: String,
    pub slim: bool,
    pub head: String
}

mod elyby {
    pub const SKIN_SYSTEM: &str = "https://skinsystem.ely.by/textures/";
    pub const OAUTH: &str = "https://account.ely.by/oauth2/v1";
    pub const EXCHANGE_POINT: &str = "https://account.ely.by/api/oauth2/v1/token";
    pub const ACCOUNT_INFO: &str = "https://account.ely.by/api/account/v1/info";
}

impl Skin {
    pub fn update(&mut self, username: &str) -> anyhow::Result<SkinResponseType> {
        let mut skin_addresses = ureq::get(&format!("{}{username}", elyby::SKIN_SYSTEM))
            .call()?;

        if skin_addresses.status().as_u16() == 204 {
            // ely by not found failure code, as seen in docs.ely.by
            return Ok(SkinResponseType::TexturesNotFound)
        }

        let textures: serde_json::Value = skin_addresses.body_mut().read_json()?;

        // We need the skin field
        if textures["SKIN"].is_null() {
            // This means the user doesn't have a skin?
            return Ok(SkinResponseType::SkinNotFound)
        }

        // In the SKIN return, if the skin is slim, it has metadata.
        let skin_data: &serde_json::Value = &textures["SKIN"];
        let slim = skin_data["metadata"]["model"].as_str() == Some("slim");

        // Now that we know the slim and have the skin_data, let's use the Url field to fetch the texture
        let skin_url = skin_data["url"].as_str()
            .ok_or_else(|| anyhow::anyhow!("skin data missing 'url' field"))?
            .to_string();

        let mut fetched_skin = ureq::get(skin_url)
            .call()?;

        let mut fetched_skin_bytes = Vec::new();
        fetched_skin.body_mut().as_reader().read_to_end(&mut fetched_skin_bytes)?;

        let cached_skin = general_purpose::STANDARD.encode(&fetched_skin_bytes);

        self.skin = cached_skin;
        self.slim = slim;

        self.extract_head()?;

        Ok(SkinResponseType::Success)
    }

    fn extract_head(&mut self) -> anyhow::Result<()> {
        let skin_bytes = general_purpose::STANDARD.decode(self.skin.clone())?;

        let skin_image = image::load_from_memory(&skin_bytes)?;

        let face = skin_image.crop_imm(8, 8, 8, 8);

        let hat = skin_image.crop_imm(40, 8, 8, 8);

        let mut head = face.to_rgba8();
        imageops::overlay(&mut head, &hat.to_rgba8(), 0, 0);

        let head = imageops::resize(
            &head,
            64,
            64,
            imageops::FilterType::Nearest
        );

        let mut buf = Vec::new();
        head.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)?;

        self.head = general_purpose::STANDARD.encode(&buf);
        Ok(())
    }

    pub fn update_offline(&mut self, skin: &str, slim: bool) -> SkinResponseType {
        let borrowing_from = match slim {
            true => SLIM_SKINS.clone(),
            false => CLASSIC_SKINS.clone()
        };

        let found_skin = borrowing_from.get(skin);
        match found_skin {
            Some(s) => {
                let encoded = general_purpose::STANDARD.encode(s);

                self.skin = encoded;
                self.slim = slim;

                if let Err(e) = self.extract_head() {
                    log::error!("Failed to extract head from skin: {e}");
                    return SkinResponseType::SkinNotFound
                }

                return SkinResponseType::Success
            },
            None => {
                return SkinResponseType::SkinNotFound
            }
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Account {
    pub token: AccessToken,
    pub registered_at: u64,
    pub id: u32,
    pub uuid: String,
    pub username: String,
    pub skin: Skin,
    pub offline: bool
}

const SUCCESS_HTML: &str = include_str!("./html/success.html");
const FAIL_HTML: &str = include_str!("./html/fail.html");

static CLASSIC_SKINS: LazyLock<HashMap<&str, &[u8]>> = LazyLock::new(|| {
    HashMap::from([
        ("alex", include_bytes!("./skins/wide/alex.png").as_slice()),
        ("ari", include_bytes!("./skins/wide/ari.png").as_slice()),
        ("efe", include_bytes!("./skins/wide/efe.png").as_slice()),
        ("kai", include_bytes!("./skins/wide/kai.png").as_slice()),
        ("makena", include_bytes!("./skins/wide/makena.png").as_slice()),
        ("noor", include_bytes!("./skins/wide/noor.png").as_slice()),
        ("steve", include_bytes!("./skins/wide/steve.png").as_slice()),
        ("sunny", include_bytes!("./skins/wide/sunny.png").as_slice()),
        ("zuri", include_bytes!("./skins/wide/zuri.png").as_slice()),
    ])
});

static SLIM_SKINS: LazyLock<HashMap<&str, &[u8]>> = LazyLock::new(|| {
    HashMap::from([
        ("alex", include_bytes!("./skins/slim/alex.png").as_slice()),
        ("ari", include_bytes!("./skins/slim/ari.png").as_slice()),
        ("efe", include_bytes!("./skins/slim/efe.png").as_slice()),
        ("kai", include_bytes!("./skins/slim/kai.png").as_slice()),
        ("makena", include_bytes!("./skins/slim/makena.png").as_slice()),
        ("noor", include_bytes!("./skins/slim/noor.png").as_slice()),
        ("steve", include_bytes!("./skins/slim/steve.png").as_slice()),
        ("sunny", include_bytes!("./skins/slim/sunny.png").as_slice()),
        ("zuri", include_bytes!("./skins/slim/zuri.png").as_slice()),
    ])
});

pub const SKIN_LIST: &[&str] = &[
    "Alex", "Ari", "Efe", "Kai", "Makena", "Noor", "Steve", "Sunny", "Zuri"
];

pub fn start_receiver(addr: String) -> anyhow::Result<Option<String>> {
    let server = tiny_http::Server::http(addr).map_err(|e| anyhow::anyhow!(e))?;
    log::debug!("Server listening on port 59381...");
    let request = server.recv()?;

    let url_str = format!("http://localhost{}", request.url());
    let parsed_url = Url::parse(&url_str)?;

    let code = parsed_url.query_pairs()
        .find(|(k, _)| k == "code")
        .map(|(_, v)| v.into_owned());

    let mut real_code = None;

    let (content, status_code) = match code {
        Some(c) if !c.is_empty() => {
            real_code = Some(c.clone());
            (
                SUCCESS_HTML.to_string(),
                tiny_http::StatusCode(200)
            )
        },
        _ => {
            log::warn!("Received an invalid code.");
            (
                FAIL_HTML.to_string(),
                tiny_http::StatusCode(400)
            )
        }
    };
    let sender = tiny_http::Response::from_string(content)
        .with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html"[..]).unwrap())
        .with_status_code(status_code);

    request.respond(sender)?;

    Ok(real_code)
}

pub fn internal_ely_v2() -> anyhow::Result<ResponseType> {
    // Check if ely.by is enabled...
    match std::env::var("ELYBY_ENABLED") {
        Ok(val) => match val.as_str() {
            "TRUE" => log::debug!("Ely.by is enabled!"),
            _ => {
                log::error!("Tried to call internal_ely_v2() while ELYBY_ENABLED wasn't set to TRUE!");
                crash("Something's broken. Internal_ely_v2() was called while ELYBY_ENABLED wasn't set to TRUE.")
            }
        },
        Err(_) => {
            log::error!("ELYBY_ENABLED environment variable is not set!");
            crash("Ely.by enabled env variable is not set!")
        }
    };

    let client_id = match std::env::var("ELYBY_CLIENT_ID") {
        Ok(val) => val,
        Err(_) => return Ok(ResponseType::EnvyFailure("ELYBY_CLIENT_ID".to_string()))
    };

    let client_secret = match std::env::var("ELYBY_CLIENT_SECRET") {
        Ok(val) => val,
        Err(_) => return Ok(ResponseType::EnvyFailure("ELYBY_CLIENT_SECRET".to_string()))
    };

    let redirect_uri = match std::env::var("ELYBY_REDIRECT_URI") {
        Ok(val) => val,
        Err(_) => return Ok(ResponseType::EnvyFailure("ELYBY_REDIRECT_URI".to_string()))
    };

    let tinyhttp_uri = match std::env::var("TINYHTTP_URI") {
        Ok(val) => val,
        Err(_) => return Ok(ResponseType::EnvyFailure("TINYHTTP_URI".to_string()))
    };

    if !ping_ely() {return Ok(ResponseType::PingFailed)}

    log::debug!("Ely.by responds...");

    let link = format!("{}?client_id={client_id}&redirect_uri={redirect_uri}&response_type=code&scope=minecraft_server_session+account_info", elyby::OAUTH);

    open::that(link)?;

    let code_received = start_receiver(tinyhttp_uri)?;

    let Some(code_received) = code_received else {
        return Ok(ResponseType::OAuthFailed)
    };

    let mut token_post = ureq::post(elyby::EXCHANGE_POINT)
        .send_form([
            ("client_id", &*client_id),
            ("client_secret", &*client_secret),
            ("redirect_uri", &*redirect_uri),
            ("grant_type", "authorization_code"),
            ("code", &*code_received)
        ])?;

    if !token_post.status().is_success() {
        return Ok(ResponseType::TokenFailure)
    };

    let token_json: AccessToken = token_post.body_mut().read_json()?;
    let token = token_json.access_token;

    let mut user_info_post = ureq::post(elyby::ACCOUNT_INFO)
        .header("Authorization", &format!("Bearer {token}"))
        .send_empty()?;

    if !user_info_post.status().is_success() {
        return Ok(ResponseType::InfoFetchFail)
    }

    let user_info_json: serde_json::Value = user_info_post.body_mut().read_json()?;

    let username = user_info_json["username"].as_str().unwrap_or("").to_string();

    let mut my_client = Account {
        token: AccessToken { access_token: token, token_type: "Bearer".to_string() },
        registered_at: user_info_json["registeredAt"].as_u64().unwrap_or(0),
        id: user_info_json["id"].as_u64().unwrap_or(0) as u32,
        uuid: user_info_json["uuid"].as_str().unwrap_or("").to_string(),
        username: username.clone(),
        skin: Skin::default(),
        offline: false
    };

    match my_client.skin.update(&username) {
        Ok(val) => match val {
            SkinResponseType::Success => log::debug!("Skin updated successfully for {}", username),
            SkinResponseType::SkinNotFound => log::warn!("Skin not found for {}", username),
            SkinResponseType::TexturesNotFound => log::warn!("Textures not found for {}", username)
        },
        Err(e) => log::error!("Error in updating skin: {:?}", e)
    };

    Ok(ResponseType::Success(my_client))
}

// this is basically just a wrapper for internal_authorization_flow, so we can return a normal responsetype and not a whole error
pub fn ely_oauth() -> ResponseType {
    let response = match internal_ely_v2() {
        Ok(val) => val,
        Err(e) => {
            log::error!("CRITICAL ERROR in AUTH Flow: {:?}", e);
            ResponseType::EdgeCaseFailure
        }
    };

    response
}

pub fn generate_offline_account(username: &str, skin: &str, slim: bool) -> Account {
    use chrono::{Utc};
    use uuid::{Uuid};

    let generated_uuid = Uuid::new_v3(
        &Uuid::NAMESPACE_DNS,
        format!("OfflinePlayer:{}", username).as_bytes()
    );

    let current_time = Utc::now().timestamp();
    let mut my_client = Account {
        token: AccessToken { access_token: "0".to_string(), token_type:"".to_string() },
        registered_at: current_time as u64,
        id: 0,
        uuid: generated_uuid.to_string(),
        username: username.to_string(),
        skin: Skin::default(),
        offline: true
    };

    match my_client.skin.update_offline(skin, slim) {
        SkinResponseType::Success => log::debug!("Successfully updated offline skin!"),
        SkinResponseType::SkinNotFound => log::warn!("Failed to update offline skin; not found"),
        SkinResponseType::TexturesNotFound => log::warn!("Failed to update offline skin; unexpected error?")
    };

    my_client
}