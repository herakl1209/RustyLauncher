use iced::futures::SinkExt;
use iced::stream::try_channel;
use iced::{Task, futures};
use iced_toaster::{info_toast, success_toast};
use std::io::Read;
use std::path::PathBuf;
use std::{collections::HashMap, path::Path};

use anyhow::Context;
use serde::Deserialize;

use crate::download_streamer::{Batch, BatchLabel, Checksum, DownloadEntry};
use crate::jarva::JavaInstall;
use crate::moyang::{self, MojangArtifact, VersionDetail};
use crate::{App, Message, fl};

pub async fn fetch_version(game_version: &str, loader_version: &str) -> anyhow::Result<Vec<u8>> {
    let modern = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{game_version}-{loader_version}/forge-{game_version}-{loader_version}-installer.jar"
    );
    let modern_with_suffix = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{game_version}-{loader_version}-{game_version}/forge-{game_version}-{loader_version}-{game_version}-installer.jar"
    );
    let legacy = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{game_version}-{loader_version}/forge-{game_version}-{loader_version}-universal.zip"
    );

    // send a little request to check if it exists, as version format changed sometimes
    let client = reqwest::Client::new();
    let response = client.head(&modern).send().await?;

    let url = if response.status().is_success() {
        modern
    } else if client
        .head(&modern_with_suffix)
        .send()
        .await?
        .status()
        .is_success()
    {
        modern_with_suffix
    } else {
        legacy
    };

    let real_req = client
        .get(url)
        .send()
        .await
        .context("failed to GET installer")?
        .error_for_status()
        .context("failed to GET installer")?
        .bytes()
        .await
        .context("failed to turn installer into bytes")?
        .to_vec();

    Ok(real_req)
}

const MAVEN_URL: &str =
    "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";

pub async fn get_versions() -> anyhow::Result<HashMap<String, Vec<String>>> {
    let maven_tree_str = reqwest::get(MAVEN_URL)
        .await
        .context("failed to get metadata tree")?
        .error_for_status()
        .context("failed to get metadata tree")?
        .text()
        .await
        .context("failed to turn metadata tree into string")?;

    let mut map: HashMap<String, Vec<String>> = HashMap::new();

    let tree = roxmltree::Document::parse(&maven_tree_str)
        .context("failed to turn metadata string into tree")?;

    for node in tree
        .descendants()
        .filter(|n| n.tag_name().name() == "version")
    {
        if let Some(text) = node.text() {
            if let Some((mc_ver, loader_ver)) = text.split_once('-') {
                let loader_ver = loader_ver
                    .strip_suffix(&format!("-{mc_ver}"))
                    .unwrap_or(loader_ver);
                map.entry(mc_ver.to_owned())
                    .or_default()
                    .push(loader_ver.to_owned())
            }
        }
    }

    Ok(map)
}

// const FORGE_VERSION_URL: &str =
//     "https://files.minecraftforge.net/net/minecraftforge/forge/maven-metadata.json";

// pub async fn get_versions() -> anyhow::Result<HashMap<String, Vec<String>>> {
//     Ok(reqwest::get(FORGE_VERSION_URL)
//         .await?
//         .error_for_status()?
//         .json()
//         .await?)
// }

// pub async fn fetch_version(version: &str) -> anyhow::Result<Vec<u8>> {
//     Ok(reqwest::get(format!("https://maven.minecraftforge.net/net/minecraftforge/forge/{version}/forge-{version}-installer.jar")).await?.error_for_status()?.bytes().await?.to_vec())
// }

// REAL FORGE PATCHING
#[derive(Deserialize)]
pub struct ModernInstallProfile {
    pub version: String,
    pub data: HashMap<String, InstallDataItem>,
    pub processors: Vec<Processor>,
    pub libraries: Vec<Library>,
}

#[derive(Deserialize)]
pub struct InstallDataItem {
    pub client: String,
}

#[derive(Deserialize)]
pub struct Processor {
    #[serde(default)]
    pub sides: Vec<String>,
    pub jar: String,
    #[serde(default)]
    pub classpath: Vec<String>,
    pub args: Vec<String>,
}

#[derive(Deserialize)]
pub struct Library {
    pub name: String,
    pub downloads: LibraryDownloads,
}

#[derive(Deserialize)]
pub struct LibraryDownloads {
    pub artifact: MojangArtifact,
}

// LEGACY
#[derive(Deserialize)]
pub struct LegacyInstallProfile {
    pub install: LegacyInstall,
    #[serde(rename = "versionInfo")]
    pub version_info: VersionDetail,
}

#[derive(Deserialize)]
pub struct LegacyInstall {
    pub path: String,
    #[serde(rename = "filePath")]
    pub file_path: String,
}

pub enum InstallProfile {
    Modern(ModernInstallProfile),
    Legacy(LegacyInstallProfile),
}

