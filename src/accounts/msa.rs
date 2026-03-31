// i hate this
use crate::{
    accounts::{
        base::{Account, AccountToken, AccountType, AuthResult, DeviceCodeResponse, OAuthResponse},
        skin::Skin,
    },
    crash,
};
use anyhow::Context;

// The main Microsoft auth chain. Made to be used in other functions so they don't have to go through
// the gruesome API
// XBL -> XSTS -> MC token
pub async fn msa_chain(msa_token: &str) -> anyhow::Result<AccountToken> {
    let client = reqwest::Client::new();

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

    let xbl_json: serde_json::Value = client
        .post("https://user.auth.xboxlive.com/user/authenticate")
        .json(&xbl_body)
        .send()
        .await
        .context("Failed to send JSON data to MSA -> XBL auth")?
        .error_for_status()
        .context("MSA -> XBL auth returned error status")?
        .json()
        .await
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

    let xsts_json: serde_json::Value = client
        .post("https://xsts.auth.xboxlive.com/xsts/authorize")
        .json(&xsts_body)
        .send()
        .await
        .context("Failed to send JSON data to XBL -> XSTS auth")?
        .error_for_status()
        .context("XBL -> XSTS auth returned error status")?
        .json()
        .await
        .context("Failed to read JSON from XBL -> XSTS auth")?;

    let xsts_token = xsts_json["Token"]
        .as_str()
        .context("Failed to get Token from XSTS JSON")?;

    // XSTS -> Minecraft
    let mc_body = serde_json::json!({
        "identityToken": format!("XBL3.0 x={uhs};{xsts_token}")
    });

    let mc_json: serde_json::Value = client
        .post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .json(&mc_body)
        .send()
        .await
        .context("Failed to send JSON data to XSTS -> Minecraft auth")?
        .error_for_status()
        .context("XSTS -> Minecraft auth returned error status")?
        .json()
        .await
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
pub async fn msa_device_code() -> anyhow::Result<DeviceCodeResponse> {
    let client_id = env!("MSA_CLIENT_ID");

    if client_id.is_empty() {
        crash("Tried to call msa_device_code() while MSA_CLIENT_ID is empty.")
    }

    let response = reqwest::Client::new()
        .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode")
        .form(&[
            ("client_id", &*client_id),
            ("scope", "XboxLive.signin offline_access"),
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
        .context("Failed to parse device code JSON from Microsoft")?;

    if code_json["device_code"].is_null() || code_json["user_code"].is_null() {
        return Ok(DeviceCodeResponse::InvalidData);
    }

    Ok(DeviceCodeResponse::Success(code_json))
}

pub async fn msa_flow(device_code: &str) -> anyhow::Result<OAuthResponse> {
    let client_id = env!("MSA_CLIENT_ID");

    let interval = std::time::Duration::from_secs(5);

    let client = reqwest::Client::new();

    let (token_post, is_ok): (serde_json::Value, String) = loop {
        tokio::time::sleep(interval).await;

        match client
            .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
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
                    .context("Failed to parse token exchange JSON for MSA")?;

                if !status.is_success() {
                    match body["error"].as_str().unwrap_or("") {
                        "authorization_pending" | "slow_down" => {}
                        _ => {
                            tracing::error!(%body, "device code polling failed for MSA");
                        }
                    }
                } else {
                    break (body, String::new());
                }
            }
            Err(err) => {
                tracing::error!(?err, "fatal error while polling token for MSA");
                break (serde_json::json!([]), err.to_string());
            }
        };
    };

    if !is_ok.is_empty() {
        return Ok(OAuthResponse::PollingFailure(is_ok));
    }

    let Some(token) = token_post["access_token"].as_str() else {
        return Ok(OAuthResponse::InvalidData);
    };

    let Some(refresh_token) = token_post["refresh_token"].as_str() else {
        return Ok(OAuthResponse::InvalidData);
    };

    let mut mc_token = msa_chain(token).await?;
    mc_token.refresh_token = Some(refresh_token.into());

    Ok(OAuthResponse::Success(mc_token))
}

pub async fn fetch_msa_account(token: AccountToken) -> anyhow::Result<AuthResult> {
    let profile: serde_json::Value = reqwest::Client::new()
        .get("https://api.minecraftservices.com/minecraft/profile")
        .header("Authorization", &format!("Bearer {}", token.access_token))
        .send()
        .await
        .context("Failed to fetch MC profile")?
        .error_for_status()
        .context("MC profile request returned error status")?
        .json()
        .await
        .context("Failed to parse MC profile JSON")?;

    let Some(username) = profile["name"].as_str() else {
        return Ok(AuthResult::InvalidData);
    };

    let Some(uuid) = profile["id"].as_str() else {
        return Ok(AuthResult::InvalidData);
    };

    let skin = match Skin::from_mojang(&profile).await {
        Ok(skin) => skin,
        Err(e) => {
            tracing::error!(?e, "Failed to get Microsoft skin");
            Skin::default()
        }
    };

    Ok(AuthResult::Success(Account {
        token: Some(token),
        skin: skin,
        uuid: uuid.into(),
        name: username.into(),
        kind: AccountType::Msa,
        index: -1,
    }))
}

// For account refreshing. This is why we need a separate MSA chain function...
pub async fn msa_refresh(refresh_token: &str) -> anyhow::Result<AuthResult> {
    let client_id = env!("MSA_CLIENT_ID");

    let body: serde_json::Value = reqwest::Client::new()
        .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
        .form(&[
            ("client_id", &*client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await
        .context("MSA refresh token request failed")?
        .error_for_status()
        .context("MSA refresh returned error status")?
        .json()
        .await
        .context("Failed to parse MSA refresh response")?;

    let new_msa_token = body["access_token"]
        .as_str()
        .context("No access_token in refresh response")?;
    let new_refresh = body["refresh_token"]
        .as_str()
        .context("No refresh_token in refresh response")?;

    let mut mc_token = msa_chain(new_msa_token).await?;
    mc_token.refresh_token = Some(new_refresh.into());

    // Fetch an account
    fetch_msa_account(mc_token).await
}
