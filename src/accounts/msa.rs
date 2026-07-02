// i hate this

use super::{
    Account, AccountToken, AccountType, DeviceCode, NetworkSnafu, OAuthResult,
    TOKEN_INTERVAL_DURATION, TokenPollResult, skin::Skin,
};

use serde::Deserialize;

use crate::crash;

use snafu::{ResultExt, whatever};

#[derive(Deserialize)]
struct MinecraftToken {
    access_token: String,
    expires_in: u64, // i64 because of jiff::Timestamp return type
}

// The main Microsoft auth chain. Made to be used in other functions so they don't have to go through this chain
// XBL -> XSTS -> MC token
pub async fn msa_chain(msa_token: &str) -> OAuthResult<AccountToken> {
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
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(NetworkSnafu)?;

    let Some(xbl_token) = xbl_json.get("Token").and_then(|v| v.as_str()) else {
        whatever!("xbl_json has no token value")
    };

    let Some(uhs) = xbl_json
        .pointer("/DisplayClaims/xui/0/uhs")
        .and_then(|v| v.as_str())
    else {
        whatever!("xbl_json has no uhs value")
    };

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
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(NetworkSnafu)?;

    let Some(xsts_token) = xsts_json.get("Token").and_then(|v| v.as_str()) else {
        whatever!("xsts_json has no token")
    };

    // XSTS -> Minecraft
    let mc_body = serde_json::json!({
        "identityToken": format!("XBL3.0 x={uhs};{xsts_token}")
    });

    let mc_token: MinecraftToken = client
        .post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .json(&mc_body)
        .send()
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(NetworkSnafu)?;

    Ok(AccountToken {
        access_token: mc_token.access_token,
        refresh_token: None, // The caller will set this
        expires_at: Some(
            (jiff::Timestamp::now().as_second() as u64).saturating_add(mc_token.expires_in),
        ),
    })
}

// Standard OAuth

pub async fn device_code() -> OAuthResult<DeviceCode> {
    let Some(client_id) = option_env!("MSA_CLIENT_ID") else {
        crash("Tried to call msa::device_code() while MSA_CLIENT_ID is empty.")
    };

    let response: DeviceCode = reqwest::Client::new()
        .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode")
        .form(&[
            ("client_id", &*client_id),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(NetworkSnafu)?;

    Ok(response)
}

pub async fn token_poll(device_code: &str) -> OAuthResult<AccountToken> {
    let Some(client_id) = option_env!("MSA_CLIENT_ID") else {
        crash("Watermelon.")
    };

    let client = reqwest::Client::new();

    let mut interval = TOKEN_INTERVAL_DURATION;

    let (token, refresh_token): (String, String) = loop {
        tokio::time::sleep(interval).await;

        let result: TokenPollResult = client
            .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
            .form(&[
                ("client_id", client_id),
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("device_code", device_code),
            ])
            .send()
            .await
            .context(NetworkSnafu)?
            .json()
            .await
            .context(NetworkSnafu)?;

        match result {
            TokenPollResult::Success {
                access_token,
                refresh_token,
            } => {
                if let Some(refresh_token) = refresh_token {
                    break (access_token, refresh_token);
                } else {
                    whatever!("msa token has no refresh token")
                }
            }
            TokenPollResult::Error { error, message } => match error.as_str() {
                "authorization_pending" => {}
                "slow_down" => {
                    interval = interval.saturating_add(TOKEN_INTERVAL_DURATION);
                }
                other => {
                    spdlog::error!("token polling error. error:{other}, message:{:?}", message);
                    whatever!("Token polling error: {other}, message: {:?}", message);
                }
            },
        }
    };

    let mut token = msa_chain(&token).await?;
    token.refresh_token = Some(refresh_token);

    Ok(token)
}

#[derive(Deserialize)]
pub struct MsaSkin {
    pub url: String,
}

#[derive(Deserialize)]
pub struct MsaProfile {
    pub name: String,
    pub id: String,
    pub skins: Vec<MsaSkin>,
}

pub async fn fetch_account(token: AccountToken) -> OAuthResult<Account> {
    let profile: MsaProfile = reqwest::Client::new()
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(&token.access_token)
        .send()
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(NetworkSnafu)?;

    let skin = match Skin::from_mojang(&profile).await {
        Ok(skin) => skin,
        Err(e) => {
            spdlog::error!("failed to get MSA account skin: {:?}", e);
            Skin::default()
        }
    };

    Ok(Account {
        token: Some(token),
        skin,
        uuid: profile.id,
        name: profile.name,
        kind: AccountType::Msa,
    })
}

// For account refreshing. This is why we need a separate MSA chain function...
pub async fn msa_refresh(old_refresh_token: &str) -> OAuthResult<Account> {
    let Some(client_id) = option_env!("MSA_CLIENT_ID") else {
        crash("Watermelon.")
    };

    let result: TokenPollResult = reqwest::Client::new()
        .post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
        .form(&[
            ("client_id", client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", old_refresh_token),
            ("scope", "XboxLive.signin offline_access"),
        ])
        .send()
        .await
        .context(NetworkSnafu)?
        .json()
        .await
        .context(NetworkSnafu)?;

    match result {
        TokenPollResult::Success {
            access_token,
            refresh_token,
        } => {
            if let Some(refresh_token) = refresh_token {
                let mut token = msa_chain(&access_token).await?;
                token.refresh_token = Some(refresh_token);

                Ok(fetch_account(token).await?)
            } else {
                whatever!("MSA token refresh has no refresh_token")
            }
        }
        TokenPollResult::Error { error, message } => {
            spdlog::error!(
                "failure while refreshing MSA account. error:{error}, message:{:?}",
                message
            );
            whatever!("MSA token refresh error: {error}, message: {:?}", message);
        }
    }
}