pub fn read_install_profile(installer_path: &Path) -> anyhow::Result<InstallProfile> {
    let file = std::fs::File::open(installer_path).context("failed to open installer path")?;
    let mut zip = zip::ZipArchive::new(file).context("failed to open zip archive installer")?;

    let mut entry = zip
        .by_name("install_profile.json")
        .context("install_profile.json not found in installer JAR")?;

    let mut raw = String::new();
    entry.read_to_string(&mut raw)?;

    let value: serde_json::Value =
        serde_json::from_str(&raw).context("failed to parse install_profile.json")?;

    if value.get("processors").is_some() {
        let profile: ModernInstallProfile = serde_json::from_value(value)?;
        Ok(InstallProfile::Modern(profile))
    } else {
        let profile: LegacyInstallProfile = serde_json::from_value(value)?;
        Ok(InstallProfile::Legacy(profile))
    }
}

const LEGACY_FIX_URL: &str = "https://maven.minecraftforge.net/net/minecraftforge/lex/legacyjavafixer/1.0/legacyjavafixer-1.0.jar";

pub async fn install_legacy(
    profile: &LegacyInstallProfile,
    installer_path: &Path,
    data_path: &Path,
    inst_mod_path: &Path,
    mc_ver: &str,
    loader_ver: &str,
) -> anyhow::Result<String> {
    let file = std::fs::File::open(installer_path).context("failed to open installer path")?;
    let mut zip = zip::ZipArchive::new(file).context("failed to open zip archive installer")?;

    // get the legacy fixer quick
    std::fs::create_dir_all(inst_mod_path).context("failed to create instance mod directory")?;

    if mc_ver.starts_with("1.7") || mc_ver.starts_with("1.6") {
        let legacy_bytes = reqwest::get(LEGACY_FIX_URL)
            .await
            .context("failed to get legacy java fixer")?
            .error_for_status()
            .context("failed to get legacy java fixer")?
            .bytes()
            .await
            .context("failed to get legacy java fixer bytes")?;

        std::fs::write(
            inst_mod_path.join("legacy-java-fixer-1.0.jar"),
            legacy_bytes,
        )
        .context("failed to write legacy java fixer")?;
    }

    let target = format!("{mc_ver}-forge-{loader_ver}");

    let version_folder = data_path.join("versions").join(&target);
    std::fs::create_dir_all(&version_folder).context("failed to create version folder")?;

    std::fs::write(
        version_folder.join(format!("{}.json", &target)),
        serde_json::to_string_pretty(&profile.version_info)
            .context("failed to turn version info into pretty string")?,
    )
    .context("failed to write version detail json")?;

    let mut entry = zip
        .by_name(&profile.install.file_path)
        .context("universal JAR not found in installer")?;

    let lib_path = data_path
        .join("libraries")
        .join(moyang::maven_to_path(&profile.install.path));

    std::fs::create_dir_all(lib_path.parent().unwrap())?;

    let mut buf = Vec::new();
    std::io::Read::read_to_end(&mut entry, &mut buf)?;
    std::fs::write(&lib_path, buf)?;

    Ok(target)
}

pub fn extract_from_installer(
    installer_path: &Path,
    data_path: &Path,
    prefix: &str,
) -> anyhow::Result<()> {
    let file = std::fs::File::open(installer_path).context("failed to open installer path")?;
    let mut zip = zip::ZipArchive::new(file).context("failed to open zip archive installer")?;

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;

        if entry.name() == "version.json" {
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut buf)?;
            let version_folder = data_path.join("versions").join(&prefix);
            std::fs::create_dir_all(&version_folder).context("failed to create version folder")?;
            std::fs::write(version_folder.join(format!("{}.json", &prefix)), buf)
                .context("failed to write version detail")?;
            continue;
        }

        if let Some(rel) = entry.name().strip_prefix("maven/") {
            if rel.is_empty() || entry.is_dir() {
                continue;
            }
            let dest = data_path.join("libraries").join(rel);
            std::fs::create_dir_all(dest.parent().unwrap())?;
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut entry, &mut buf)?;
            std::fs::write(dest, buf).context("failed to write library")?;
        }
    }

    Ok(())
}

