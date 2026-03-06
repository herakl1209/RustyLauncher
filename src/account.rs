// Account struct and API handler

use crate::crash;
use crate::ping::*;
use crate::utils::decode_png;
use base64::{Engine, engine::general_purpose};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone)]
pub enum OAuthResponseType {
    Success(Account),
    ExchangeFail,
    InfoFail,
    InternalFail(String),
    Cancel,
}

#[derive(Debug, Clone)]
pub enum CodeResponseType {
    Success(serde_json::Value),
    PingFail,
    CodeFail,
}

#[derive(Debug, Clone)]
pub enum SkinResponseType {
    Success,
    TexturesNotFound,
    SkinNotFound,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct AccessToken {
    pub access_token: String,
    pub token_type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Skin {
    pub skin: String,
    pub slim: bool,
    pub head: String,
}

pub struct OAuthEndpoints {
    pub exchange: &'static str,
    pub account_info: &'static str,
    pub device_code_user: &'static str,
    pub device_code_api: &'static str,
    pub skin_system: &'static str,
}

const ELY_ENDPOINTS: OAuthEndpoints = OAuthEndpoints {
    exchange: "https://account.ely.by/api/oauth2/v1/token",
    account_info: "https://account.ely.by/api/account/v1/info",
    device_code_user: "https://account.ely.by/code",
    device_code_api: "https://account.ely.by/api/oauth2/v1/devicecode",
    skin_system: "https://skinsystem.ely.by/textures/",
};

const MICROSOFT_ENDPOINTS: OAuthEndpoints = OAuthEndpoints {
    exchange: "",
    account_info: "",
    device_code_user: "",
    device_code_api: "",
    skin_system: "",
};

impl Skin {
    pub fn update(
        &mut self,
        username: &str,
        fetch_type: AccountType,
    ) -> anyhow::Result<SkinResponseType> {
        let endpoints = match fetch_type {
            AccountType::ElyBy => ELY_ENDPOINTS,
            AccountType::Mojang => MICROSOFT_ENDPOINTS,
            _ => crash("Watermelon."),
        };
        let mut skin_addresses =
            ureq::get(&format!("{}{username}", endpoints.skin_system)).call()?;

        if skin_addresses.status().as_u16() == 204 {
            // ely by not found failure code, as seen in docs.ely.by
            return Ok(SkinResponseType::TexturesNotFound);
        }

        let textures: serde_json::Value = skin_addresses.body_mut().read_json()?;

        // We need the skin field
        if textures["SKIN"].is_null() {
            // This means the user doesn't have a skin?
            return Ok(SkinResponseType::SkinNotFound);
        }

        // In the SKIN return, if the skin is slim, it has metadata.
        let skin_data: &serde_json::Value = &textures["SKIN"];
        let slim = skin_data["metadata"]["model"].as_str() == Some("slim");

        // Now that we know the slim and have the skin_data, let's use the Url field to fetch the texture
        let skin_url = skin_data["url"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("skin data missing 'url' field"))?
            .to_string();

        let mut fetched_skin = ureq::get(skin_url).call()?;

        let mut fetched_skin_bytes = Vec::new();
        fetched_skin
            .body_mut()
            .as_reader()
            .read_to_end(&mut fetched_skin_bytes)?;

        let cached_skin = general_purpose::STANDARD.encode(&fetched_skin_bytes);

        self.skin = cached_skin;
        self.slim = slim;

        self.extract_head()?;

        Ok(SkinResponseType::Success)
    }

    fn extract_head(&mut self) -> anyhow::Result<()> {
        let skin_bytes = general_purpose::STANDARD.decode(self.skin.clone())?;

        // Decode PNG to RGBA pixels
        let (w, _, pixels) = decode_png(&skin_bytes)?;
        let stride = w as usize * 4;

        // Crop 8x8 face (8,8) and hat overlay (40,8)
        let mut head = vec![0u8; 8 * 8 * 4];
        let mut hat = vec![0u8; 8 * 8 * 4];
        for row in 0..8usize {
            let src_row = (8 + row) * stride;
            let dst = row * 8 * 4;
            head[dst..dst + 32].copy_from_slice(&pixels[src_row + 32..src_row + 64]);
            hat[dst..dst + 32].copy_from_slice(&pixels[src_row + 160..src_row + 192]);
        }

        // Alpha composite hat over face
        for i in (0..head.len()).step_by(4) {
            let a = hat[i + 3] as f32 / 255.0;
            let inv = 1.0 - a;
            head[i] = (hat[i] as f32 * a + head[i] as f32 * inv) as u8;
            head[i + 1] = (hat[i + 1] as f32 * a + head[i + 1] as f32 * inv) as u8;
            head[i + 2] = (hat[i + 2] as f32 * a + head[i + 2] as f32 * inv) as u8;
            head[i + 3] = (hat[i + 3] as f32 * a + head[i + 3] as f32 * inv) as u8;
        }

        // Nearest-neighbor resize 8x8 -> 64x64
        let mut resized = vec![0u8; 64 * 64 * 4];
        for y in 0..64usize {
            for x in 0..64usize {
                let src = ((y / 8) * 8 + (x / 8)) * 4;
                let dst = (y * 64 + x) * 4;
                resized[dst..dst + 4].copy_from_slice(&head[src..src + 4]);
            }
        }

        // Encode to PNG
        let mut buf = Vec::new();
        let img = image::RgbaImage::from_raw(64, 64, resized)
            .ok_or_else(|| anyhow::anyhow!("Failed to create image from pixel data"))?;
        img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)?;

        self.head = general_purpose::STANDARD.encode(&buf);
        Ok(())
    }

    pub fn update_offline(&mut self, skin: &str, slim: bool) -> SkinResponseType {
        let borrowing_from = match slim {
            true => &SLIM_SKINS,
            false => &CLASSIC_SKINS,
        };

        let found_skin = borrowing_from
            .iter()
            .find(|(name, _)| *name == skin)
            .map(|(_, data)| *data);
        match found_skin {
            Some(s) => {
                let encoded = general_purpose::STANDARD.encode(s);

                self.skin = encoded;
                self.slim = slim;

                if let Err(e) = self.extract_head() {
                    tracing::error!("Failed to extract head from skin: {e}");
                    return SkinResponseType::SkinNotFound;
                }

                return SkinResponseType::Success;
            }
            None => return SkinResponseType::SkinNotFound,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
pub enum AccountType {
    Mojang,
    ElyBy,
    #[default]
    Offline,
}

impl std::fmt::Display for AccountType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AccountType::Mojang => write!(f, "Mojang"),
            AccountType::ElyBy => write!(f, "Ely.by"),
            AccountType::Offline => write!(f, "Offline"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(default)]
pub struct Account {
    pub token: AccessToken,
    pub registered_at: u64,
    pub id: u32,
    pub uuid: String,
    pub username: String,
    pub skin: Skin,
    pub registered: AccountType,
}

const CLASSIC_SKINS: &[(&str, &[u8])] = &[
    (
        "alex",
        include_bytes!("../assets/skins/wide/alex.png").as_slice(),
    ),
    (
        "ari",
        include_bytes!("../assets/skins/wide/ari.png").as_slice(),
    ),
    (
        "efe",
        include_bytes!("../assets/skins/wide/efe.png").as_slice(),
    ),
    (
        "kai",
        include_bytes!("../assets/skins/wide/kai.png").as_slice(),
    ),
    (
        "makena",
        include_bytes!("../assets/skins/wide/makena.png").as_slice(),
    ),
    (
        "noor",
        include_bytes!("../assets/skins/wide/noor.png").as_slice(),
    ),
    (
        "steve",
        include_bytes!("../assets/skins/wide/steve.png").as_slice(),
    ),
    (
        "sunny",
        include_bytes!("../assets/skins/wide/sunny.png").as_slice(),
    ),
    (
        "zuri",
        include_bytes!("../assets/skins/wide/zuri.png").as_slice(),
    ),
];

const SLIM_SKINS: &[(&str, &[u8])] = &[
    (
        "alex",
        include_bytes!("../assets/skins/slim/alex.png").as_slice(),
    ),
    (
        "ari",
        include_bytes!("../assets/skins/slim/ari.png").as_slice(),
    ),
    (
        "efe",
        include_bytes!("../assets/skins/slim/efe.png").as_slice(),
    ),
    (
        "kai",
        include_bytes!("../assets/skins/slim/kai.png").as_slice(),
    ),
    (
        "makena",
        include_bytes!("../assets/skins/slim/makena.png").as_slice(),
    ),
    (
        "noor",
        include_bytes!("../assets/skins/slim/noor.png").as_slice(),
    ),
    (
        "steve",
        include_bytes!("../assets/skins/slim/steve.png").as_slice(),
    ),
    (
        "sunny",
        include_bytes!("../assets/skins/slim/sunny.png").as_slice(),
    ),
    (
        "zuri",
        include_bytes!("../assets/skins/slim/zuri.png").as_slice(),
    ),
];

pub const SKIN_LIST: &[&str] = &[
    "Alex", "Ari", "Efe", "Kai", "Makena", "Noor", "Steve", "Sunny", "Zuri",
];

pub fn device_code_fetch(fetch_type: AccountType) -> anyhow::Result<CodeResponseType> {
    let (client_id, client_enabled, pinger, endpoints) = match fetch_type {
        AccountType::ElyBy => (
            env!("ELYBY_CLIENT_ID"),
            env!("ELYBY_ENABLED"),
            ping_ely as fn() -> bool,
            ELY_ENDPOINTS,
        ),
        AccountType::Mojang => (
            env!("MSA_CLIENT_ID"),
            env!("MSA_ENABLED"),
            ping_msa as fn() -> bool,
            MICROSOFT_ENDPOINTS,
        ),
        _ => crash("Watermelon."),
    };

    match client_enabled {
        "TRUE" => tracing::debug!("{} is enabled!", fetch_type.to_string()),
        _ => crash(&format!(
            "{} is disabled but device_code_fetch() was called with it.",
            fetch_type.to_string()
        )),
    }

    if !pinger() {
        return Ok(CodeResponseType::PingFail);
    }

    tracing::debug!("{} responds...", fetch_type.to_string());

    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    let mut device_code_req = agent.post(endpoints.device_code_api).send_form([
        ("client_id", &*client_id),
        ("scope", "minecraft_server_session account_info"),
    ])?;

    if !device_code_req.status().is_success() {
        return Ok(CodeResponseType::CodeFail);
    }

    let device_code_json: serde_json::Value = device_code_req.body_mut().read_json()?;

    if device_code_json["device_code"].is_null() || device_code_json["user_code"].is_null() {
        return Ok(CodeResponseType::CodeFail);
    };

    Ok(CodeResponseType::Success(device_code_json))
}

pub fn internal_device_code_oauth(
    device_code: &str,
    cancel: Arc<AtomicBool>,
    account_type: AccountType,
) -> anyhow::Result<OAuthResponseType> {
    let (endpoints, client_id) = match account_type {
        AccountType::ElyBy => (ELY_ENDPOINTS, env!("ELYBY_CLIENT_ID")),
        AccountType::Mojang => (MICROSOFT_ENDPOINTS, env!("MSA_CLIENT_ID")),
        _ => crash("Watermelon."),
    };

    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    // instead of starting the receiver, we poll
    let interval = std::time::Duration::from_secs(5);

    let token_post = loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(OAuthResponseType::Cancel);
        }
        std::thread::sleep(interval);

        match agent.post(endpoints.exchange).send_form([
            ("client_id", &*client_id),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("device_code", device_code),
        ]) {
            Ok(mut response) => {
                // we need to check the response...
                let body: serde_json::Value = response.body_mut().read_json()?;
                if !response.status().is_success() {
                    // Check error msg
                    match body["error"].as_str().unwrap_or("") {
                        "authorization_pending" => continue,
                        "slow_down" => {
                            std::thread::sleep(interval);
                            continue;
                        }
                        _ => {
                            tracing::error!("Device code polling failed: {body}");
                            return Ok(OAuthResponseType::ExchangeFail);
                        }
                    }
                } else {
                    break body;
                }
            }
            Err(_) => {
                // This is a weird edge case, this technically shouldn't happen since HTTP codes arent treated as errors
                continue;
            }
        }
    };

    let Some(token) = token_post["access_token"].as_str() else {
        return Ok(OAuthResponseType::ExchangeFail);
    };

    let mut user_info_post = agent
        .post(endpoints.account_info)
        .header("Authorization", &format!("Bearer {token}"))
        .send_empty()?;

    if !user_info_post.status().is_success() {
        return Ok(OAuthResponseType::InfoFail);
    }

    let user_info_json: serde_json::Value = user_info_post.body_mut().read_json()?;

    let username = user_info_json["username"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let mut my_client = Account {
        token: AccessToken {
            access_token: token.to_string(),
            token_type: "Bearer".to_string(),
        },
        registered_at: user_info_json["registeredAt"].as_u64().unwrap_or(0),
        id: user_info_json["id"].as_u64().unwrap_or(0) as u32,
        uuid: user_info_json["uuid"].as_str().unwrap_or("").to_string(),
        username: username.clone(),
        skin: Skin::default(),
        registered: account_type.clone(),
    };

    match my_client.skin.update(&username, account_type) {
        Ok(val) => match val {
            SkinResponseType::Success => {
                tracing::debug!("Skin updated successfully for {}", username)
            }
            SkinResponseType::SkinNotFound => tracing::warn!("Skin not found for {}", username),
            SkinResponseType::TexturesNotFound => {
                tracing::warn!("Textures not found for {}", username)
            }
        },
        Err(e) => tracing::error!("Error in updating skin: {:?}", e),
    };

    Ok(OAuthResponseType::Success(my_client))
}

// this is basically just a wrapper for internal_ely_v2, so we can return a normal responsetype and not a whole error
pub fn ely_oauth(device_code: &str, cancel: Arc<AtomicBool>) -> OAuthResponseType {
    let response = match internal_device_code_oauth(device_code, cancel, AccountType::ElyBy) {
        Ok(val) => val,
        Err(e) => {
            tracing::error!("critical error in ely.by auth flow: {e}");
            OAuthResponseType::InternalFail(e.to_string())
        }
    };

    response
}

// same thing, just a wrapper for internal_device_code_oauth with mojang as the account type
pub fn msa_oauth(device_code: &str, cancel: Arc<AtomicBool>) -> OAuthResponseType {
    let response = match internal_device_code_oauth(device_code, cancel, AccountType::Mojang) {
        Ok(val) => val,
        Err(e) => {
            tracing::error!("critical error in mojang auth flow: {e}");
            OAuthResponseType::InternalFail(e.to_string())
        }
    };

    response
}

pub fn generate_offline_account(username: &str, skin: &str, slim: bool) -> Account {
    use uuid::Uuid;

    let generated_uuid = Uuid::new_v3(
        &Uuid::NAMESPACE_DNS,
        format!("OfflinePlayer:{}", username).as_bytes(),
    );

    let current_time = jiff::Timestamp::now().as_second();
    let mut my_client = Account {
        token: AccessToken {
            access_token: "0".to_string(),
            token_type: "".to_string(),
        },
        registered_at: current_time as u64,
        id: 0,
        uuid: generated_uuid.to_string(),
        username: username.to_string(),
        skin: Skin::default(),
        registered: AccountType::Offline,
    };

    match my_client.skin.update_offline(skin, slim) {
        SkinResponseType::Success => tracing::debug!("Successfully updated offline skin!"),
        SkinResponseType::SkinNotFound => {
            tracing::warn!("Failed to update offline skin; not found")
        }
        SkinResponseType::TexturesNotFound => {
            tracing::warn!("Failed to update offline skin; unexpected error?")
        }
    };

    my_client
}
