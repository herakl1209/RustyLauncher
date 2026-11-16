use crate::{LIBRARIES_DIR, error::Error, mojang};
use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::{
    download_streamer::{Checksum, DownloadEntry},
    mojang::{Library, VersionDetail},
};

#[derive(Deserialize, Debug)]
pub struct FabricVersionDetails {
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
    pub main_class: MainClass,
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
    pub sha512: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum MainClass {
    V2 { client: String },
    V1(String),
}

pub const FABRIC_META: &str = "https://meta.fabricmc.net/v2/versions/loader";
pub const QUILT_META: &str = "https://meta.quiltmc.org/v3/versions/loader";

pub const FABRIC_MAVEN: &str = "https://maven.fabricmc.net";
pub const QUILT_MAVEN: &str = "https://maven.quiltmc.org/repository/release";

impl FabricVersionDetails {
    pub async fn get(
        game_version: &str,
        loader_version: &str,
        meta: &str,
        client: &reqwest::Client,
    ) -> Result<Self, Error> {
        Ok(client
            .get(format!("{meta}/{game_version}/{loader_version}"))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }

    pub async fn get_entries(
        &self,
        maven: &str,
        client: &reqwest::Client,
    ) -> Result<Vec<DownloadEntry>, Error> {
        let library_entries: Vec<DownloadEntry> = self
            .launcher_meta
            .libraries
            .common
            .iter()
            .chain(&self.launcher_meta.libraries.client)
            .map(|lib| {
                let path = mojang::maven_to_path(&lib.name);

                DownloadEntry::File {
                    url: format!("{}{path}", lib.url),
                    path: LIBRARIES_DIR.join(path),
                    checksum: lib
                        .sha512
                        .clone()
                        .map(|checksum| Checksum::Sha512(checksum)),
                    #[cfg(unix)]
                    executable: false,
                }
            })
            .collect();

        let loader_path = mojang::maven_to_path(&self.loader.maven);
        let loader_url = format!("{maven}/{loader_path}");
        let loader_checksum = client
            .get(format!("{loader_url}.sha1")) // sha512 isnt available everywhere here, but sha1 is
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        let loader_entry = DownloadEntry::File {
            url: loader_url,
            path: LIBRARIES_DIR.join(loader_path),
            checksum: Some(Checksum::Sha1(loader_checksum)),
            #[cfg(unix)]
            executable: false,
        };

        let intermediary_entry = if let Some(intermediary) = self.intermediary.as_ref() {
            let path = mojang::maven_to_path(&intermediary.maven);
            let url = format!("{FABRIC_MAVEN}/{path}"); // intermediary always uses Fabric's maven, regardless of whether it's Quilt/Fabric
            let checksum = client
                .get(format!("{url}.sha512"))
                .send()
                .await?
                .error_for_status()?
                .text()
                .await?;

            Some(DownloadEntry::File {
                url,
                path: LIBRARIES_DIR.join(path),
                checksum: Some(Checksum::Sha512(checksum)),
                #[cfg(unix)]
                executable: false,
            })
        } else {
            None
        };

        let mut entries = vec![loader_entry];
        entries.extend(library_entries);

        if let Some(intermediary_entry) = intermediary_entry {
            entries.push(intermediary_entry);
        }

        Ok(entries)
    }

    pub fn get_version_detail(&self) -> VersionDetail {
        let required_libraries = self
            .launcher_meta
            .libraries
            .common
            .iter()
            .chain(&self.launcher_meta.libraries.client)
            .map(|lib| Library {
                name: lib.name.clone(),
                url: None,
                downloads: None,
                natives: None,
                extract: None,
                rules: None,
            });

        let loader_library = Library {
            name: self.loader.maven.clone(),
            url: None,
            downloads: None,
            natives: None,
            extract: None,
            rules: None,
        };

        let intermediary_library = self.intermediary.as_ref().map(|intermediary| Library {
            name: intermediary.maven.clone(),
            url: None,
            downloads: None,
            natives: None,
            extract: None,
            rules: None,
        });

        let mut libraries = vec![loader_library];
        libraries.extend(required_libraries);

        if let Some(intermediary_library) = intermediary_library {
            libraries.push(intermediary_library);
        };

        let main_class = match self.launcher_meta.main_class.clone() {
            MainClass::V1(main_class) => main_class,
            MainClass::V2 { client } => client,
        };

        VersionDetail {
            libraries,
            main_class: Some(main_class),
            ..Default::default()
        }
    }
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
