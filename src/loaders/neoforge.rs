use std::collections::HashMap;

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

#[derive(Deserialize)]
struct NeoForgeVersions {
    versions: Vec<String>,
}

pub async fn fetch_version(loader_version: &str) -> reqwest::Result<Vec<u8>> {
    let url = format!(
        "https://maven.neoforged.net/releases/net/neoforged/neoforge/{loader_version}/neoforge-{loader_version}-installer.jar"
    );

    Ok(reqwest::get(url).await?.bytes().await?.to_vec())
}

pub async fn get_versions() -> reqwest::Result<HashMap<String, Vec<String>>> {
    let manifest: NeoForgeVersions = reqwest::get(NEOFORGE_VERSIONS_URL)
        .await?
        .error_for_status()?
        .json()
        .await?;

    let mut map: HashMap<String, Vec<String>> = HashMap::new();

    for version in manifest.versions.iter() {
        let mc_key = neoforge_to_mc(&version);
        map.entry(mc_key).or_default().push(version.to_owned());
    }

    Ok(map)
}