pub fn version_libraries_to_batch(version_id: &str, data_path: &Path) -> anyhow::Result<Batch> {
    let version_json_path = data_path
        .join("versions")
        .join(version_id)
        .join(format!("{version_id}.json"));
    let raw = std::fs::read_to_string(&version_json_path)
        .context(format!("failed to read {}", version_json_path.display()))?;
    let detail: moyang::VersionDetail =
        serde_json::from_str(&raw).context("failed to parse forge/neoforge version JSON")?;

    let entries: Vec<DownloadEntry> = detail
        .libraries
        .iter()
        .filter_map(|lib| {
            if let Some(art) = lib
                .downloads
                .as_ref()
                .and_then(|d| d.artifact.as_ref())
                .filter(|a| !a.url.is_empty())
            {
                Some(DownloadEntry {
                    url: art.url.clone(),
                    path: data_path.join("libraries").join(&art.path),
                    checksum: Some(Checksum::Sha1(art.sha1.clone())),
                    size: Some(art.size),
                    executable: false,
                })
            } else if lib.natives.is_none() {
                let path = moyang::maven_to_path(&lib.name);
                let base = lib
                    .url
                    .as_deref()
                    .unwrap_or("https://libraries.minecraft.net/");
                Some(DownloadEntry {
                    url: format!("{base}{path}"),
                    path: data_path.join("libraries").join(&path),
                    checksum: None,
                    size: None,
                    executable: false,
                })
            } else {
                None
            }
        })
        .collect();

    Ok(Batch {
        label: BatchLabel::Libraries,
        entries,
        max_parallel: 16,
    })
}

pub fn profile_libraries_to_batch(libs: &[Library], data_path: &Path) -> Batch {
    Batch {
        label: BatchLabel::Libraries,
        entries: libs
            .iter()
            .filter(|lib| !lib.downloads.artifact.url.is_empty())
            .map(|lib| {
                // i have no idea why neoforge still depends on a 2005 dep
                let url = if lib.downloads.artifact.url
                    != "https://maven.neoforged.net/releases/trove/trove/1.0.2/trove-1.0.2.jar"
                {
                    lib.downloads.artifact.url.clone()
                } else {
                    "https://repo1.maven.org/maven2/trove/trove/1.0.2/trove-1.0.2.jar".to_string()
                };

                DownloadEntry {
                    url: url,
                    path: data_path
                        .join("libraries")
                        .join(moyang::maven_to_path(&lib.name)),
                    checksum: Some(Checksum::Sha1(lib.downloads.artifact.sha1.clone())),
                    size: Some(lib.downloads.artifact.size),
                    executable: false,
                }
            })
            .collect(),
        max_parallel: 8,
    }
}

fn resolve_arg(
    arg: &str,
    profile: &ModernInstallProfile,
    installer_path: &Path,
    data_path: &Path,
    mc_version: &str,
) -> anyhow::Result<String> {
    if let Some(coord) = arg.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        return Ok(data_path
            .join("libraries")
            .join(moyang::maven_to_path(coord))
            .to_string_lossy()
            .into_owned());
    }

    // /path entries are paths inside the installer JAR — extract to temp
    if arg.starts_with('/') {
        let entry_name = &arg[1..]; // strip leading /
        let file = std::fs::File::open(installer_path)
            .context("failed to open installer for data extraction")?;
        let mut zip = zip::ZipArchive::new(file)?;
        let mut entry = zip
            .by_name(entry_name)
            .context(format!("installer entry {entry_name} not found"))?;
        let dest = std::env::temp_dir().join(entry_name.replace('/', "_"));
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut entry, &mut buf)?;
        std::fs::write(&dest, buf)?;
        return Ok(dest.to_string_lossy().into_owned());
    }

    if let Some(var) = arg.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        return Ok(match var {
            "ROOT" => data_path.to_string_lossy().into_owned(),
            "INSTALLER" => installer_path.to_string_lossy().into_owned(),
            "LIBRARIES_DIR" => data_path.join("libraries").to_string_lossy().into_owned(),
            "MINECRAFT_JAR" => data_path
                .join("versions")
                .join(mc_version)
                .join(format!("{mc_version}.jar"))
                .to_string_lossy()
                .into_owned(),
            "MINECRAFT_VERSION" => mc_version.to_owned(),
            "SIDE" => "client".to_owned(),
            other => {
                if let Some(entry) = profile.data.get(other) {
                    resolve_arg(
                        &entry.client,
                        profile,
                        installer_path,
                        data_path,
                        mc_version,
                    )?
                } else {
                    arg.to_owned()
                }
            }
        });
    }

    Ok(arg.to_owned())
}

