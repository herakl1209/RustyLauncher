// Ely.by uses standard protocols for OAuth :)

use anyhow::Context;

use crate::{
    accounts::{
        base::{Account, AccountToken, AccountType, AuthResult, DeviceCodeResponse, OAuthResponse},
        skin::Skin,
    },
    crash,
};

pub async fn ely_device_code() -> anyhow::Result<DeviceCodeResponse> {
    let client_id = env!("ELYBY_CLIENT_ID");

    if client_id.is_empty() {
        crash("Tried to call ely_device_code() while env variable ELY_CLIENT_ID is empty.")
    }

    let response = reqwest::Client::new()
        .post("https://account.ely.by/api/oauth2/v1/devicecode")
        .form(&[
            ("client_id", &*client_id),
            ("scope", "minecraft_server_session account_info"),
        ])
        .send()
        .await
        .context("Failed code request")?;

    if !response.status().is_success() {
        return Ok(DeviceCodeResponse::FetchFail);
    }

    let code_json: serde_json::Value = response
        .json()
        .await
        .context("Failed to parse device code JSON from Ely.by")?;

    if code_json["device_code"].is_null() || code_json["user_code"].is_null() {
        return Ok(DeviceCodeResponse::InvalidData);
    }

    Ok(DeviceCodeResponse::Success(code_json))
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
                ("client_id", &*client_id),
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
                            tracing::error!(%body, "device code polling failed for ely.by");
                        }
                    }
                } else {
                    break (body, String::new());
                }
            }
            Err(err) => {
                tracing::error!(?err, "fatal error while polling token for ely.by");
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

pub async fn fetch_ely_account(token: AccountToken) -> anyhow::Result<AuthResult> {
    let access_token = token.access_token;

    let response = reqwest::Client::new()
        .post("https://account.ely.by/api/account/v1/info")
        .header("Authorization", &format!("Bearer {access_token}"))
        .send()
        .await
        .context("Failed to fetch account info from Ely.by")?;

    if !response.status().is_success() {
        return Ok(AuthResult::InfoFetchFailure);
    }

    let info_json: serde_json::Value = response
        .json()
        .await
        .context("Failed to parse JSON from received account info (Ely.by)")?;

    let Some(username) = info_json["username"].as_str() else {
        return Ok(AuthResult::InvalidData);
    };

    let Some(uuid) = info_json["uuid"].as_str() else {
        return Ok(AuthResult::InvalidData);
    };

    let skin = match Skin::from_ely(username).await {
        Ok(skin) => skin,
        Err(e) => {
            tracing::error!(?e, "Failed to get Ely.by skin");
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
        index: -1,
    };

    Ok(AuthResult::Success(my_client))
}
