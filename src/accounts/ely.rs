// Ely.by uses standard protocols for OAuth :)

use serde::Deserialize;

use super::{
    Account, AccountToken, AccountType, DeviceCode, NetworkSnafu, OAuthResult,
    TOKEN_INTERVAL_DURATION, TokenPollResult, skin::Skin,
};

use crate::crash;
use snafu::{ResultExt, whatever};

pub async fn device_code() -> OAuthResult<DeviceCode> {
    let Some(client_id) = option_env!("ELYBY_CLIENT_ID") else {
        crash("Tried to call ely::device_code() while env variable ELYBY_CLIENT_ID is none.")
    };

    let response: DeviceCode = reqwest::Client::new()
        .post("https://account.ely.by/api/oauth2/v1/devicecode")
        .form(&[
            ("client_id", client_id),
            ("scope", "minecraft_server_session account_info"),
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
    let Some(client_id) = option_env!("ELYBY_CLIENT_ID") else {
        crash("Watermelon.")
    };

    let client = reqwest::Client::new();

    let mut interval = TOKEN_INTERVAL_DURATION;

    let token: String = loop {
        tokio::time::sleep(interval).await;

        let result: TokenPollResult = client
            .post("https://account.ely.by/api/oauth2/v1/token")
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
            TokenPollResult::Success { access_token, .. } => break access_token,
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

    Ok(AccountToken {
        access_token: token,
        refresh_token: None,
        expires_at: None,
    })
}

#[derive(Deserialize)]
struct ElyAccount {
    username: String,
    uuid: String,
}

pub async fn fetch_account(token: AccountToken) -> OAuthResult<Account> {
    let account: ElyAccount = reqwest::Client::new()
        .post("https://account.ely.by/api/account/v1/info")
        .bearer_auth(&token.access_token)
        .send()
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?
        .json()
        .await
        .context(NetworkSnafu)?;

    let skin = match Skin::from_ely(&account.username).await {
        Ok(skin) => skin,
        Err(e) => {
            spdlog::error!("failed to get Ely.by account skin: {:?}", e);
            Skin::default()
        }
    };

    Ok(Account {
        token: Some(token),
        skin,
        uuid: account.uuid,
        name: account.username,
        kind: AccountType::Ely,
    })
}
