use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    process::ExitStatus,
};

use crate::download_streamer::{Batch, BatchLabel, Checksum, DownloadEntry};

#[derive(Debug, Clone)]
pub(crate) enum JavaAdvancedMsg {
    EnterPath(String),
    CheckPath,
    CheckResults {
        path: PathBuf,
        results: Result<ExitStatus, String>,
    },
}

#[derive(Debug, Clone)]
pub(crate) enum JavaMsg {
    MemChange(JavaRam),
    JavaChange(JavaInstall),
    Term(bool),
    OptimizedDefaults(bool),
    Checker(JavaAdvancedMsg),
}

#[derive(Debug, Clone, Copy)]
pub enum JavaRam {
    Min(u32),
    Max(u32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaInstall {
    pub home: PathBuf,
    pub java_bin: PathBuf,
    pub version: String,
    pub major: u32,
    pub vendor: String,
}

impl std::fmt::Display for JavaInstall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Java {} ({})", self.major, self.home.display())
    }
}

fn detect_vendor(stderr: &str) -> String {
    let runtime_line = stderr.lines().nth(1).unwrap_or("");

    let vendors = [
        ("Temurin", "Eclipse Temurin"),
        ("Corretto", "Amazon Corretto"),
        ("Zulu", "Azul Zulu"),
        ("GraalVM", "GraalVM"),
        ("Liberica", "BellSoft Liberica"),
        ("Microsoft", "Microsoft"),
        ("SapMachine", "SAP Machine"),
        ("Red_Hat", "Red Hat"),
        ("Red Hat", "Red Hat"),
        ("Semeru", "IBM Semeru"),
        ("Java(TM) SE Runtime", "Oracle"),
    ];

    for (keyword, name) in vendors {
        if runtime_line.contains(keyword) {
            return name.to_string();
        }
    }

    if runtime_line.contains("OpenJDK") {
        return "OpenJDK".to_string();
    }

    "Unknown".to_string()
}

pub fn detect_version(java_bin: &PathBuf) -> (String, u32, String) {
    let output = std::process::Command::new(java_bin)
        .arg("-version")
        .output();

    let stderr = match output {
        Ok(o) => String::from_utf8_lossy(&o.stderr).to_string(),
        Err(_) => return ("Unknown".to_string(), 0, "Unknown".to_string()),
    };

    // Java -version outputs to stderr, format is like:
    // openjdk version "17.0.2" 2022-01-18
    // or: java version "1.8.0_351"
    let version_str = stderr
        .lines()
        .next()
        .and_then(|line| line.split('"').nth(1))
        .unwrap_or("Unknown")
        .to_string();

    // Parse major version:
    // "1.8.0_351" → 8  (legacy format)
    // "17.0.2"    → 17 (modern format)
    let major = if version_str.starts_with("1.") {
        version_str
            .split('.')
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    } else {
        version_str
            .split('.')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    };

    let vendor = detect_vendor(&stderr);

    (version_str, major, vendor)
}

pub fn find_all_javas() -> Vec<JavaInstall> {
    let mut results = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for dir in candidate_dirs() {
        scan_dir(&dir, &mut results, &mut seen);
    }

    results
}

pub fn recommended_java(mc_ver: &str) -> u32 {
    if !mc_ver.starts_with("1.") {
        // HANDLE OLD EDGE CASES HERE
        let year = mc_ver.split('.').next().and_then(|s| s.parse::<u32>().ok());
        return match year {
            Some(26..) => 25,
            _ => 8, // ancient version
        };
    }
    let minor = mc_ver
        .split('.')
        .nth(1)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    match minor {
        ..=16 => 8,
        17..=20 => 17,
        21.. => 21,
    }
}

pub fn java_binary_name() -> &'static str {
    if cfg!(windows) { "javaw.exe" } else { "java" }
}

fn scan_dir(
    dir: &PathBuf,
    results: &mut Vec<JavaInstall>,
    seen: &mut std::collections::HashSet<PathBuf>,
) {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        // Check this directory and macOS-style Contents/Home subdirectory
        for candidate in [path.clone(), path.join("Contents/Home")] {
            let bin = candidate.join("bin").join(java_binary_name());
            if bin.exists() {
                let canonical = bin.canonicalize().unwrap_or(bin.clone());
                if seen.insert(canonical) {
                    let (version, major, vendor) = detect_version(&bin);
                    results.push(JavaInstall {
                        home: candidate,
                        java_bin: bin,
                        version,
                        major,
                        vendor,
                    });
                }
                break;
            }
        }
    }
}

