use std::{collections::HashMap, path::PathBuf};
use tokio::process::Command;

use anyhow::Context;
use serde::Deserialize;

use crate::jarva::JavaInstall;

#[derive(Deserialize, Debug)]
pub struct ForgeManifest {
    pub promos: HashMap<String, String>,
}

const FORGE_URL: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

pub async fn fetch_latest_stable(game_version: &str) -> anyhow::Result<Option<String>> {
    let promotions: ForgeManifest = reqwest::get(FORGE_URL)
        .await
        .context("failed to fetch forge promotions")?
        .error_for_status()
        .context("failed to fetch forge promotions")?
        .json()
        .await
        .context("failed to turn forge promotions into json")?;

    Ok(promotions
        .promos
        .get(&format!("{game_version}-latest"))
        .cloned())
}

pub async fn patch(patcher: PathBuf, java: JavaInstall) -> anyhow::Result<()> {
    todo!()
}
