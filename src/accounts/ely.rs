// Ely.by uses standard protocols for OAuth :)

use anyhow::Context;
use serde::Deserialize;

use super::{
    base::{
        Account, AccountToken, AccountType, AuthResult, DeviceCode, DeviceCodeResponse,
        OAuthResponse,
    },
    skin::Skin,
};

use crate::crash;

pub async fn ely_device_code() -> anyhow::Result<DeviceCodeResponse> {
    let client_id = env!("ELYBY_CLIENT_ID");

    if client_id.is_empty() {
        crash("Tried to call ely_device_code() while env variable ELY_CLIENT_ID is empty.")
    }

    let response: DeviceCode = reqwest::Client::new()
        .post("https://account.ely.by/api/oauth2/v1/devicecode")
        .form(&[
            ("client_id", client_id),
            ("scope", "minecraft_server_session account_info"),
        ])
        .send()
        .await
        .context("Failed code request")?
        .error_for_status()
        .context("Failed code request")?
        .json()
        .await
        .context("Failed to parse code request")?;

    Ok(DeviceCodeResponse::Success(response))
}

pub async fn ely_flow(device_code: &str) -> anyhow::Result<OAuthResponse> {
    let client_id = env!("ELYBY_CLIENT_ID");

    let interval = std::time::Duration::from_secs(5);

    let client = reqwest::Client::new();

    let (token_post, is_ok): (serde_json::Value, String) = loop {
        tokio::time::sleep(interval).await;

        match client
            .post("https://account.ely.by/api/oauth2/v1/token")
            .form(&[
                ("client_id", client_id),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", device_code),
            ])
            .send()
            .await
        {
            Ok(resp) => {
                let status = resp.status();
                let body: serde_json::Value = resp
                    .json()
                    .await
                    .context("Failed to parse token exchange JSON for Ely.by")?;

                if !status.is_success() {
                    match body["error"].as_str().unwrap_or("") {
                        "authorization_pending" | "slow_down" => {}
                        _ => {
                            spdlog::warn!("token polling for Ely.by had a silly error: {}", body);
                        }
                    }
                } else {
                    break (body, String::new());
                }
            }
            Err(err) => {
                spdlog::error!("fatal error while polling token for Ely.by: {:?}", err);
                break (serde_json::json!([]), err.to_string());
            }
        }
    };

    if !is_ok.is_empty() {
        return Ok(OAuthResponse::PollingFailure(is_ok));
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

#[derive(Deserialize)]
struct ElyAccount {
    username: String,
    uuid: String,
}

pub async fn fetch_ely_account(token: AccountToken) -> anyhow::Result<AuthResult> {
    let access_token = token.access_token;

    let account: ElyAccount = reqwest::Client::new()
        .post("https://account.ely.by/api/account/v1/info")
        .header("Authorization", &format!("Bearer {access_token}"))
        .send()
        .await
        .context("failed to fetch account info from Ely.by")?
        .error_for_status()
        .context("failed to fetch account info from Ely.by")?
        .json()
        .await
        .context("failed to parse account info from Ely.by")?;

    let skin = match Skin::from_ely(&account.username).await {
        Ok(skin) => skin,
        Err(e) => {
            spdlog::error!("failed to get Ely.by account skin: {:?}", e);
            Skin::default()
        }
    };

    let my_client = Account {
        token: Some(AccountToken {
            token_type: "Bearer".into(),
            access_token,
            refresh_token: None,
            expires_at: None,
        }),
        skin,
        uuid: account.uuid,
        name: account.username,
        kind: AccountType::Ely,
    };

    Ok(AuthResult::Success(my_client))
}
