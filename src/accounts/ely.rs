use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use anyhow::Context;

use crate::{
    accounts::{
        base::{Account, AccountToken, AccountType, AuthResult, DeviceCodeResponse, OAuthResponse},
        skin::Skin,
    },
    crash,
};

pub fn ely_device_code() -> anyhow::Result<DeviceCodeResponse> {
    let client_id = env!("ELYBY_CLIENT_ID");

    if client_id.is_empty() {
        crash("Tried to call ely_device_code() while env variable ELY_CLIENT_ID is empty.")
    }

    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    let mut code_request = agent
        .post("https://account.ely.by/api/oauth2/v1/devicecode")
        .send_form([
            ("client_id", &*client_id),
            ("scope", "minecraft_server_session account_info"),
        ])
        .context("Failed code request")?;

    if !code_request.status().is_success() {
        return Ok(DeviceCodeResponse::FetchFail);
    }

    let code_json: serde_json::Value = code_request
        .body_mut()
        .read_json()
        .context("Failed to parse device code JSON from Ely.by")?;

    if code_json["device_code"].is_null() || code_json["user_code"].is_null() {
        return Ok(DeviceCodeResponse::InvalidData);
    }

    Ok(DeviceCodeResponse::Success(code_json))
}

pub async fn ely_flow(device_code: &str, cancel: Arc<AtomicBool>) -> anyhow::Result<OAuthResponse> {
    let client_id = env!("ELYBY_CLIENT_ID");

    let interval = std::time::Duration::from_secs(5);

    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    let token_post = loop {
        if cancel.load(Ordering::Relaxed) {
            return Ok(OAuthResponse::Cancel);
        }

        smol::Timer::after(interval).await;

        let agent_clone = agent.clone();
        let dc = device_code.to_string();

        let result: Option<Result<serde_json::Value, serde_json::Value>> =
            blocking::unblock(move || -> anyhow::Result<_> {
                let response = agent_clone
                    .post("https://account.ely.by/api/oauth2/v1/token")
                    .send_form([
                        ("client_id", &*client_id),
                        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                        ("device_code", &dc),
                    ]);

                match response {
                    Ok(mut resp) => {
                        let body: serde_json::Value = resp
                            .body_mut()
                            .read_json()
                            .context("Failed to parse token exchange JSON for Ely.by")?;

                        if !resp.status().is_success() {
                            match body["error"].as_str().unwrap_or("") {
                                "authorization_pending" | "slow_down" => Ok(None),
                                _ => {
                                    tracing::error!("Device code polling failed: {body}");
                                    Ok(Some(Err(body)))
                                }
                            }
                        } else {
                            Ok(Some(Ok(body)))
                        }
                    }
                    Err(_) => Ok(None), // network error, retry
                }
            })
            .await?;

        match result {
            Some(Ok(body)) => break body,
            Some(Err(body)) => return Ok(OAuthResponse::PollingFailure(body.to_string())),
            None => continue,
        }
    };

    let Some(token) = token_post["access_token"].as_str() else {
        return Ok(OAuthResponse::InvalidData);
    };

    Ok(OAuthResponse::Success(AccountToken {
        access_token: token.to_string(),
        token_type: "Bearer".to_string(),
        refresh_token: None,
        expires_at: None,
    }))
}

pub fn fetch_ely_account(token: AccountToken) -> anyhow::Result<AuthResult> {
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .new_agent();

    let access_token = token.access_token;

    let mut info_post = agent
        .post("https://account.ely.by/api/account/v1/info")
        .header("Authorization", &format!("Bearer {access_token}"))
        .send_empty()
        .context("Failed to fetch account info from Ely.by")?;

    if !info_post.status().is_success() {
        return Ok(AuthResult::InfoFetchFailure);
    }

    let info_json: serde_json::Value = info_post
        .body_mut()
        .read_json()
        .context("Failed to parse JSON from received account info (Ely.by)")?;

    let Some(username) = info_json["username"].as_str() else {
        return Ok(AuthResult::InvalidData);
    };

    let Some(uuid) = info_json["uuid"].as_str() else {
        return Ok(AuthResult::InvalidData);
    };

    let skin = match Skin::from_ely(username) {
        Ok(skin) => skin,
        Err(e) => {
            tracing::error!("Failed to get Ely.by skin, error: {e}");
            Skin::default()
        }
    };

    let my_client = Account {
        token: Some(AccountToken {
            token_type: "Bearer".into(),
            access_token: access_token.into(),
            refresh_token: None,
            expires_at: None,
        }),
        skin: skin,
        uuid: uuid.into(),
        name: username.into(),
        kind: AccountType::Ely,
    };

    Ok(AuthResult::Success(my_client))
}
