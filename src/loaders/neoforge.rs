use anyhow::Context;
use serde::Deserialize;

use crate::downloads::{Batch, BatchLabel, DownloadEntry};

pub fn neoforge_to_mc(version: &str) -> String {
    let clean = version.split('-').next().unwrap_or(version);
    let parts: Vec<&str> = clean.split('.').collect();
    let major: u32 = parts[0].parse().unwrap_or(0);

    if major >= 26 {
        let mc = match parts.len() {
            4.. => format!("{}.{}.{}", parts[0], parts[1], parts[2]),
            _ => format!("{}.{}", parts[0], parts[1]),
        };
        mc.strip_suffix(".0").unwrap_or(&mc).to_string()
    } else {
        let minor: u32 = parts[1].parse().unwrap_or(0);
        if minor == 0 {
            format!("1.{}", parts[0]) // "1.21" not "1.21.0"
        } else {
            format!("1.{}.{}", parts[0], parts[1])
        }
    }
}

const NEOFORGE_VERSIONS_URL: &str =
    "https://maven.neoforged.net/api/maven/versions/releases/net/neoforged/neoforge";

#[derive(Deserialize)]
struct NeoForgeVersions {
    versions: Vec<String>,
}

pub async fn fetch_latest_stable(game_version: &str) -> anyhow::Result<Batch> {
    let manifest: NeoForgeVersions = reqwest::get(NEOFORGE_VERSIONS_URL)
        .await
        .context("failed to GET neoforge manifest")?
        .error_for_status()
        .context("failed to GET neoforge manifest")?
        .json()
        .await
        .context("failed to parse neoforge manifest into JSON")?;

    if let Some(version) = manifest
        .versions
        .iter()
        .filter(|v| !v.contains("-beta"))
        .filter(|v| neoforge_to_mc(v) == game_version)
        .last()
        .cloned()
    {
        let url = format!(
            "https://maven.neoforged.net/releases/net/neoforged/neoforge/{version}/neoforge-{version}-installer.jar"
        );

        Ok(Batch {
            label: BatchLabel::Libraries,
            entries: vec![DownloadEntry {
                url,
                path: std::env::temp_dir().join(format!("neoforge-{game_version}-{version}.jar")),
                checksum: None,
                size: None,
                extract_to: None,
            }],
            max_parallel: 1,
        })
    } else {
        anyhow::bail!("no stable neoforge version found :(")
    }
}

pub async fn get_versions() -> anyhow::Result<Vec<String>> {
    let manifest: NeoForgeVersions = reqwest::get(NEOFORGE_VERSIONS_URL)
        .await
        .context("failed to GET neoforge manifest")?
        .error_for_status()
        .context("failed to GET neoforge manifest")?
        .json()
        .await
        .context("failed to parse neoforge manifest into JSON")?;

    let versions: Vec<String> = manifest
        .versions
        .iter()
        .filter(|v| !v.contains("-beta"))
        .filter(|v| !v.contains("-beta") && !v.contains("-alpha"))
        .map(|v| neoforge_to_mc(v))
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();

    Ok(versions)
}
