use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path};

use crate::{
    download_streamer::{Batch, BatchLabel, Checksum, DownloadEntry, DownloadPlan},
    jarva::make_java_plan,
};

// VM here stands for Version Manifest
// main version manifest...

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum VersionType {
    Release,
    Snapshot,
    OldAlpha,
    OldBeta,
}

impl std::fmt::Display for VersionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VersionType::Release => write!(f, "Release"),
            VersionType::Snapshot => write!(f, "Snapshot"),
            VersionType::OldAlpha => write!(f, "Alpha"),
            VersionType::OldBeta => write!(f, "Beta"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LatestVM {
    pub release: String,
    pub snapshot: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionVM {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: VersionType,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionManifest {
    pub latest: LatestVM,
    pub versions: Vec<VersionVM>,
}

// https://piston-meta.mojang.com/mc/game/version_manifest_v2.json
pub(crate) async fn fetch_version_manifest() -> anyhow::Result<VersionManifest> {
    Ok(
        reqwest::get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
            .await?
            .error_for_status()?
            .json()
            .await?,
    )
}

// Version specific manifest
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionRange {
    pub min: Option<String>,
    pub max: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct OsRule {
    pub name: Option<String>,
    pub arch: Option<String>,
    /// Regex pattern for OS version matching (e.g. "^10\\.5\\.\\d$")
    pub version: Option<String>,
    #[serde(rename = "versionRange")]
    pub version_range: Option<VersionRange>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RuleAction {
    Allow,
    Disallow,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Features {
    pub is_demo_user: Option<bool>,
    pub has_custom_resolution: Option<bool>,
    pub has_quick_plays_support: Option<bool>,
    pub is_quick_play_singleplayer: Option<bool>,
    pub is_quick_play_multiplayer: Option<bool>,
    pub is_quick_play_realms: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Rule {
    pub action: RuleAction,
    pub os: Option<OsRule>,
    pub features: Option<Features>,
}

// arguments

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub(crate) enum ArgumentValue {
    Single(String),
    Multiple(Vec<String>),
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub(crate) enum Argument {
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
pub(crate) struct Arguments {
    pub game: Vec<Argument>,
    #[serde(default)]
    pub jvm: Vec<Argument>,
    #[serde(rename = "default-user-jvm")]
    pub default_user_jvm: Option<Vec<Argument>>,
}

// Mojang download entries, not our engine...
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct MojangArtifact {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionDownloads {
    pub client: MojangArtifact,
    pub server: Option<MojangArtifact>,
}

// asset index
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssetIndex {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub total_size: Option<u64>,
    pub url: String,
}

// Java version
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JavaVersion {
    pub component: String, // tuff mojang name
    pub major_version: u32,
}

// Libraries, including pre-1.13 handling
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LibraryArtifact {
    pub path: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LibraryDownloads {
    pub artifact: Option<LibraryArtifact>,
    pub classifiers: Option<HashMap<String, LibraryArtifact>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct ExtractRules {
    pub exclude: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Library {
    pub downloads: Option<LibraryDownloads>,
    pub name: String,
    pub url: Option<String>,
    pub natives: Option<HashMap<String, String>>,
    pub extract: Option<ExtractRules>,
    pub rules: Option<Vec<Rule>>,
}

// logging
#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LoggingFile {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LoggingConfig {
    pub argument: String,
    pub file: LoggingFile,
    #[serde(rename = "type")]
    pub log_type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct Logging {
    pub client: Option<LoggingConfig>,
}

// Finally, the version detail...
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VersionDetail {
    pub arguments: Option<Arguments>,
    #[serde(rename = "minecraftArguments")]
    pub minecraft_arguments: Option<String>,
    pub asset_index: Option<AssetIndex>,
    pub assets: Option<String>,
    pub compliance_level: Option<u32>,
    pub downloads: Option<VersionDownloads>,
    pub id: String,
    #[serde(rename = "inheritsFrom")]
    pub inherits_from: Option<String>,
    pub java_version: Option<JavaVersion>,
    pub libraries: Vec<Library>,
    pub logging: Option<Logging>,
    pub main_class: Option<String>,
    pub minimum_launcher_version: Option<u32>,
    pub release_time: Option<String>,
    pub time: Option<String>,
    #[serde(rename = "type")]
    pub version_type: Option<VersionType>,
}

impl VersionDetail {
    // merge a forge/neoforge version manifest onto vanilla
    // fair warning, i dont really understand how this works
    pub fn merge_with_base(mut self, base: VersionDetail) -> VersionDetail {
        // deduplicate by group:artifact so loader libs take priority over vanilla
        let existing: std::collections::HashSet<String> = self
            .libraries
            .iter()
            .filter_map(|lib| {
                let mut parts = lib.name.splitn(3, ':');
                Some(format!("{}:{}", parts.next()?, parts.next()?))
            })
            .collect();
        self.libraries
            .extend(base.libraries.into_iter().filter(|lib| {
                let ga = lib
                    .name
                    .splitn(3, ':')
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(":");
                // always include base natives — legacy forge lists lwjgl without
                // download classifiers, which shadows vanilla's native entries
                lib.natives.is_some() || !existing.contains(&ga)
            }));

        if let Some(base_args) = base.arguments {
            if let Some(ref mut forge_args) = self.arguments {
                forge_args.game.extend(base_args.game);
                forge_args.jvm.extend(base_args.jvm);
            } else {
                self.arguments = Some(base_args);
            }
        }

        if self.minecraft_arguments.is_none() {
            self.minecraft_arguments = base.minecraft_arguments;
        }

        self.asset_index = self.asset_index.or(base.asset_index);
        self.assets = self.assets.or(base.assets);
        self.downloads = self.downloads.or(base.downloads);
        self.java_version = self.java_version.or(base.java_version);

        // fix logging (where forge/1.20.1 neoforge hijacks it)
        self.logging = match self.logging {
            Some(Logging { client: None }) => base.logging,
            Some(stuff) => Some(stuff),
            None => base.logging,
        };
        self.main_class = self.main_class.or(base.main_class);
        self.compliance_level = self.compliance_level.or(base.compliance_level);

        self
    }
}

// asset index
#[derive(Serialize, Deserialize, Debug, Clone)]

pub(crate) struct AssetObject {
    pub hash: String,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct AssetManifest {
    pub objects: HashMap<String, AssetObject>,
    #[serde(default)]
    pub map_to_resources: bool,
    #[serde(rename = "virtual", default)]
    pub is_virtual: bool,
}

// Here comes the FUNCTIONS!

// "org.lwjgl:lwjgl:2.9.0" -> "org/lwjgl/lwjgl/2.9.0/lwjgl-2.9.0.jar"
// "net.neoforged.installertools:installertools:2.1.2@jar" ->
//   "net/neoforged/installertools/installertools/2.1.2/installertools-2.1.2.jar"
pub(crate) fn maven_to_path(name: &str) -> String {
    let (name, extension) = match name.rsplit_once('@') {
        Some((rest, ext)) => (rest, ext),
        None => (name, "jar"),
    };
    let parts: Vec<&str> = name.splitn(4, ':').collect();
    let (group, artifact, version) = (parts[0], parts[1], parts[2]);
    let classifier = parts.get(3).copied().unwrap_or("");
    if classifier.is_empty() {
        format!(
            "{}/{artifact}/{version}/{artifact}-{version}.{extension}",
            group.replace('.', "/")
        )
    } else {
        format!(
            "{}/{artifact}/{version}/{artifact}-{version}-{classifier}.{extension}",
            group.replace('.', "/")
        )
    }
}

pub(crate) async fn build_download_plan(
    version_url: &str,
    data_path: &Path,
    game_version: &str,
    available_majors: Vec<u32>,
) -> anyhow::Result<(DownloadPlan, VersionDetail)> {
    let detail: VersionDetail = reqwest::get(version_url)
        .await
        .context("Failed to GET version manifest")?
        .error_for_status()
        .context("Failed to GET version manifest")?
        .json()
        .await
        .context("Failed to parse JSON from version manifest")?;

    let native_os_key = if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "osx"
    };
    let arch_bits = if cfg!(target_pointer_width = "64") {
        "64"
    } else {
        "32"
    };

    let lib_entries: Vec<DownloadEntry> = detail
        .libraries
        .iter()
        .flat_map(|lib| {
            let mut entries = Vec::new();

            // Main artifact
            if let Some(art) = lib.downloads.as_ref().and_then(|d| d.artifact.as_ref()) {
                entries.push(DownloadEntry {
                    url: art.url.clone(),
                    path: data_path.join("libraries").join(&art.path),
                    checksum: Some(Checksum::Sha1(art.sha1.clone())),
                    size: Some(art.size),
                    extract_to: None,
                    executable: false,
                });
            } else if lib.natives.is_none() {
                // maven fallback
                let path = maven_to_path(&lib.name);
                let base = lib
                    .url
                    .as_deref()
                    .unwrap_or("https://libraries.minecraft.net/");
                entries.push(DownloadEntry {
                    url: format!("{base}{path}"),
                    path: data_path.join("libraries").join(&path),
                    checksum: None,
                    size: None,
                    extract_to: None,
                    executable: false,
                });
            }

            // Native classifier for current OS
            if let Some(natives) = &lib.natives
                && let Some(classifier_key) = natives.get(native_os_key)
            {
                let classifier_key = classifier_key.replace("${arch}", arch_bits);

                if let Some(art) = lib
                    .downloads
                    .as_ref()
                    .and_then(|d| d.classifiers.as_ref())
                    .and_then(|c| c.get(&classifier_key))
                {
                    entries.push(DownloadEntry {
                        url: art.url.clone(),
                        path: data_path.join("libraries").join(&art.path),
                        checksum: Some(Checksum::Sha1(art.sha1.clone())),
                        size: Some(art.size),
                        extract_to: None,
                        executable: false,
                    });
                }
            }

            entries
        })
        .collect();

    let version_folder = data_path.join("versions").join(game_version);

    let client = &detail
        .downloads
        .as_ref()
        .context("version has no downloads")?
        .client;
    let client_entry = DownloadEntry {
        url: client.url.clone(),
        path: version_folder.join(format!("{game_version}.jar")),
        checksum: Some(Checksum::Sha1(client.sha1.clone())),
        size: Some(client.size),
        extract_to: None,
        executable: false,
    };

    let ai = detail
        .asset_index
        .as_ref()
        .context("version has no asset index")?;
    let asset_index_entry = DownloadEntry {
        url: ai.url.clone(),
        path: data_path.join(format!("assets/indexes/{}.json", ai.id)),
        checksum: Some(Checksum::Sha1(ai.sha1.clone())),
        size: Some(ai.size),
        extract_to: None,
        executable: false,
    };

    let manifest: AssetManifest = reqwest::get(&ai.url)
        .await
        .context("Failed to GET asset manifest")?
        .error_for_status()
        .context("Failed to GET asset manifest")?
        .json()
        .await
        .context("Failed to parse JSON from asset manifest")?;

    let mut asset_entries: Vec<DownloadEntry> = manifest
        .objects
        .values()
        .map(|obj| {
            let prefix = &obj.hash[..2];
            DownloadEntry {
                url: format!(
                    "https://resources.download.minecraft.net/{prefix}/{}",
                    obj.hash
                ),
                path: data_path.join(format!("assets/objects/{prefix}/{}", obj.hash)),
                checksum: Some(Checksum::Sha1(obj.hash.clone())),
                size: Some(obj.size),
                extract_to: None,
                executable: false,
            }
        })
        .collect();
    asset_entries.insert(0, asset_index_entry);

    let (java_major, java_component) = detail
        .java_version
        .as_ref()
        .map(|j| (j.major_version, j.component.clone()))
        .unwrap_or((8, "jre-legacy".into()));

    let mut batches = vec![Batch {
        label: BatchLabel::Libraries,
        entries: lib_entries,
        max_parallel: 16,
    }];

    if let Some(ref logging) = detail.logging
        && let Some(ref client) = logging.client
    {
        batches.push(Batch {
            label: BatchLabel::Libraries,
            entries: vec![DownloadEntry {
                url: client.file.url.clone(),
                checksum: Some(Checksum::Sha1(client.file.sha1.clone())),
                size: Some(client.file.size),
                path: data_path.join("log4j_config").join(&client.file.id),
                executable: false,
                extract_to: None,
            }],
            max_parallel: 1,
        })
    }

    if !available_majors.contains(&java_major) {
        batches.push(make_java_plan(data_path, java_component).await?);
    }

    batches.push(Batch {
        label: BatchLabel::Client,
        entries: vec![client_entry],
        max_parallel: 1,
    });

    batches.push(Batch {
        label: BatchLabel::Assets,
        entries: asset_entries,
        max_parallel: 64,
    });

    let plan = DownloadPlan { batches };

    Ok((plan, detail))
}
