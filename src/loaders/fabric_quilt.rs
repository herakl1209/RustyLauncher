use std::path::Path;

use anyhow::Context;
use serde::Deserialize;

use crate::{
    downloads::{Batch, BatchLabel, Checksum, DownloadEntry},
    moyang::{self, Library, VersionDetail},
};

#[derive(Deserialize, Debug)]
pub struct FabricLoaderEntry {
    pub loader: FabricLoader,
    pub intermediary: FabricIntermediary,
    #[serde(rename = "launcherMeta")]
    pub launcher_meta: LauncherMeta,
}

#[derive(Deserialize, Debug)]
pub struct FabricLoader {
    pub version: String,
    #[serde(default)]
    pub stable: bool,
    pub maven: String,
}

#[derive(Deserialize, Debug)]
pub struct FabricIntermediary {
    pub maven: String,
    // pub version: String,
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
pub struct LauncherMetaMainClass {
    pub client: String,
}

pub const FABRIC_META: &str = "https://meta.fabricmc.net/v2/versions/loader";
pub const QUILT_META: &str = "https://meta.quiltmc.org/v3/versions/loader";

pub async fn fetch_latest_stable(
    game_version: &str,
    url: &str,
) -> anyhow::Result<FabricLoaderEntry> {
    let url = format!("{url}/{game_version}");
    let raw: Vec<serde_json::Value> = reqwest::get(&url)
        .await
        .context("Failed to fetch loader list")?
        .error_for_status()
        .context("Failed to fetch loader list")?
        .json()
        .await
        .context("Failed to read loader list")?;

    // Only keep v2 launcher meta entries (v1 has a different schema)
    let v2_entries: Vec<FabricLoaderEntry> = raw
        .into_iter()
        .filter(|v| v.pointer("/launcherMeta/version").and_then(|v| v.as_u64()) == Some(2))
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();

    let stable_idx = v2_entries.iter().position(|e| e.loader.stable);
    let idx = stable_idx.unwrap_or(0); // fallback to first for Quilt (no stable flag)
    v2_entries
        .into_iter()
        .nth(idx)
        .context("No loader found for this version")
}

pub const FABRIC_MAVEN: &str = "https://maven.fabricmc.net";
pub const QUILT_MAVEN: &str = "https://maven.quiltmc.org/repository/release";

pub fn apply_loader(
    entry: &FabricLoaderEntry,
    // detail: &mut VersionDetail,
    data_path: &Path,
    url: &str,
) -> (Batch, VersionDetail) {
    // detail.main_class = Some(entry.launcher_meta.main_class.client.clone());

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
            extract_to: None,
        });

        // detail.libraries.push(Library {
        //     name: lib.name.clone(),
        //     url: Some(lib.url.clone()),
        //     downloads: None,
        //     natives: None,
        //     extract: None,
        //     rules: None,
        // });
        //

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
        extract_to: None,
    });
    // detail.libraries.push(Library {
    //     name: entry.loader.maven.clone(),
    //     url: Some(url.into()),
    //     downloads: None,
    //     natives: None,
    //     extract: None,
    //     rules: None,
    // });

    libraries.push(Library {
        name: entry.loader.maven.clone(),
        url: Some(url.into()),
        downloads: None,
        natives: None,
        extract: None,
        rules: None,
    });

    // Intermediary is always a Fabric artifact, even for Quilt
    let inter_path = moyang::maven_to_path(&entry.intermediary.maven);
    downloads.push(DownloadEntry {
        url: format!("{FABRIC_MAVEN}/{inter_path}"),
        path: data_path.join("libraries").join(&inter_path),
        checksum: None,
        size: None,
        extract_to: None,
    });

    // detail.libraries.push(Library {
    //     name: entry.intermediary.maven.clone(),
    //     url: Some(FABRIC_MAVEN.into()),
    //     downloads: None,
    //     natives: None,
    //     extract: None,
    //     rules: None,
    // });

    libraries.push(Library {
        name: entry.intermediary.maven.clone(),
        url: Some(FABRIC_MAVEN.into()),
        downloads: None,
        natives: None,
        extract: None,
        rules: None,
    });

    (
        Batch {
            label: BatchLabel::Libraries,
            entries: downloads,
            max_parallel: 8,
        },
        VersionDetail {
            libraries,
            main_class: Some(entry.launcher_meta.main_class.client.clone()),
            ..Default::default()
        },
    )
}

pub const FABRIC_VERSION_LIST: &str = "https://meta.fabricmc.net/v2/versions/game";
pub const QUILT_VERSION_LIST: &str = "https://meta.quiltmc.org/v3/versions/game";

#[derive(Deserialize, Debug, Clone)]
pub struct FabricVersion {
    pub stable: bool,
    pub version: String,
}

pub async fn get_versions(url: &str) -> anyhow::Result<Vec<FabricVersion>> {
    let list = reqwest::get(url)
        .await
        .context("failed to fetch fabric available versions")?
        .error_for_status()
        .context("failed to fetch fabric available versions")?
        .json()
        .await
        .context("failed to read fabric available versions json")?;

    Ok(list)
}
