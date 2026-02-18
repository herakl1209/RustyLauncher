// Account struct and API handler

use crate::ping::*;
use base64::{Engine, engine::general_purpose};
use url::Url;
use std::collections::HashMap;
use std::sync::LazyLock;
use serde::{Serialize, Deserialize};
use image::{imageops};

#[derive(Debug, Clone)]
pub enum ResponseType {
    Success(Account),
    PingFailed,
    OAuthFailed,
    EnvyFailure(String),
    InfoFetchFail,
    InternalFailure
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

impl Skin {
    pub fn update(&mut self, username: &str, client: &reqwest::blocking::Client) -> SkinResponseType {
        let skin_addresses = client
        .get(format!("https://skinsystem.ely.by/textures/{username}"))
        .send().unwrap();

        let status_code = skin_addresses.status();

        if status_code.as_u16() == 204 {
            // ely by not found failure code, as seen in docs.ely.by
            return SkinResponseType::TexturesNotFound
        }

        let textures: serde_json::Value = skin_addresses.json().unwrap();

        // We need the skin field
        if textures["SKIN"].is_null() {
            // This means the user doesn't have a skin?
            return SkinResponseType::SkinNotFound
        }

        // In the SKIN return, if the skin is slim, it has metadata.
        let skin_data: &serde_json::Value = &textures["SKIN"];
        let slim = skin_data["metadata"]["model"].as_str() == Some("slim");

        // Now that we know the slim and have the skin_data, let's use the Url field to fetch the texture
        let skin_url = skin_data["url"].as_str().unwrap().to_string();

        let bytes = client
            .get(skin_url)
            .send().unwrap()
            .bytes().unwrap();

        let cached_skin = general_purpose::STANDARD.encode(&bytes);

        self.skin = cached_skin;
        self.slim = slim;

        self.extract_head();

        SkinResponseType::Success
    }

    fn extract_head(&mut self) {
        let skin_bytes = general_purpose::STANDARD.decode(self.skin.clone()).unwrap();

        let skin_image = image::load_from_memory(&skin_bytes).unwrap();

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
        head.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png).unwrap();

        self.head = general_purpose::STANDARD.encode(&buf);
    }

    pub fn update_offline(&mut self, skin: &str, slim: bool) -> SkinResponseType {
        let borrowing_from = match slim {
            true => CLASSIC_SKINS.clone(),
            false => SLIM_SKINS.clone()
        };

        let found_skin = borrowing_from.get(skin);
        match found_skin {
            Some(s) => {
                let encoded = general_purpose::STANDARD.encode(s);

                self.skin = encoded;
                self.slim = slim;

                self.extract_head();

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

pub fn start_receiver(addr: String) -> String {
    let server = tiny_http::Server::http(addr).unwrap();
    println!("Server listening on port 59381...");
    let request = server.recv().unwrap();

    let url_str = format!("http://localhost{}", request.url());
    let parsed_url = Url::parse(&url_str).unwrap();

    let code = parsed_url.query_pairs()
        .find(|(k, _)| k == "code")
        .map(|(_, v)| v.into_owned());

    let mut real_code = "".to_string();

    let (content, status_code) = match code {
        Some(c) if !c.is_empty() => {
            real_code=c.clone();
            (
                SUCCESS_HTML.to_string(),
                tiny_http::StatusCode(200)
            )
        },
        _ => {
            println!("Received an invalid code.");
            (
                FAIL_HTML.to_string(),
                tiny_http::StatusCode(400)
            )
        }
    };

    let sender = tiny_http::Response::from_string(content)
        .with_status_code(status_code)
        .with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html"[..]).unwrap());

    request.respond(sender).unwrap();

    real_code
}

pub fn authorization_flow() -> ResponseType {
    let Ok(client_id) = std::env::var("ELYBY_CLIENT_ID") else {
        return ResponseType::EnvyFailure("ELYBY_CLIENT_ID".to_string());
    };

    let Ok(client_secret) = std::env::var("ELYBY_CLIENT_SECRET") else {
        return ResponseType::EnvyFailure("ELYBY_CLIENT_SECRET".to_string());
    };

    let Ok(redirect_uri) = std::env::var("ELYBY_REDIRECT_URI") else {
        return ResponseType::EnvyFailure("ELYBY_REDIRECT_URI".to_string())
    };

    let Ok(tinyhttp_uri) = std::env::var("TINYHTTP_URI") else {
        return ResponseType::EnvyFailure("TINYHTTP_URI".to_string())
    };

    // ping check ely.by
    if !ping_ely() {return ResponseType::PingFailed}

    println!("Ely.by responds...");

    // Now that we made sure ely.by is up, let's construct the link and open the browser.
    let link = format!("https://account.ely.by/oauth2/v1?client_id={client_id}&redirect_uri={redirect_uri}&response_type=code&scope=minecraft_server_session+account_info");

    open::that(link).ok();

    println!("Starting receiver...");
    let code_received = start_receiver(tinyhttp_uri);

    if code_received == "" {return ResponseType::OAuthFailed}

    // Now we need to get an access key
    let mut params = HashMap::new();
    params.insert("client_id", client_id);
    params.insert("client_secret", client_secret);
    params.insert("redirect_uri", redirect_uri);
    params.insert("grant_type", "authorization_code".to_string());
    params.insert("code", code_received);

    let requester = reqwest::blocking::Client::new();

    let poster = requester
        .post("https://account.ely.by/api/oauth2/v1/token")
        .form(&params)
        .send().unwrap();

    let poster_status = poster.status();
    if !poster_status.is_success() {
        println!("POST to exchange auth to token failed...");
        println!("{}", poster.text().unwrap());
        return ResponseType::InternalFailure;
    }

    let body: AccessToken = poster.json().unwrap();

    // Let's fetch the user information to construct the Account struct and give it back
    let user_info = requester
        .get("https://account.ely.by/api/account/v1/info")
        .bearer_auth(&body.access_token)
        .send().unwrap();

    let user_info_status = user_info.status();

    if !user_info_status.is_success() {
        println!("Failed to fetch user information...");
        return ResponseType::InfoFetchFail;
    }

    let user_info_json: serde_json::Value = user_info.json().unwrap();

    // let's fetch the skin
    let username = user_info_json["username"].as_str().unwrap_or("");

    let mut my_client = Account {
        token: body,
        registered_at: user_info_json["registeredAt"].as_u64().unwrap_or(0),
        id: user_info_json["id"].as_u64().unwrap_or(0) as u32,
        uuid: user_info_json["uuid"].as_str().unwrap_or("").to_string(),
        username: username.to_string(),
        skin: Skin::default(),
        offline: false
    };

    match my_client.skin.update(&my_client.username, &requester) {
        SkinResponseType::Success => println!("Skin fetched successfully!"),
        SkinResponseType::TexturesNotFound => println!("Textures not found. Skin struct empty"),
        SkinResponseType::SkinNotFound => println!("Skin not found. Skin struct empty")
    };

    ResponseType::Success(my_client)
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
        SkinResponseType::Success => println!("Successfully updated offline skin!"),
        SkinResponseType::SkinNotFound => println!("Failed to update offline skin; not found"),
        SkinResponseType::TexturesNotFound => println!("Failed to update offline skin; unexpected error?")
    };

    my_client
}