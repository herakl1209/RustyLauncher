use crate::{
    LIBRARIES_DIR, META_SERVER,
    download_streamer::{Checksum, DownloadEntry},
    error::Error,
    mojang::{self, VersionDetail},
};
use const_format::formatcp;
use serde::Deserialize;
use std::collections::HashMap;

pub const FORGE_META: &str = formatcp!("{META_SERVER}/net.minecraftforge.forge");
pub const NEOFORGE_META: &str = formatcp!("{META_SERVER}/net.neoforged.neoforge");

pub type ForgeCache = HashMap<String, Vec<String>>;

#[derive(Deserialize)]
struct Version {
    normalized: String,
}

// use regular fn here, as ForgeCache is just a type, not a struct
pub async fn get_versions(meta: &str, client: &reqwest::Client) -> Result<ForgeCache, Error> {
    Ok(client
        .get(format!("{meta}.json"))
        .send()
        .await?
        .error_for_status()?
        .json::<HashMap<String, Vec<Version>>>()
        .await?
        .into_iter()
        .map(|(minecraft_version, versions)| {
            (
                minecraft_version,
                versions.into_iter().map(|v| v.normalized).collect(),
            )
        })
        .collect())
}

const MINECRAFT_LIBRARIES_DEFAULT_URL: &str = "https://libraries.minecraft.net/";

pub async fn get_version_detail(
    meta: &str,
    version: &str,
    client: &reqwest::Client,
) -> Result<VersionDetail, Error> {
    Ok(client
        .get(format!("{meta}/{version}.json"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

pub fn get_download_entries(version_detail: &VersionDetail) -> Vec<DownloadEntry> {
    version_detail
        .libraries
        .iter()
        .chain(version_detail.installer_libraries.iter().flatten())
        .chain([version_detail.installer.as_ref()].into_iter().flatten())
        .filter_map(|lib| {
            let path = mojang::maven_to_path(&lib.name);

            if let Some(artifact) = lib
                .downloads
                .as_ref()
                .and_then(|downloads| downloads.artifact.as_ref())
            {
                if artifact.url.is_empty() {
                    return None;
                };

                let path = artifact.path.clone().unwrap_or(path);

                Some(DownloadEntry::File {
                    url: artifact.url.clone(),
                    path: LIBRARIES_DIR.join(path),
                    checksum: Some(Checksum::Sha1(artifact.sha1.clone())),
                    #[cfg(unix)]
                    executable: false,
                })
            } else {
                let url = format!(
                    "{}{path}",
                    lib.url
                        .as_deref()
                        .unwrap_or(MINECRAFT_LIBRARIES_DEFAULT_URL)
                );

                Some(DownloadEntry::File {
                    url,
                    path: LIBRARIES_DIR.join(path),
                    checksum: None,
                    #[cfg(unix)]
                    executable: false,
                })
            }
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mod {
    pub mod_id: String,
    pub display_name: Option<String>,
    pub logo_file: Option<String>,
}

#[derive(Deserialize)]
pub struct ModData {
    pub mods: Vec<Mod>,
}

#[derive(Deserialize)]
pub struct LegacyMod {
    #[serde(rename = "modid")]
    pub mod_id: String,
    pub name: Option<String>,
    #[serde(rename = "logoFile")]
    pub logo_file: Option<String>,
}

#[derive(Deserialize)]
pub struct LegacyModData(pub Vec<LegacyMod>);
