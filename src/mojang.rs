use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use strum::{IntoStaticStr, VariantArray};

use crate::{
    ASSETS_INDEX_DIR, ASSETS_OBJECTS_DIR, JAVA_DIR, LIBRARIES_DIR, VERSIONS_DIR,
    download_streamer::{Checksum, DownloadEntry},
    ely_patch::{self, AuthlibInjector, PatchedVersion},
    error::Error,
    launch::matches_rules,
    loaders::{fabric_quilt::FabricCache, forge_neoforge::ForgeCache},
};

#[derive(Debug, Clone)]
pub enum ManifestLoaded {
    Minecraft(Result<VersionManifest, Error>),
    Fabric(Result<FabricCache, Error>),
    Quilt(Result<FabricCache, Error>),
    NeoForge(Result<ForgeCache, Error>),
    Forge(Result<ForgeCache, Error>),
    Ornithe(Result<FabricCache, Error>),
}

// VM here stands for Version Manifest
// main version manifest...

#[derive(
    Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Default, VariantArray, IntoStaticStr,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum VersionType {
    #[default]
    Release,
    Snapshot,
    OldAlpha,
    OldBeta,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LatestVM {
    pub release: String,
    pub snapshot: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Version {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: VersionType,
    pub url: String,
    pub sha1: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VersionManifest {
    pub latest: LatestVM,
    pub versions: Vec<Version>,
}

pub const VERSION_MANIFEST_URL: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

pub async fn get_version_manifest(client: &reqwest::Client) -> Result<VersionManifest, Error> {
    Ok(client
        .get(VERSION_MANIFEST_URL)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

// Version specific manifest
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct VersionRange {
    pub min: Option<String>,
    pub max: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct OsRule {
    pub name: Option<String>,
    pub arch: Option<String>,
    /// Regex pattern for OS version matching (e.g. "^10\\.5\\.\\d$")
    pub version: Option<String>,
    #[serde(rename = "versionRange")]
    pub version_range: Option<VersionRange>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RuleAction {
    Allow,
    Disallow,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Features {
    pub is_demo_user: Option<bool>,
    pub has_custom_resolution: Option<bool>,
    pub has_quick_plays_support: Option<bool>,
    pub is_quick_play_singleplayer: Option<bool>,
    pub is_quick_play_multiplayer: Option<bool>,
    pub is_quick_play_realms: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Rule {
    pub action: RuleAction,
    pub os: Option<OsRule>,
    pub features: Option<Features>,
}

// arguments

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum ArgumentValue {
    Single(String),
    Multiple(Vec<String>),
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum Argument {
    Plain(String),
    Conditional {
        rules: Vec<Rule>,
        value: ArgumentValue,
    },
    DefaultValue {
        value: ArgumentValue,
    },
    Unknown(serde_json::Value),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Arguments {
    pub game: Vec<Argument>,
    #[serde(default)]
    pub jvm: Vec<Argument>,
    #[serde(rename = "default-user-jvm")]
    pub default_user_jvm: Option<Vec<Argument>>,
}

// Mojang download entries, not our engine...
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MojangArtifact {
    pub sha1: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VersionDownloads {
    pub client: MojangArtifact,
    pub server: Option<MojangArtifact>,
}

// asset index
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AssetIndexArtifact {
    pub id: String,
    pub sha1: String,
    pub url: String,
}

// Java version
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersion {
    pub component: String, // tuff mojang name
    pub major_version: u16,
}

// Libraries, including pre-1.13 handling
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LibraryArtifact {
    pub path: Option<String>,
    pub sha1: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LibraryDownloads {
    pub artifact: Option<LibraryArtifact>,
    pub classifiers: Option<HashMap<String, LibraryArtifact>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ExtractRules {
    pub exclude: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Library {
    pub downloads: Option<LibraryDownloads>,
    pub name: String,
    pub url: Option<String>,
    pub natives: Option<HashMap<String, String>>,
    pub extract: Option<ExtractRules>,
    pub rules: Option<Vec<Rule>>,
    pub sha1: Option<String>,
}

// logging
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoggingFile {
    pub id: String,
    pub sha1: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LoggingConfig {
    pub argument: String,
    pub file: LoggingFile,
    #[serde(rename = "type")]
    pub log_type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Logging {
    pub client: Option<LoggingConfig>,
}

// Finally, the version detail...
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct VersionDetail {
    pub arguments: Option<Arguments>,
    pub minecraft_arguments: Option<String>,
    pub asset_index: Option<AssetIndexArtifact>,
    pub assets: Option<String>,
    pub downloads: Option<VersionDownloads>,
    pub id: Option<String>,
    pub inherits_from: Option<String>,
    pub java_version: Option<JavaVersion>,
    pub libraries: Vec<Library>,
    pub logging: Option<Logging>,
    pub main_class: Option<String>,
    pub installer_libraries: Option<Vec<Library>>,
    pub installer: Option<Library>,
    #[serde(rename = "type")]
    pub version_type: Option<VersionType>,
}

pub const SUPERSEDES: &[(&'static str, &'static str)] =
    &[("org.ow2.asm:asm-all", "org.ow2.asm:asm")];

pub fn merge_version_detail(vanilla: VersionDetail, modded: VersionDetail) -> VersionDetail {
    let modded_library_overrides: Vec<String> = modded
        .libraries
        .iter()
        .map(|lib| library_key(&lib.name))
        .collect();
    let vanilla_libraries: Vec<Library> = vanilla
        .libraries
        .into_iter()
        .filter(|lib| {
            let key = library_key(&lib.name);
            !modded_library_overrides.contains(&library_key(&lib.name))
                && !SUPERSEDES
                    .into_iter()
                    .find(|(old, _)| *old == key)
                    .is_some_and(|(_, new)| modded_library_overrides.contains(&new.to_string()))
        })
        .collect();

    let arguments = if let Some(modded_arguments) = modded.arguments {
        if let Some(legacy_arguments) = &vanilla.minecraft_arguments {
            let legacy_arguments: Vec<Argument> = legacy_arguments
                .split_whitespace()
                .map(|s| Argument::Plain(s.to_string()))
                .collect();

            Some(Arguments {
                game: legacy_arguments
                    .into_iter()
                    .chain(modded_arguments.game)
                    .collect(),
                jvm: ["-Djava.library.path=${natives_directory}"]
                    .into_iter()
                    .map(|arg| Argument::Plain(arg.to_owned()))
                    .chain(modded_arguments.jvm)
                    .collect(),
                ..modded_arguments
            })
        } else if let Some(arguments) = vanilla.arguments {
            Some(Arguments {
                jvm: arguments
                    .jvm
                    .into_iter()
                    .chain(modded_arguments.jvm)
                    .collect(),
                game: arguments
                    .game
                    .into_iter()
                    .chain(modded_arguments.game)
                    .collect(),
                default_user_jvm: arguments.default_user_jvm,
            })
        } else {
            None
        }
    } else {
        None
    };

    let minecraft_arguments = modded.minecraft_arguments.or(vanilla.minecraft_arguments); // never merge these, modded replacements include vanilla args

    VersionDetail {
        libraries: vanilla_libraries
            .into_iter()
            .chain(modded.libraries)
            .collect(),
        arguments,
        minecraft_arguments,
        asset_index: vanilla.asset_index,
        assets: vanilla.assets,
        downloads: vanilla.downloads,
        id: modded.id.or(vanilla.id),
        inherits_from: modded.inherits_from,
        java_version: modded.java_version.or(vanilla.java_version),
        logging: modded.logging.or(vanilla.logging),
        main_class: modded.main_class.or(vanilla.main_class),
        version_type: vanilla.version_type,
        // modded-only features
        installer_libraries: modded.installer_libraries,
        installer: modded.installer,
    }
}

// asset index
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetObject {
    pub hash: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AssetIndex {
    pub objects: HashMap<String, AssetObject>,
    #[serde(default)]
    pub map_to_resources: bool,
    #[serde(rename = "virtual", default)]
    pub is_virtual: bool,
}

pub fn maven_to_path(name: &str) -> String {
    let (name, extension) = match name.rsplit_once('@') {
        Some((rest, ext)) => (rest, ext),
        None => (name, "jar"),
    };

    let mut split = name.split(':');

    if let Some(reverse_dns) = split.next().map(|dns| dns.replace('.', "/"))
        && let Some(name) = split.next()
        && let Some(version) = split.next()
    {
        match split.next() {
            Some(classifier) => {
                format!("{reverse_dns}/{name}/{version}/{name}-{version}-{classifier}.{extension}")
            }
            None => format!("{reverse_dns}/{name}/{version}/{name}-{version}.{extension}"),
        }
    } else {
        // pray
        name.replace(':', "/").replace('.', "/")
    }
}

fn library_key(coord: &str) -> String {
    coord
        .split(':')
        .enumerate()
        .filter(|&(i, _)| i != 2)
        .map(|(_, part)| part)
        .collect::<Vec<_>>()
        .join(":")
}

const ASSET_OBJECT_BASE_URL: &str = "https://resources.download.minecraft.net";
pub const MOJANG_AUTHLIB_NAME: &str = "com.mojang:authlib:";

pub async fn get_minecraft_entries(
    version_detail: VersionDetail,
    client: &reqwest::Client,
    prefer_ely_patch: bool,
    patched_authlib_versions: &Option<Vec<PatchedVersion>>,
    authlib_injector: &Option<AuthlibInjector>,
) -> Result<Vec<DownloadEntry>, Error> {
    let VersionDetail {
        libraries,
        downloads:
            Some(VersionDownloads {
                client: client_artifact,
                ..
            }),
        id: Some(id),
        asset_index: Some(asset_index_artifact),
        ..
    } = version_detail
    else {
        return Err(Error::Whatever(
            "version detail has no downloads/client download | asset_index".into(),
        ));
    };

    let os_key = if cfg!(target_os = "macos") {
        "osx"
    } else {
        std::env::consts::OS
    };

    let arch_bitness = usize::BITS.to_string();

    let mut authlib_version: Option<String> = None;
    let library_entries: Vec<DownloadEntry> = libraries
        .into_iter()
        .filter_map(|lib| {
            if let Some(rules) = lib.rules
                && !matches_rules(&rules)
            {
                return None;
            };

            if let Some(received_authlib_version) = lib
                .name
                .strip_prefix(MOJANG_AUTHLIB_NAME)
                .map(|r| r.to_string())
            {
                authlib_version = Some(received_authlib_version);
            }

            let Some(LibraryDownloads {
                artifact,
                classifiers,
            }) = lib.downloads
            else {
                return None;
            };

            let artifact_entry = artifact.map(|artifact| DownloadEntry::File {
                url: artifact.url,
                path: LIBRARIES_DIR.join(match artifact.path {
                    Some(path) => path,
                    None => maven_to_path(&lib.name),
                }),
                checksum: Some(Checksum::Sha1(artifact.sha1)),
                #[cfg(unix)]
                executable: false,
            });

            let natives_entry = if let Some(natives) = lib.natives
                && let Some(classifier_key) = natives
                    .get(os_key)
                    .map(|classifier_key| classifier_key.replace("${arch}", &arch_bitness))
                && let Some(classifier) =
                    classifiers.and_then(|mut classifiers| classifiers.remove(&classifier_key))
            {
                Some(DownloadEntry::File {
                    url: classifier.url,
                    path: LIBRARIES_DIR.join(match classifier.path {
                        Some(path) => path,
                        None => maven_to_path(&lib.name), // this is just a fallback that should never happen. if it does happen, the launch code does the exact same thing
                    }),
                    checksum: Some(Checksum::Sha1(classifier.sha1)),
                    #[cfg(unix)]
                    executable: false,
                })
            } else {
                None
            };

            let entries: Vec<DownloadEntry> = [artifact_entry, natives_entry]
                .into_iter()
                .flatten()
                .collect();

            Some(entries)
        })
        .flatten()
        .collect();

    let authlib_entry = if prefer_ely_patch {
        if let Some(version) = authlib_version
            && let Some(patched_authlib_versions) = patched_authlib_versions
            && patched_authlib_versions
                .iter()
                .any(|patch| patch.version == version)
        {
            Some(ely_patch::get_entry_for_authlib(
                &version,
                patched_authlib_versions,
            )?)
        } else if let Some(authlib_injector) = authlib_injector {
            Some(ely_patch::get_authlib_injector_entry(authlib_injector))
        } else {
            None
        }
    } else {
        None
    };

    let client_entry = DownloadEntry::File {
        url: client_artifact.url,
        path: VERSIONS_DIR.join(&id).join(format!("{id}.jar")),
        checksum: Some(Checksum::Sha1(client_artifact.sha1)),
        #[cfg(unix)]
        executable: false,
    };

    let asset_index_entry = DownloadEntry::File {
        url: asset_index_artifact.url.clone(),
        path: ASSETS_INDEX_DIR.join(format!("{}.json", asset_index_artifact.id)),
        checksum: Some(Checksum::Sha1(asset_index_artifact.sha1.clone())),
        #[cfg(unix)]
        executable: false,
    };

    let asset_index: AssetIndex = client
        .get(asset_index_artifact.url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let asset_entries: Vec<DownloadEntry> = asset_index
        .objects
        .into_values()
        .filter_map(|object| {
            let Some(hash_group) = object.hash.get(..2) else {
                return None;
            };

            Some(DownloadEntry::File {
                url: format!("{ASSET_OBJECT_BASE_URL}/{hash_group}/{}", object.hash),
                path: ASSETS_OBJECTS_DIR.join(hash_group).join(&object.hash),
                checksum: Some(Checksum::Sha1(object.hash)),
                #[cfg(unix)]
                executable: false,
            })
        })
        .collect();

    let mut entries = vec![asset_index_entry, client_entry];
    entries.extend(library_entries);
    entries.extend(asset_entries);

    if let Some(authlib_entry) = authlib_entry {
        entries.push(authlib_entry);
    }

    Ok(entries)
}

pub fn find_authlib_version(libraries: &[Library]) -> Option<String> {
    for lib in libraries.iter() {
        if let Some(version) = lib
            .name
            .strip_prefix(MOJANG_AUTHLIB_NAME)
            .map(|r| r.to_string())
        {
            return Some(version);
        }
    }

    None
}

#[derive(Deserialize, Debug, Clone)]
pub struct JavaRuntime {
    manifest: JavaRuntimeDownload,
    pub version: JavaRuntimeVersion,
}

#[derive(Deserialize)]
pub struct JavaRuntimeManifest {
    pub files: HashMap<String, JavaRuntimeFile>,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "lowercase")]
pub enum JavaRuntimeFile {
    File {
        downloads: JavaRuntimeDownloads,
        executable: bool,
    },
    Directory,
    Link {
        target: String,
    },
}

#[derive(Deserialize, Debug, Clone)]
pub struct JavaRuntimeDownloads {
    pub raw: JavaRuntimeDownload,
}

#[derive(Deserialize, Debug, Clone)]
pub struct JavaRuntimeDownload {
    pub sha1: String,
    pub url: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct JavaRuntimeVersion {
    pub name: String,
}

pub type JavaProducts = HashMap<String, HashMap<String, Vec<JavaRuntime>>>;

pub const JAVA_PRODUCT_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

pub const JAVA_RUNTIME: Option<&'static str> = match (
    std::env::consts::OS.as_bytes(),
    std::env::consts::ARCH.as_bytes(),
) {
    (b"linux", b"x86_64") => Some("linux"),
    (b"linux", b"x86") => Some("linux-i386"),
    (b"macos", b"x86_64") => Some("mac-os"),
    (b"macos", b"aarch64") => Some("mac-os-arm64"),
    (b"windows", b"x86_64") => Some("windows-x64"),
    (b"windows", b"x86") => Some("windows-x86"),
    _ => None,
};

pub async fn get_java_entries(
    component: String,
    java_products: Option<JavaProducts>,
    client: &reqwest::Client,
) -> Result<Vec<DownloadEntry>, Error> {
    let products = if let Some(java_products) = java_products {
        java_products
    } else {
        client
            .get(JAVA_PRODUCT_URL)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?
    };

    let Some(compatible_runtimes) = JAVA_RUNTIME.and_then(|platform| products.get(platform)) else {
        return Err(Error::Whatever(
            "no known mojang platform found for your system.".into(),
        ));
    };

    let Some(runtime) = compatible_runtimes.get(&component).and_then(|v| v.first()) else {
        return Err(Error::Whatever(format!(
            "runtime {component} isn't available from Mojang for your system."
        )));
    };

    let manifest: JavaRuntimeManifest = client
        .get(&runtime.manifest.url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let directory = JAVA_DIR.join(&component);

    Ok(manifest
        .files
        .into_iter()
        .filter_map(|(path, file)| match file {
            JavaRuntimeFile::Directory => None,
            JavaRuntimeFile::File {
                downloads,
                executable,
            } => Some(DownloadEntry::File {
                url: downloads.raw.url,
                path: directory.join(path),
                checksum: Some(Checksum::Sha1(downloads.raw.sha1)),
                #[cfg(unix)]
                executable,
            }),
            JavaRuntimeFile::Link { target } => {
                let link = directory.join(path);

                Some(DownloadEntry::Link {
                    original: target.into(),
                    link,
                })
            }
        })
        .collect())
}
