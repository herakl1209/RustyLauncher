// Account struct and API handler

use crate::crash;
use crate::ping::*;
use base64::{Engine, engine::general_purpose};
use image::imageops;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};

#[derive(Debug, Clone)]
pub enum ElyResponseType {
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

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct AccessToken {
    pub access_token: String,
    pub token_type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Skin {
    pub skin: String,
    pub slim: bool,
    pub head: String,
}

mod elyby {
    pub const SKIN_SYSTEM: &str = "https://skinsystem.ely.by/textures/";
    pub const OAUTH: &str = "https://account.ely.by/api/oauth2/v1/devicecode";
    pub const DEVICE_CODE_URL: &str = "https://account.ely.by/code";
    pub const EXCHANGE_POINT: &str = "https://account.ely.by/api/oauth2/v1/token";
    pub const ACCOUNT_INFO: &str = "https://account.ely.by/api/account/v1/info";
}

impl Skin {
    pub fn update(&mut self, username: &str) -> anyhow::Result<SkinResponseType> {
        let mut skin_addresses = ureq::get(&format!("{}{username}", elyby::SKIN_SYSTEM)).call()?;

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

        let skin_image = image::load_from_memory(&skin_bytes)?;

        let face = skin_image.crop_imm(8, 8, 8, 8);

        let hat = skin_image.crop_imm(40, 8, 8, 8);

        let mut head = face.to_rgba8();
        imageops::overlay(&mut head, &hat.to_rgba8(), 0, 0);

        let head = imageops::resize(&head, 64, 64, imageops::FilterType::Nearest);

        let mut buf = Vec::new();
        head.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)?;

        self.head = general_purpose::STANDARD.encode(&buf);
        Ok(())
    }

    pub fn update_offline(&mut self, skin: &str, slim: bool) -> SkinResponseType {
        let borrowing_from = match slim {
            true => SLIM_SKINS.clone(),
            false => CLASSIC_SKINS.clone(),
        };

        let found_skin = borrowing_from.get(skin);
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

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Account {
    pub token: AccessToken,
    pub registered_at: u64,
    pub id: u32,
    pub uuid: String,
    pub username: String,
    pub skin: Skin,
    pub offline: bool,
}

const SUCCESS_HTML: &str = include_str!("./html/success.html");
const FAIL_HTML: &str = include_str!("./html/fail.html");

static CLASSIC_SKINS: LazyLock<HashMap<&str, &[u8]>> = LazyLock::new(|| {
    HashMap::from([
        ("alex", include_bytes!("./skins/wide/alex.png").as_slice()),
        ("ari", include_bytes!("./skins/wide/ari.png").as_slice()),
        ("efe", include_bytes!("./skins/wide/efe.png").as_slice()),
        ("kai", include_bytes!("./skins/wide/kai.png").as_slice()),
        (
            "makena",
            include_bytes!("./skins/wide/makena.png").as_slice(),
        ),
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
        (
            "makena",
            include_bytes!("./skins/slim/makena.png").as_slice(),
        ),
        ("noor", include_bytes!("./skins/slim/noor.png").as_slice()),
        ("steve", include_bytes!("./skins/slim/steve.png").as_slice()),
        ("sunny", include_bytes!("./skins/slim/sunny.png").as_slice()),
        ("zuri", include_bytes!("./skins/slim/zuri.png").as_slice()),
    ])
});

pub const SKIN_LIST: &[&str] = &[
    "Alex", "Ari", "Efe", "Kai", "Makena", "Noor", "Steve", "Sunny", "Zuri",
];

pub fn ely_code_fetch() -> anyhow::Result<CodeResponseType> {
    let client_id: &str = env!("ELYBY_CLIENT_ID");
    let ely_enabled: &str = env!("ELYBY_ENABLED");

    match ely_enabled {
        "TRUE" => tracing::debug!("Ely.by is enabled!"),
        _ => crash("Ely.by is disabled but ely_code_fetch() was called."),
    }

    if !ping_ely() {
        return Ok(CodeResponseType::PingFail);
    }

    tracing::debug!("Ely.by responds...");

    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    let mut device_code_req = agent.post(elyby::OAUTH).send_form([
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

pub fn internal_ely_v2(
    device_code: &str,
    cancel: Arc<AtomicBool>,
) -> anyhow::Result<ElyResponseType> {
    let client_id = env!("ELYBY_CLIENT_ID");

    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    // instead of starting the receiver, we poll
    let interval = std::time::Duration::from_secs(5);

    let token_post = loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(ElyResponseType::Cancel);
        }
        std::thread::sleep(interval);

        match agent.post(elyby::EXCHANGE_POINT).send_form([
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
                            return Ok(ElyResponseType::ExchangeFail);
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
        return Ok(ElyResponseType::ExchangeFail);
    };

    let mut user_info_post = agent
        .post(elyby::ACCOUNT_INFO)
        .header("Authorization", &format!("Bearer {token}"))
        .send_empty()?;

    if !user_info_post.status().is_success() {
        return Ok(ElyResponseType::InfoFail);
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
        offline: false,
    };

    match my_client.skin.update(&username) {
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

    Ok(ElyResponseType::Success(my_client))
}

// this is basically just a wrapper for internal_ely_v2, so we can return a normal responsetype and not a whole error
pub fn ely_oauth(device_code: &str, cancel: Arc<AtomicBool>) -> ElyResponseType {
    let response = match internal_ely_v2(device_code, cancel) {
        Ok(val) => val,
        Err(e) => {
            tracing::error!("CRITICAL ERROR in AUTH Flow: {:?}", e);
            ElyResponseType::InternalFail(e.to_string())
        }
    };

    response
}

pub fn generate_offline_account(username: &str, skin: &str, slim: bool) -> Account {
    use chrono::Utc;
    use uuid::Uuid;

    let generated_uuid = Uuid::new_v3(
        &Uuid::NAMESPACE_DNS,
        format!("OfflinePlayer:{}", username).as_bytes(),
    );

    let current_time = Utc::now().timestamp();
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
        offline: true,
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
