// The base for all accounts, shared stuff between MSA, Ely.by and Offline accounts basically...
// The entire accounts folder is also a full rewrite of the former account.rs, which had Microsoft support bolted on
// and had some vibecoded parts for the Microsoft account flow which left me fighting it...
use crate::accounts::skin::Skin;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceCode {
    pub user_code: String,
    pub device_code: String,
}

#[derive(Debug, Clone)]
pub enum DeviceCodeResponse {
    Success(DeviceCode),
    EdgeCase(String),
}

#[derive(Debug, Clone, Copy)]
pub enum OAuthType {
    Msa,
    Ely,
}

#[derive(Debug, Clone)]
pub enum OAuthResponse {
    Success(AccountToken),
    PollingFailure(String),
    InvalidData,
    EdgeCase(String),
}

#[derive(Debug, Clone)]
pub enum AuthResult {
    Success(Account),
    EdgeCase(String),
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub enum AccountType {
    Ely,
    Msa,
    Offline,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct AccountToken {
    pub access_token: String,
    pub token_type: String,
    // microsoft specifics, ely.by's tokens don't expire xddd
    pub refresh_token: Option<String>,
    pub expires_at: Option<i64>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Clone)]
pub struct Account {
    pub token: Option<AccountToken>,
    pub skin: Skin,
    pub uuid: String,
    pub name: String,
    pub kind: AccountType,
}
