// Account struct and API handler

use crate::ping::*;
use base64::Engine;
use url::Url;
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use base64::engine;

#[derive(Debug, Clone)]
pub enum ResponseType {
    Success(Account),
    PingFailed,
    OAuthFailed,
    EnvyFailure(String),
    InfoFetchFail,
}

#[derive(Debug, Clone)]
pub enum SkinResponseType {
    Success(Skin),
    TexturesNotFound,
    SkinNotFound
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccessToken {
    access_token: String,
    token_type: String
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Skin {
    skin: String,
    slim: bool
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Account {
    token: AccessToken,
    registered_at: u64,
    id: u32,
    uuid: String,
    username: String,
    skin: String,
}

const SUCCESS_HTML: &str = include_str!("./html/success.html");
const FAIL_HTML: &str = include_str!("./html/fail.html");

pub fn start_receiver() -> String {
    let server = tiny_http::Server::http("127.0.0.1:59381").unwrap();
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

pub async fn fetch_skin(client: reqwest::Client, nickname: String) -> SkinResponseType {
    let skin_addresses = client
        .get(format!("https://skinsystem.ely.by/textures/{nickname}"))
        .send().await.unwrap();

    let status_code = skin_addresses.status();

    if status_code.as_u16() == 204 {
        // ely by not found failure code, as seen in docs.ely.by
        return SkinResponseType::TexturesNotFound
    }

    let textures: serde_json::Value = skin_addresses.json().await.unwrap();

    // We need the skin field
    if textures["SKIN"].is_null() {
        // This means the user doesn't have a skin?
        return SkinResponseType::SkinNotFound
    }

    // There is also a cape field for ely.by, but it's really pointless since:
    // this is a skin function
    // and capes aren't really implemented into ely.by, they're in the code maybe but no one can actually put them on

    // In the SKIN return, if the skin is slim, it has metadata.
    let skin_data: &serde_json::Value = &textures["SKIN"];
    let slim = skin_data["metadata"]["model"].as_str() == Some("slim");

    // Now that we know the slim and have the skin_data, let's use the Url field to fetch the texture
    let skin_url = skin_data["url"].as_str().unwrap().to_string();

    let bytes = client
        .get(skin_url)
        .send().await.unwrap()
        .bytes().await.unwrap();

    let cached_skin = base64::engine::general_purpose::STANDARD.encode(&bytes);

    SkinResponseType::Success(Skin { skin: cached_skin, slim: slim })
}

pub async fn authorization_flow() -> ResponseType {
    let Ok(client_id) = std::env::var("ELYBY_CLIENT_ID") else {
        return ResponseType::EnvyFailure("ELYBY_CLIENT_ID".to_string());
    };

    let Ok(client_secret) = std::env::var("ELYBY_CLIENT_SECRET") else {
        return ResponseType::EnvyFailure("ELYBY_CLIENT_SECRET".to_string());
    };
    
    let Ok(redirect_uri) = std::env::var("ELYBY_REDIRECT_URI") else {
        return ResponseType::EnvyFailure("ELYBY_REDIRECT_URI".to_string())
    };

    let redirector = format!("http://{redirect_uri}/");

    // ping check ely.by
    if !ping_ely().await {return ResponseType::PingFailed}

    println!("Ely.by responds...");

    // Now that we made sure ely.by is up, let's construct the link and open the browser.
    let link = format!("https://account.ely.by/oauth2/v1?client_id={client_id}&redirect_uri={redirector}&response_type=code&scope=minecraft_server_session+account_info");

    open::that(link).ok();

    println!("Starting receiver...");
    let code_received = start_receiver();

    if code_received == "" {return ResponseType::OAuthFailed}

    // Now we need to get an access key
    let mut params = HashMap::new();
    params.insert("client_id", client_id);
    params.insert("client_secret", client_secret);
    params.insert("redirect_uri", redirect_uri);
    params.insert("grant_type", "authorization_code".to_string());
    params.insert("code", code_received);

    let requester = reqwest::Client::new();

    let poster = requester
        .post("https://account.ely.by/api/oauth2/v1/token")
        .form(&params)
        .send().await.unwrap();

    let body: AccessToken = poster.json().await.unwrap();

    // Let's fetch the user information to construct the Account struct and give it back
    let user_info = requester
        .get("https://account.ely.by/api/account/v1/info")
        .bearer_auth(&body.access_token)
        .send().await.unwrap();

    let user_info_status = user_info.status();

    if !user_info_status.is_success() {
        println!("Failed to fetch user information...");
        return ResponseType::InfoFetchFail;
    }

    let user_info_json: serde_json::Value = user_info.json().await.unwrap();

    // let's fetch the skin


    let my_client = Account {
        token: body,
        registered_at: user_info_json["registeredAt"].as_u64().unwrap(),
        id: user_info_json["id"].as_u64().unwrap() as u32,
        uuid: user_info_json["uuid"].to_string(),
        username: user_info_json["username"].to_string(),
        skin: "".to_string()
    };

    ResponseType::Success(my_client)
}