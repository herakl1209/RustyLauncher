// Account struct and API handler

use crate::ping::*;
use url::Url;
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy)]
pub enum ResponseType {
    Success,
    PingFailed,
    OAuthFailed
}

#[derive(Serialize, Deserialize)]
pub struct AccessToken {
    access_token: String,
    token_type: String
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

pub fn authorization_flow() -> ResponseType {
    let client_id = std::env::var("ELYBY_CLIENT_ID").expect("Failed to get elyby client id");
    let client_secret = std::env::var("ELYBY_CLIENT_SECRET").expect("Failed to get elyby client secret");
    let mut redirect_uri = std::env::var("ELYBY_REDIRECT_URI").expect("Failed to get elyby redirect uri");

    redirect_uri = format!("http://{redirect_uri}/");

    // ping check ely.by
    if !ping_ely() {return ResponseType::PingFailed}

    println!("Ely.by responds...");

    // Now that we made sure ely.by is up, let's construct the link and open the browser.
    let link = format!("https://account.ely.by/oauth2/v1?client_id={client_id}&redirect_uri={redirect_uri}&response_type=code&scope=minecraft_server_session");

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

    let requester = reqwest::blocking::Client::new();

    let poster = requester
        .post("https://account.ely.by/api/oauth2/v1/token")
        .form(&params)
        .send().unwrap();

    let body: AccessToken = poster.json().unwrap();
    let token = body.access_token;
    let token_type = body.token_type;

    println!("{}", token);

    ResponseType::Success
}