fn candidate_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let home = dirs::home_dir();

    if let Some(data) = dirs::data_dir() {
        dirs.push(data.join("RustyLauncher/java"));
    }

    #[cfg(target_os = "linux")]
    {
        dirs.push(PathBuf::from("/usr/lib/jvm"));
        dirs.push(PathBuf::from("/usr/lib64/jvm"));
        dirs.push(PathBuf::from("/usr/local/java"));
        dirs.push(PathBuf::from("/opt/java"));
        dirs.push(PathBuf::from("/opt/jdk"));
        if let Some(ref h) = home {
            dirs.push(h.join(".sdkman/candidates/java"));
            dirs.push(h.join(".jdks"));
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(pf) = std::env::var("ProgramFiles") {
            dirs.push(PathBuf::from(&pf).join("Java"));
            dirs.push(PathBuf::from(&pf).join("Eclipse Adoptium"));
            dirs.push(PathBuf::from(&pf).join("Microsoft"));
            dirs.push(PathBuf::from(&pf).join("Zulu"));
            dirs.push(PathBuf::from(&pf).join("BellSoft"));
        }
        if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
            dirs.push(PathBuf::from(&pf86).join("Java"));
        }
        if let Some(ref h) = home {
            dirs.push(h.join(".jdks"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/Library/Java/JavaVirtualMachines"));
        if let Some(ref h) = home {
            dirs.push(h.join(".sdkman/candidates/java"));
            dirs.push(h.join(".jdks"));
            dirs.push(h.join("Library/Java/JavaVirtualMachines"));
        }
    }

    dirs
}

// No more adoptium. We need max compatibility so we're doing Mojang (pain)

#[derive(Deserialize)]
pub struct JavaRuntimeClass {
    pub manifest: JavaRuntimeManifest,
}

#[derive(Deserialize)]
pub struct JavaRuntimeManifest {
    pub url: String,
}

#[derive(Deserialize)]
pub struct JavaAssetIndex {
    pub files: HashMap<String, JavaFileEntry>,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
pub enum JavaFileEntry {
    #[serde(rename = "file")]
    File {
        downloads: JavaFileDownloads,
        executable: bool,
    },
    #[serde(rename = "directory")]
    Directory {},
    #[serde(rename = "link")]
    Link { target: String },
}

#[derive(Deserialize)]
pub struct JavaFileDownloads {
    pub raw: JavaFileDownload,
}

#[derive(Deserialize)]
pub struct JavaFileDownload {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

const MOJANG_JAVA_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

pub async fn make_java_plan(data_path: &Path, component_name: String) -> anyhow::Result<Batch> {
    let os_runtimes: HashMap<String, HashMap<String, Vec<JavaRuntimeClass>>> =
        reqwest::get(MOJANG_JAVA_URL)
            .await
            .context("failed to get java version manifest")?
            .error_for_status()
            .context("failed to get java version manifest")?
            .json()
            .await
            .context("failed to parse java version manifest into json")?;

    let platform_key = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("linux"),
        ("linux", "x86") => Some("linux-i386"),
        ("macos", "x86_64") => Some("mac-os"),
        ("macos", "aarch64") => Some("mac-os-arm64"),
        ("windows", "x86_64") => Some("windows-x64"),
        ("windows", "x86") => Some("windows-x86"),
        ("windows", "aarch64") => Some("windows-arm64"),
        _ => None,
    }
    .context("failed to find compatible Java with system, install any other java vendor")?;

    let runtime_value = os_runtimes
        .get(platform_key)
        .context("failed to find compatible Java with system inside of manifest, internal error")?;

    let component_value = runtime_value
        .get(&component_name)
        .and_then(|v| v.first())
        .context("no Java runtime available for this component")?;

    // fetch the version manifest
    let manifest: JavaAssetIndex = reqwest::get(&component_value.manifest.url)
        .await
        .context("failed to get version specific java manifest")?
        .error_for_status()
        .context("failed to get version specific java manifest")?
        .json()
        .await
        .context("failed to parse version specific java manifest")?;

    let java_dir = data_path.join("java").join(&component_name);

    let keep_prefixes = ["bin/", "lib/", "conf/", "release"];

    let entries: Vec<DownloadEntry> = manifest
        .files
        .iter()
        .filter(|(path, _)| keep_prefixes.iter().any(|p| path.starts_with(p)))
        .filter_map(|(path, entry)| match entry {
            JavaFileEntry::File {
                downloads,
                executable,
                ..
            } => Some(DownloadEntry {
                url: downloads.raw.url.clone(),
                path: java_dir.join(path),
                checksum: Some(Checksum::Sha1(downloads.raw.sha1.clone())),
                size: Some(downloads.raw.size),
                extract_to: None,
                executable: *executable,
            }),
            JavaFileEntry::Link { target } => {
                let link_path = java_dir.join(path);
                if let Some(parent) = link_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::remove_file(&link_path); // idempotent
                #[cfg(unix)]
                let _ = std::os::unix::fs::symlink(target, &link_path);
                None
            }
            _ => None,
        })
        .collect();

    Ok(Batch {
        label: BatchLabel::Java,
        entries,
        max_parallel: 32,
    })
}
