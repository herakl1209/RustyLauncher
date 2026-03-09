// i hate this

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crate::{
    accounts::{
        base::{Account, AccountToken, AccountType, AuthResult, DeviceCodeResponse, OAuthResponse},
        skin::Skin,
    },
    crash,
};
use anyhow::Context;

// pub const DEVICE_CODE: &str =
//     "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode";
// pub const TOKEN: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
// pub const XBL_AUTH: &str = "https://user.auth.xboxlive.com/user/authenticate";
// pub const XSTS_AUTH: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
// pub const MC_LOGIN: &str = "https://api.minecraftservices.com/authentication/login_with_xbox";
// pub const MC_PROFILE: &str = "https://api.minecraftservices.com/minecraft/profile";

// The main Microsoft auth chain. Made to be used in other functions so they don't have to go through
// the gruesome API
// XBL -> XSTS -> MC token
pub fn msa_chain(msa_token: &str) -> anyhow::Result<AccountToken> {
    // MSA -> XBL
    let xbl_body = serde_json::json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={msa_token}")
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    });

    let mut msa_to_xbl = ureq::post("https://user.auth.xboxlive.com/user/authenticate")
        .send_json(&xbl_body)
        .context("Failed to send JSON data to MSA -> XBL auth")?;

    let xbl_json: serde_json::Value = msa_to_xbl
        .body_mut()
        .read_json()
        .context("Failed to read JSON from MSA -> XBL auth")?;
    let (xbl_token, uhs) = (
        xbl_json["Token"]
            .as_str()
            .context("Failed to get Token from XBL JSON")?,
        xbl_json["DisplayClaims"]["xui"][0]["uhs"]
            .as_str()
            .context("Failed to get UHS from XBL JSON")?,
    );

    // XBL -> XSTS
    let xsts_body = serde_json::json!({
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [xbl_token]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    });

    let mut xbl_to_xsts = ureq::post("https://xsts.auth.xboxlive.com/xsts/authorize")
        .send_json(&xsts_body)
        .context("Failed to send JSON data to XBL -> XSTS auth")?;

    let xsts_json: serde_json::Value = xbl_to_xsts
        .body_mut()
        .read_json()
        .context("Failed to read JSON from XBL -> XSTS auth")?;

    let xsts_token = xsts_json["Token"]
        .as_str()
        .context("Failed to get Token from XSTS JSON")?;

    // XSTS -> Minecraft
    let mc_body = serde_json::json!({
        "identityToken": format!("XBL3.0 x={uhs};{xsts_token}")
    });

    let mut xsts_to_mc =
        ureq::post("https://api.minecraftservices.com/authentication/login_with_xbox")
            .send_json(&mc_body)
            .context("Failed to send JSON data to XSTS -> Minecraft auth")?;

    let mc_json: serde_json::Value = xsts_to_mc
        .body_mut()
        .read_json()
        .context("Failed to read JSON from XSTS -> MC auth")?;

    let (mc_token, expires_at) = (
        mc_json["access_token"]
            .as_str()
            .context("Failed to get access_token from MC JSON")?,
        mc_json["expires_in"]
            .as_i64()
            .context("Failed to get expires_in from MC JSON")?,
    );

    Ok(AccountToken {
        access_token: mc_token.into(),
        token_type: "Bearer".into(),
        refresh_token: None, // The caller will set this
        expires_at: Some(jiff::Timestamp::now().as_second() + expires_at),
    })
}

