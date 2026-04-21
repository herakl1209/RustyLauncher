use std::collections::HashMap;

use anyhow::Context;
use serde::Deserialize;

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
const NEOFORGE_OLD_URL: &str =
    "https://maven.neoforged.net/api/maven/versions/releases/net/neoforged/forge"; // this was from the time when it wasnt net.neoforged.neoforge, this includes 1.20.1

#[derive(Deserialize)]
struct NeoForgeVersions {
    versions: Vec<String>,
}

pub async fn fetch_version(loader_version: &str) -> anyhow::Result<Vec<u8>> {
    let modern = format!(
        "https://maven.neoforged.net/releases/net/neoforged/neoforge/{loader_version}/neoforge-{loader_version}-installer.jar"
    );

    // 1.20.1
    let legacy = format!(
        "https://maven.neoforged.net/releases/net/neoforged/forge/1.20.1-{loader_version}/forge-1.20.1-{loader_version}-installer.jar"
    );

    let client = reqwest::Client::new();

    let modern_exists = client.head(&modern).send().await?;

    let url = if !modern_exists.status().is_success() {
        legacy
    } else {
        modern
    };

    let real_req = reqwest::get(url)
        .await
        .context("failed to GET installer")?
        .bytes()
        .await
        .context("failed to turn installer into bytes")?
        .to_vec();

    Ok(real_req)
}

pub async fn get_versions() -> anyhow::Result<HashMap<String, Vec<String>>> {
    let manifest: NeoForgeVersions = reqwest::get(NEOFORGE_VERSIONS_URL)
        .await
        .context("failed to GET neoforge manifest")?
        .error_for_status()
        .context("failed to GET neoforge manifest")?
        .json()
        .await
        .context("failed to parse neoforge manifest into JSON")?;

    let second_manifest: NeoForgeVersions = reqwest::get(NEOFORGE_OLD_URL)
        .await
        .context("failed to GET 1.20.1 neoforge manifest")?
        .error_for_status()
        .context("failed to GET 1.20.1 neoforge manifest")?
        .json()
        .await
        .context("failed to parse 1.20.1 neoforge manifest into JSON")?;

    let mut map: HashMap<String, Vec<String>> = HashMap::new();

    for version in manifest.versions.iter() {
        let mc_key = neoforge_to_mc(&version);
        map.entry(mc_key).or_default().push(version.to_owned());
    }

    for version in second_manifest.versions.iter() {
        if let Some((ver, loader_ver)) = version.split_once('-') {
            map.entry(ver.to_owned())
                .or_default()
                .push(loader_ver.to_owned());
        }
    }

    Ok(map)
}
