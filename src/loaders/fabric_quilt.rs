use crate::{LIBRARIES_DIR, error::Error, mojang};
use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::{
    download_streamer::{Checksum, DownloadEntry},
    mojang::{Library, VersionDetail},
};

pub const FABRIC_META: &str = "https://meta.fabricmc.net/v2/versions/loader";
pub const QUILT_META: &str = "https://meta.quiltmc.org/v3/versions/loader";
pub const ORNITHE_META: &str = "https://meta.ornithemc.net/v3/versions/gen2/fabric-loader";

pub const ORNITHE_ADDITIONAL_LIBRARIES: &str =
    "https://meta.ornithemc.net/v3/versions/gen2/libraries";

pub async fn get_version_detail(
    meta: &str,
    additional_libraries: Option<&str>,
    game_version: &str,
    loader_version: &str,
    client: &reqwest::Client,
) -> Result<VersionDetail, Error> {
    let mut version_detail: VersionDetail = client
        .get(format!(
            "{meta}/{game_version}/{loader_version}/profile/json"
        ))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    if let Some(additional_libraries_url) = additional_libraries {
        let additional_libraries: Vec<Library> = client
            .get(format!("{additional_libraries_url}/{game_version}"))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        version_detail.libraries.extend(additional_libraries);
    };

    Ok(version_detail)
}

pub fn get_download_entries(version_detail: &VersionDetail) -> Vec<DownloadEntry> {
    version_detail
        .libraries
        .iter()
        .filter_map(|lib| {
            let Library {
                name,
                url: Some(url),
                sha1,
                ..
            } = lib
            else {
                return None;
            };

            let path = mojang::maven_to_path(&name);

            Some(DownloadEntry::File {
                url: format!("{url}{path}"),
                path: LIBRARIES_DIR.join(path),
                checksum: sha1.clone().map(Checksum::Sha1),
                #[cfg(unix)]
                executable: false,
            })
        })
        .collect()
}

pub const FABRIC_VERSION_LIST: &str = "https://meta.fabricmc.net/v2/versions/game";
pub const QUILT_VERSION_LIST: &str = "https://meta.quiltmc.org/v3/versions/game";
pub const ORNITHE_VERSION_LIST: &str = "https://meta.ornithemc.net/v3/versions/gen2/game";

#[derive(Deserialize)]
pub struct FabricVersion {
    pub version: String,
}

#[derive(Debug, Clone)]
pub struct FabricCache {
    pub game_versions: HashSet<String>,
    pub loader_versions: Vec<String>,
}

impl FabricCache {
    pub async fn get(
        loader_versions_url: &str,
        game_versions_url: &str,
        client: &reqwest::Client,
    ) -> Result<Self, Error> {
        let game_versions: HashSet<String> = client
            .get(game_versions_url)
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<FabricVersion>>()
            .await?
            .into_iter()
            .map(|ver| ver.version)
            .collect();

        let loader_versions: Vec<String> = client
            .get(loader_versions_url)
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<FabricVersion>>()
            .await?
            .into_iter()
            .map(|ver| ver.version)
            .collect();

        Ok(FabricCache {
            game_versions,
            loader_versions,
        })
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Icon {
    Single(String),
    Multiple(HashMap<String, String>),
}

#[derive(Deserialize)]
pub struct Mod {
    pub name: Option<String>,
    pub id: String,
    pub icon: Icon,
}
