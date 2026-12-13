use crate::{
    LIBRARIES_DIR,
    download_streamer::{Checksum, DownloadEntry},
    error::Error,
    mojang::{self, Argument, Arguments, Library, LibraryDownloads, VersionDetail},
};
use serde::Deserialize;
use std::collections::{HashMap, hash_map};

#[derive(Deserialize)]
struct Metadata {
    versions: Vec<Version>,
}

#[derive(Deserialize)]
struct Version {
    version: String,
    requires: Vec<VersionRequirements>,
    recommended: bool,
}

#[derive(Deserialize)]
struct VersionRequirements {
    equals: String,
    uid: String,
}

pub const FORGE_META: &str = "https://elyprismlauncher.github.io/meta/v1/net.minecraftforge";
pub const NEOFORGE_META: &str = "https://elyprismlauncher.github.io/meta/v1/net.neoforged";

const MINECRAFT_UID: &str = "net.minecraft";

pub type ForgeCache = HashMap<String, Vec<String>>;

// use regular fn here, as ForgeCache is just a type, not a struct
pub async fn get_versions(meta: &str, client: &reqwest::Client) -> Result<ForgeCache, Error> {
    let metadata: Metadata = client
        .get(meta)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let mut cache: ForgeCache = HashMap::new();

    for version in metadata.versions.into_iter() {
        let Some(minecraft_version) = version
            .requires
            .iter()
            .find(|r| r.uid == MINECRAFT_UID)
            .map(|r| r.equals.clone())
        else {
            log::warn!(
                "failed to find minecraft vesrion for forge/neoforge version: {}",
                version.version
            );
            continue;
        };

        match cache.entry(minecraft_version) {
            hash_map::Entry::Occupied(mut e) => {
                let list = e.get_mut();

                if version.recommended {
                    list.insert(0, version.version);
                } else {
                    list.push(version.version);
                }
            }
            hash_map::Entry::Vacant(e) => {
                e.insert(vec![version.version]);
            }
        }
    }

    Ok(cache)
}

#[derive(Deserialize)]
#[serde(untagged)]
#[serde(rename_all_fields = "camelCase")]
pub enum ForgeVersionDetails {
    ProcessorBased {
        libraries: Vec<Library>,
        maven_files: Vec<Library>,
        minecraft_arguments: String,
        main_class: String,
    },
    TweakClassBased {
        libraries: Vec<Library>,
        #[serde(rename = "+tweakers")]
        tweakers: Vec<String>,
        main_class: String,
    },
}

const MINECRAFT_LIBRARIES_DEFAULT_URL: &str = "https://libraries.minecraft.net/";

impl ForgeVersionDetails {
    pub async fn get(version: &str, meta: &str, client: &reqwest::Client) -> Result<Self, Error> {
        Ok(client
            .get(format!("{meta}/{version}.json"))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?)
    }

    pub async fn get_entries(&self, client: &reqwest::Client) -> Result<Vec<DownloadEntry>, Error> {
        match self {
            ForgeVersionDetails::ProcessorBased {
                libraries,
                maven_files,
                ..
            } => Ok(libraries
                .iter()
                .chain(maven_files)
                .filter_map(|lib| {
                    let Library {
                        downloads:
                            Some(LibraryDownloads {
                                artifact: Some(artifact),
                                ..
                            }),
                        name,
                        ..
                    } = lib
                    else {
                        return None;
                    };

                    Some(DownloadEntry::File {
                        url: artifact.url.clone(),
                        path: LIBRARIES_DIR.join(mojang::maven_to_path(name)),
                        checksum: Some(Checksum::Sha1(artifact.sha1.clone())),
                        #[cfg(unix)]
                        executable: false,
                    })
                })
                .collect()),
            ForgeVersionDetails::TweakClassBased { libraries, .. } => {
                let mut entries = Vec::new();

                for lib in libraries.iter() {
                    if let Library {
                        downloads:
                            Some(LibraryDownloads {
                                artifact: Some(artifact),
                                ..
                            }),
                        name,
                        ..
                    } = lib
                    {
                        entries.push(DownloadEntry::File {
                            url: artifact.url.clone(),
                            path: LIBRARIES_DIR.join(mojang::maven_to_path(name)),
                            checksum: Some(Checksum::Sha1(artifact.sha1.clone())),
                            #[cfg(unix)]
                            executable: false,
                        });
                        continue;
                    };

                    let path = mojang::maven_to_path(&lib.name);
                    let url = format!(
                        "{}{path}",
                        lib.url
                            .as_ref()
                            .map_or(MINECRAFT_LIBRARIES_DEFAULT_URL, |s| s.as_str())
                    );
                    let checksum_request = client.get(format!("{url}.sha1")).send().await?;

                    let checksum = if checksum_request.status() != reqwest::StatusCode::NOT_FOUND {
                        Some(
                            checksum_request
                                .error_for_status()?
                                .text()
                                .await?
                                .trim_end()
                                .to_string(),
                        )
                    } else {
                        None
                    };

                    entries.push(DownloadEntry::File {
                        url,
                        path: LIBRARIES_DIR.join(path),
                        checksum: checksum.map(Checksum::Sha1),
                        #[cfg(unix)]
                        executable: false,
                    });
                }

                Ok(entries)
            }
        }
    }

    pub fn get_version_detail(&self) -> VersionDetail {
        match self {
            // maven files are skipped here because they are purely installer libraries
            ForgeVersionDetails::ProcessorBased {
                libraries,
                minecraft_arguments,
                main_class,
                ..
            } => {
                let libraries = libraries
                    .iter()
                    .map(|lib| Library {
                        name: lib.name.clone(),
                        downloads: None,
                        url: None,
                        natives: None,
                        extract: None,
                        rules: None,
                        sha1: None,
                    })
                    .collect();

                let arguments: Vec<Argument> = minecraft_arguments
                    .split_whitespace()
                    .map(|s| Argument::Plain(s.to_owned()))
                    .collect();

                VersionDetail {
                    main_class: Some(main_class.clone()),
                    libraries,
                    arguments: Some(Arguments {
                        game: arguments,
                        jvm: Vec::new(),
                        default_user_jvm: None,
                    }),
                    ..Default::default()
                }
            }
            ForgeVersionDetails::TweakClassBased {
                libraries,
                tweakers,
                main_class,
            } => {
                let libraries = libraries
                    .iter()
                    .map(|lib| Library {
                        name: lib.name.clone(),
                        downloads: None,
                        url: None,
                        natives: None,
                        extract: None,
                        rules: None,
                        sha1: None,
                    })
                    .collect();
                let arguments: String = tweakers
                    .iter()
                    .map(|tweaker| format!("--tweakClass {tweaker}"))
                    .collect::<Vec<String>>()
                    .join(" ");

                VersionDetail {
                    main_class: Some(main_class.clone()),
                    libraries,
                    minecraft_arguments: Some(arguments),
                    ..Default::default()
                }
            }
        }
    }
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
