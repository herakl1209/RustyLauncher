use std::{collections::HashMap, path::PathBuf};
use tokio::process::Command;

use anyhow::Context;
use serde::Deserialize;

use crate::{
    downloads::{Batch, BatchLabel, DownloadEntry},
    jarva::JavaInstall,
};

#[derive(Deserialize, Debug)]
struct ForgeManifest {
    pub promos: HashMap<String, String>,
}

const FORGE_URL: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

pub async fn fetch_latest_stable(game_version: &str) -> anyhow::Result<Batch> {
    let promotions: ForgeManifest = reqwest::get(FORGE_URL)
        .await
        .context("failed to fetch forge promotions")?
        .error_for_status()
        .context("failed to fetch forge promotions")?
        .json()
        .await
        .context("failed to turn forge promotions into JSON")?;

    if let Some(version) = promotions.promos.get(&format!("{game_version}-latest")) {
        let modern = format!(
            "https://maven.minecraftforge.net/net/minecraftforge/forge/{game_version}-{version}/forge-{game_version}-{version}-installer.jar"
        );

        let legacy = format!(
            "https://maven.minecraftforge.net/net/minecraftforge/forge/{game_version}-{version}/forge-{game_version}-{version}-{game_version}-installer.jar"
        );

        // send a little request to check if it exists, as version format changed sometimes
        let response = reqwest::Client::new().head(&modern).send().await?;

        let url = if response.status().is_success() {
            modern
        } else {
            legacy
        };

        Ok(Batch {
            label: BatchLabel::Libraries,
            entries: vec![DownloadEntry {
                url,
                path: std::env::temp_dir().join(format!("forge-{game_version}.jar")),
                checksum: None,
                size: None,
                extract_to: None,
            }],
            max_parallel: 1,
        })
    } else {
        anyhow::bail!("no latest version found for your version :(")
    }
}

pub async fn patch(patcher: PathBuf, java: JavaInstall, data_path: PathBuf) -> anyhow::Result<()> {
    let status = Command::new(&java.java_bin)
        .arg("-jar")
        .arg(&patcher)
        .arg("--installClient")
        .arg(&data_path)
        .status()
        .await
        .context("failed to launch Forge installer")?;

    match status.code() {
        Some(0) => Ok(()),
        Some(code) => anyhow::bail!("forge installer exited with code {code}"),
        None => anyhow::bail!("forge installer was killed"),
    }
}

pub async fn get_versions() -> anyhow::Result<Vec<String>> {
    let promotions: ForgeManifest = reqwest::get(FORGE_URL)
        .await
        .context("failed to fetch forge promotions")?
        .error_for_status()
        .context("failed to fetch forge promotions")?
        .json()
        .await
        .context("failed to turn forge promotions into JSON")?;

    let versions: Vec<String> = promotions
        .promos
        .keys()
        .filter_map(|key| key.split_once('-').map(|(ver, _)| ver.to_string()))
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();

    Ok(versions)
}