// Standard OAuth
pub fn msa_device_code() -> anyhow::Result<DeviceCodeResponse> {
    let client_id = env!("MSA_CLIENT_ID");

    if client_id.is_empty() {
        crash("Tried to call msa_device_code() while MSA_CLIENT_ID is empty.")
    }

    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    let mut code_request = agent
        .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode")
        .send_form([
            ("client_id", &*client_id),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .context("Failed code request")?;

    if !code_request.status().is_success() {
        return Ok(DeviceCodeResponse::FetchFail);
    }

    let code_json: serde_json::Value = code_request
        .body_mut()
        .read_json()
        .context("Failed to parse device code JSON from Microsoft")?;

    if code_json["device_code"].is_null() || code_json["user_code"].is_null() {
        return Ok(DeviceCodeResponse::InvalidData);
    }

    Ok(DeviceCodeResponse::Success(code_json))
}

pub fn msa_flow(device_code: &str, cancel: Arc<AtomicBool>) -> anyhow::Result<OAuthResponse> {
    let client_id = env!("MSA_CLIENT_ID");

    let interval = std::time::Duration::from_secs(5);

    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    let token_post = loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(OAuthResponse::Cancel);
        };

        std::thread::sleep(interval);

        match agent
            .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
            .send_form([
                ("client_id", &*client_id),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", device_code),
            ]) {
            Ok(mut response) => {
                let body: serde_json::Value = response
                    .body_mut()
                    .read_json()
                    .context("Failed to parse token exchange JSON for Microsoft")?;

                if !response.status().is_success() {
                    match body["error"].as_str().unwrap_or("") {
                        "authorization_pending" => continue,
                        "slow_down" => {
                            std::thread::sleep(interval);
                            continue;
                        }
                        _ => {
                            tracing::error!("Device code polling failed: {body}");
                            return Ok(OAuthResponse::PollingFailure(body.to_string()));
                        }
                    }
                } else {
                    break body;
                }
            }
            Err(_) => continue,
        }
    };

    let Some(token) = token_post["access_token"].as_str() else {
        return Ok(OAuthResponse::InvalidData);
    };

    let Some(refresh_token) = token_post["refresh_token"].as_str() else {
        return Ok(OAuthResponse::InvalidData);
    };

    let mut mc_token = msa_chain(token)?;
    mc_token.refresh_token = Some(refresh_token.into());

    Ok(OAuthResponse::Success(mc_token))
}

pub fn fetch_msa_account(token: AccountToken) -> anyhow::Result<AuthResult> {
    let mut profile_response = ureq::get("https://api.minecraftservices.com/minecraft/profile")
        .header("Authorization", &format!("Bearer {}", token.access_token))
        .call()
        .context("Failed to fetch MC profile")?;

    let profile: serde_json::Value = profile_response
        .body_mut()
        .read_json()
        .context("Failed to parse MC profile JSON")?;

    let Some(username) = profile["name"].as_str() else {
        return Ok(AuthResult::InvalidData);
    };

    let Some(uuid) = profile["id"].as_str() else {
        return Ok(AuthResult::InvalidData);
    };

    let skin = match Skin::from_mojang(&profile) {
        Ok(skin) => skin,
        Err(e) => {
            tracing::error!("Failed to get Microsoft skin, error: {e}");
            Skin::default()
        }
    };

    Ok(AuthResult::Success(Account {
        token: Some(token),
        skin: skin,
        uuid: uuid.into(),
        name: username.into(),
        kind: AccountType::MSA,
    }))
}

// For account refreshing. This is why we need a separate MSA chain function...
pub fn msa_refresh(refresh_token: &str) -> anyhow::Result<AuthResult> {
    let client_id = env!("MSA_CLIENT_ID");

    let mut response = ureq::post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
        .send_form([
            ("client_id", &*client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .context("MSA refresh token request failed")?;

    let body: serde_json::Value = response
        .body_mut()
        .read_json()
        .context("Failed to parse MSA refresh response")?;

    let new_msa_token = body["access_token"]
        .as_str()
        .context("No access_token in refresh response")?;
    let new_refresh = body["refresh_token"]
        .as_str()
        .context("No refresh_token in refresh response")?;

    let mut mc_token = msa_chain(new_msa_token)?;
    mc_token.refresh_token = Some(new_refresh.into());

    // Fetch an account
    fetch_msa_account(mc_token)
}
