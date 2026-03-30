use crate::accounts::{
    base::{Account, AccountType},
    skin::{Skin, crop_head},
};

pub fn create_offline_account(username: &str) -> Account {
    let uuid = uuid::Uuid::new_v3(
        &uuid::Uuid::NAMESPACE_DNS,
        format!("OfflinePlayer:{username}").as_bytes(),
    );

    let stev = include_bytes!("../../assets/steve.png").as_slice();
    let stev_head = crop_head(stev).unwrap();

    Account {
        token: None,
        skin: Skin { head: stev_head },
        name: username.into(),
        uuid: uuid.to_string(),
        kind: AccountType::Offline,
        index: -1,
    }
}
