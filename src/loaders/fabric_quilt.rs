use std::{collections::HashSet, path::Path};

use anyhow::Context;
use serde::Deserialize;

use crate::{
    download_streamer::{Batch, BatchLabel, Checksum, DownloadEntry},
    moyang::{self, Library, VersionDetail},
};

#[derive(Deserialize, Debug)]
pub struct FabricLoaderEntry {
    pub loader: FabricLoader,
    pub intermediary: Option<FabricIntermediary>,
    #[serde(rename = "launcherMeta")]
    pub launcher_meta: LauncherMeta,
}

#[derive(Deserialize, Debug)]
pub struct FabricLoader {
    #[serde(default)]
    pub maven: String,
}

#[derive(Deserialize, Debug)]
pub struct FabricIntermediary {
    pub maven: String,
}

#[derive(Deserialize, Debug)]
pub struct LauncherMeta {
    // pub version: u32,
    pub libraries: LauncherMetaLibraries,
    #[serde(rename = "mainClass")]
    pub main_class: LauncherMetaMainClass,
}

#[derive(Deserialize, Debug)]
pub struct LauncherMetaLibraries {
    pub common: Vec<FabricLibrary>,
    #[serde(default)]
    pub client: Vec<FabricLibrary>,
}

#[derive(Deserialize, Debug)]
pub struct FabricLibrary {
    pub name: String,
    pub url: String,
    pub sha1: Option<String>,
    pub sha256: Option<String>,
    pub size: Option<u64>,
}

#[derive(Deserialize, Debug)]
#[serde(untagged)]
pub enum LauncherMetaMainClass {
    V2 { client: String },
    V1(String),
}

impl LauncherMetaMainClass {
    pub fn client(&self) -> &str {
        match self {
            Self::V2 { client } => client,
            Self::V1(s) => s,
        }
    }
}

pub const FABRIC_META: &str = "https://meta.fabricmc.net/v2/versions/loader";
pub const QUILT_META: &str = "https://meta.quiltmc.org/v3/versions/loader";

pub async fn fetch_version(
    game_version: &str,
    loader_version: &str,
    url: &str,
) -> anyhow::Result<FabricLoaderEntry> {
    let url = format!("{url}/{game_version}/{loader_version}");
    let request: FabricLoaderEntry = reqwest::get(&url)
        .await
        .context("failed to get loader list for fabric/quilt")?
        .error_for_status()
        .context("failed to get loader list for fabric/quilt")?
        .json()
        .await
        .context("failed to turn loader list into JSON")?;

    Ok(request)
}

pub const FABRIC_MAVEN: &str = "https://maven.fabricmc.net";
pub const QUILT_MAVEN: &str = "https://maven.quiltmc.org/repository/release";

pub fn apply_loader(
    entry: &FabricLoaderEntry,
    data_path: &Path,
    url: &str,
) -> (Batch, VersionDetail) {
    let mut downloads = vec![];
    let mut libraries = vec![]; // for the new version detail

    let all_libs = entry
        .launcher_meta
        .libraries
        .common
        .iter()
        .chain(&entry.launcher_meta.libraries.client);

    for lib in all_libs {
        let path = moyang::maven_to_path(&lib.name);
        let download_url = format!("{}{path}", lib.url);

        let checksum = lib
            .sha1
            .as_ref()
            .map(|h| Checksum::Sha1(h.clone()))
            .or_else(|| lib.sha256.as_ref().map(|h| Checksum::Sha256(h.clone())));

        downloads.push(DownloadEntry {
            url: download_url,
            path: data_path.join("libraries").join(&path),
            checksum,
            size: lib.size,
            executable: false,
        });

        libraries.push(Library {
            name: lib.name.clone(),
            url: Some(lib.url.clone()),
            downloads: None,
            natives: None,
            extract: None,
            rules: None,
        })
    }

    let loader_path = moyang::maven_to_path(&entry.loader.maven);
    downloads.push(DownloadEntry {
        url: format!("{url}/{loader_path}"),
        path: data_path.join("libraries").join(&loader_path),
        checksum: None,
        size: None,
        executable: false,
    });

    libraries.push(Library {
        name: entry.loader.maven.clone(),
        url: Some(url.into()),
        downloads: None,
        natives: None,
        extract: None,
        rules: None,
    });

    // Intermediary is always a Fabric artifact, even for Quilt... also intermediary is optional since Minecraft removed obfuscation on modern releases!
    if let Some(ref intermediary) = entry.intermediary {
        let inter_path = moyang::maven_to_path(&intermediary.maven);
        downloads.push(DownloadEntry {
            url: format!("{FABRIC_MAVEN}/{inter_path}"),
            path: data_path.join("libraries").join(&inter_path),
            checksum: None,
            size: None,
            executable: false,
        });

        libraries.push(Library {
            name: intermediary.maven.clone(),
            url: Some(FABRIC_MAVEN.into()),
            downloads: None,
            natives: None,
            extract: None,
            rules: None,
        });
    }

    (
        Batch {
            label: BatchLabel::Libraries,
            entries: downloads,
            max_parallel: 16,
        },
        VersionDetail {
            libraries,
            main_class: Some(entry.launcher_meta.main_class.client().to_owned()),
            ..Default::default()
        },
    )
}

pub const FABRIC_VERSION_LIST: &str = "https://meta.fabricmc.net/v2/versions/game";
pub const QUILT_VERSION_LIST: &str = "https://meta.quiltmc.org/v3/versions/game";

#[derive(Deserialize)]
pub struct FabricVersion {
    pub version: String,
}

#[derive(Debug, Clone)]
pub struct FabricCache {
    pub game_versions: HashSet<String>,
    pub loader_versions: Vec<String>,
}

pub async fn get_everything(loader_url: &str, game_url: &str) -> anyhow::Result<FabricCache> {
    let version_list: Vec<FabricVersion> = reqwest::get(game_url)
        .await
        .context("failed to get version list for fabric/quilt")?
        .error_for_status()
        .context("failed to get version list for fabric/quilt")?
        .json()
        .await
        .context("failed to parse version list for fabric/quilt")?;

    let version_set: HashSet<String> = version_list.iter().map(|v| v.version.to_owned()).collect();

    let loader_list: Vec<FabricVersion> = reqwest::get(loader_url)
        .await
        .context("failed to get loader list for fabric/quilt")?
        .error_for_status()
        .context("failed to get loader list for fabric/quilt")?
        .json()
        .await
        .context("failed to parse loader list for fabric/quilt")?;

    let loader_vec: Vec<String> = loader_list.iter().map(|v| v.version.to_owned()).collect();

    Ok(FabricCache {
        game_versions: version_set,
        loader_versions: loader_vec,
    })
}