pub fn run_processors(
    profile: ModernInstallProfile,
    installer_path: PathBuf,
    data_path: PathBuf,
    java: JavaInstall,
    mc_version: String,
) -> Task<Message> {
    Task::stream(try_channel::<InstallEvent, anyhow::Error>(
        1,
        |mut sender: futures::channel::mpsc::Sender<InstallEvent>| async move {
            let total = profile
                .processors
                .iter()
                .filter(|p| p.sides.is_empty() || p.sides.contains(&"client".to_string()))
                .count();

            for (step, processor) in profile
                .processors
                .iter()
                .filter(|p| p.sides.is_empty() || p.sides.contains(&"client".to_string()))
                .enumerate()
            {
                let jar_path = data_path
                    .join("libraries")
                    .join(moyang::maven_to_path(&processor.jar));

                let main_class = {
                    let file = std::fs::File::open(&jar_path).context(format!(
                        "failed to open processor JAR: {}",
                        jar_path.display()
                    ))?;
                    let mut zip = zip::ZipArchive::new(file)?;
                    let mut manifest = zip.by_name("META-INF/MANIFEST.MF")?;
                    let mut raw = String::new();
                    manifest.read_to_string(&mut raw)?;
                    raw.lines()
                        .find(|l| l.starts_with("Main-Class:"))
                        .and_then(|l| l.strip_prefix("Main-Class:"))
                        .map(|s| s.trim().to_string())
                        .context("no Main-Class in processor JAR manifest")?
                };

                let classpath = std::iter::once(processor.jar.as_str())
                    .chain(processor.classpath.iter().map(|s| s.as_str()))
                    .map(|coord| {
                        data_path
                            .join("libraries")
                            .join(moyang::maven_to_path(coord))
                            .to_string_lossy()
                            .into_owned()
                    })
                    .collect::<Vec<_>>()
                    .join(if cfg!(windows) { ";" } else { ":" });

                let args: Vec<String> = processor
                    .args
                    .iter()
                    .map(|a| resolve_arg(a, &profile, &installer_path, &data_path, &mc_version))
                    .collect::<anyhow::Result<Vec<_>>>()?;

                let output = tokio::process::Command::new(&java.java_bin)
                    .arg("-cp")
                    .arg(&classpath)
                    .arg(&main_class)
                    .args(&args)
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .spawn()
                    .context(format!("failed to spawn java at {:?}", &java.java_bin))?
                    .wait_with_output()
                    .await?;

                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    anyhow::bail!(
                        "processor {} failed with code {}: {}",
                        processor.jar,
                        output.status.code().unwrap_or(-1),
                        stderr
                    );
                }

                sender
                    .send(InstallEvent::Progress {
                        step: step + 1,
                        total,
                    })
                    .await
                    .ok();
            }

            std::fs::remove_file(&installer_path)?;
            sender.send(InstallEvent::Done).await.ok();
            Ok(())
        },
    ))
    .map(|event| match event {
        Ok(msg) => Message::ForgeInstall(msg),
        Err(e) => {
            spdlog::error!("failed to apply forge patches: {:?}", e);
            Message::ForgeInstall(InstallEvent::Error(format!("{e:#}")))
        }
    })
}

#[derive(Debug, Clone)]
pub(crate) enum InstallEvent {
    Progress { step: usize, total: usize },
    Done,
    Error(String),
    ErrorClose,
    Cancel,
}

#[derive(Default)]
pub(crate) struct ForgeInstallProgress {
    pub open: bool,
    pub title: String,
    pub step: usize,
    pub total: usize,
    pub cancel: Option<iced::task::Handle>,
}

#[derive(Default)]
pub(crate) struct ForgeErrors {
    pub open: bool,
    pub title: String,
    pub error: String,
}

impl App {
    pub(crate) fn handle_forge_install(&mut self, msg: InstallEvent) -> Task<Message> {
        match msg {
            InstallEvent::Progress { step, total } => {
                self.forge_popup.step = step;
                self.forge_popup.total = total;
            }
            InstallEvent::Done => {
                self.toaster.push(success_toast!(fl!(
                    "forge-complete",
                    name = self.forge_popup.title.as_str()
                )));

                self.forge_popup = ForgeInstallProgress::default();
                spdlog::info!("FORGE PATCHES APPLIED SUCCESFULLY! YAY!!") // suffering over
            }
            InstallEvent::Error(e) => {
                spdlog::error!("Suffering. Failed to apply forge patches: {:?}", e); // suffering back
                self.forge_error_popup.error = e;
                self.forge_error_popup.title = self.forge_popup.title.clone();
                self.forge_popup = ForgeInstallProgress::default();
                self.forge_error_popup.open = true;
            }
            InstallEvent::ErrorClose => {
                self.forge_error_popup = ForgeErrors::default();
            }
            InstallEvent::Cancel => {
                let Some(handle) = self.forge_popup.cancel.take() else {
                    spdlog::warn!("tried to cancel Forge while there was no handle");
                    return Task::none();
                };

                if handle.is_aborted() {
                    spdlog::warn!(
                        "tried to cancel Forge while the handle was already aborted? wat"
                    );
                    self.forge_popup = ForgeInstallProgress::default();
                    return Task::none();
                }

                handle.abort();
                self.toaster.push(info_toast!(fl!(
                    "forge-cancel",
                    name = self.forge_popup.title.as_str()
                )));
                self.forge_popup = ForgeInstallProgress::default();
            }
        }
        Task::none()
    }
}
