use crate::{JAVA_DIR, error::Error};
use fs_err as fs;
use iced::time;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

const PROCESS_TIMEOUT: time::Duration = time::Duration::from_secs(5);

const RELEASE_FILE_VERSION: &str = "JAVA_VERSION";

#[cfg(target_os = "windows")]
pub const BIN_FILE: &str = "javaw.exe";

#[cfg(not(target_os = "windows"))]
pub const BIN_FILE: &str = "java";

#[derive(Debug, Clone)]
pub struct Install {
    pub major: u16,
    pub version: String,
    pub home: PathBuf,
    pub bin: PathBuf,
}

fn major_from_version(version: &str) -> Option<u16> {
    if version.starts_with("1.") {
        version.split('.').nth(1).and_then(|s| s.parse().ok())
    } else {
        version
            .split_once('.')
            .map(|(major, _)| major.parse().ok())
            .unwrap_or_else(|| version.parse().ok())
    }
}

pub async fn scan_java_installation(home: PathBuf) -> Result<Install, Error> {
    #[cfg(target_os = "macos")]
    let home = home.join("jre.bundle").join("Contents").join("Home");

    use fs_err::tokio as fs;

    let Some(bin) = [
        home.join("bin").join(BIN_FILE),
        home.join("jre").join("bin").join(BIN_FILE),
    ]
    .into_iter()
    .find(|p| p.exists()) else {
        return Err(Error::Whatever(
            "executable not found (searched bin and jre/bin)".into(),
        ));
    };

    let release_path = home.join("release");

    if release_path.exists() {
        let release_str = fs::read_to_string(&release_path).await?;
        let mut release_info: HashMap<String, String> = release_str
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(k, v)| {
                (
                    k.trim().to_string(),
                    v.trim().chars().filter(|c| *c != '"').collect::<String>(),
                )
            })
            .collect();

        let Some(version) = release_info.remove(RELEASE_FILE_VERSION) else {
            return Err(Error::Whatever(format!(
                "missing key in release file: {RELEASE_FILE_VERSION}"
            )));
        };

        let major = match major_from_version(&version) {
            Some(major) => major,
            None => return Err(Error::Whatever("failed to get major from version".into())),
        };

        return Ok(Install {
            major,
            version,
            bin,
            home,
        });
    }

    let mut cmd = tokio::process::Command::new(&bin);
    cmd.kill_on_drop(true).arg("-version");

    let output = match tokio::time::timeout(PROCESS_TIMEOUT, cmd.output()).await {
        Ok(output) => output,
        Err(_) => {
            return Err(Error::Whatever(format!(
                "java -version process timed out, timeout: {:?}",
                PROCESS_TIMEOUT,
            )));
        }
    }?;

    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    let Some(version) = stderr.split('"').nth(1) else {
        return Err(Error::Whatever("failed to get version from output".into()));
    };

    let major = match major_from_version(&version) {
        Some(major) => major,
        None => {
            return Err(Error::Whatever("failed to get major from version".into()));
        }
    };

    Ok(Install {
        major,
        version: version.to_owned(),
        home,
        bin,
    })
}

fn scan_directory(dir: &Path) -> Vec<PathBuf> {
    if !dir.exists() || !dir.is_dir() {
        return Vec::new();
    };

    let entries = fs::read_dir(&dir);

    match entries {
        Ok(entries) => entries
            .filter_map(|entry| match entry {
                Ok(entry) => {
                    let path = entry.path();

                    if path.is_dir() {
                        path.canonicalize().ok()
                    } else {
                        None
                    }
                }
                Err(e) => {
                    log::warn!(
                        "failed to read java directory entry. dir: {:?}, err: {:?}",
                        dir,
                        e
                    );
                    None
                }
            })
            .collect(),
        Err(e) => {
            log::error!(
                "failed to scan java directory: error {:?}, dir: {:?}",
                e,
                dir
            );
            Vec::new()
        }
    }
}

#[cfg(target_os = "linux")]
fn platform_candidates() -> Vec<&'static str> {
    [
        "/usr/java",
        "/usr/lib/jvm",
        "/usr/lib64/jvm",
        "/usr/lib32/jvm",
        "/opt/jdk",
        "/opt/jdks",
        "/app/jdks",
    ]
    .into()
}

#[cfg(target_os = "macos")]
fn platform_candidates() -> Vec<&'static str> {
    ["/Library/Java/JavaVirtualMachines"].into()
}

#[cfg(target_os = "windows")]
fn platform_candidates() -> Vec<String> {
    enum Subkey<'a> {
        Direct(&'a str),
        RecursiveSkip { base: &'a str, reach: &'a str },
    }

    fn scan_registry_key<'a>(subkey: Subkey<'a>, value: &'a str) -> Vec<String> {
        let mut values = Vec::new();

        for key in [winreg::HKCU, winreg::HKLM].into_iter() {
            let Ok(opened_subkey) = key.open_subkey(match subkey {
                Subkey::Direct(v) => v,
                Subkey::RecursiveSkip { base, .. } => base,
            }) else {
                continue;
            };

            match subkey {
                Subkey::Direct(_) => {
                    if let Ok(value) = opened_subkey.get_value(value) {
                        values.push(value);
                    }
                }
                Subkey::RecursiveSkip { reach, .. } => {
                    for available_subkey in opened_subkey.enum_keys().filter_map(|k| k.ok()) {
                        let Ok(available_subkey) = opened_subkey.open_subkey(available_subkey)
                        else {
                            continue;
                        };

                        if let Ok(reach_subkey) = available_subkey.open_subkey(reach)
                            && let Ok(value) = reach_subkey.get_value(value)
                        {
                            values.push(value);
                        }
                    }
                }
            }
        }

        values
    }

    [
        // Oracle
        scan_registry_key(
            Subkey::Direct("SOFTWARE\\JavaSoft\\Java Runtime Environment"),
            "JavaHome",
        ),
        scan_registry_key(
            Subkey::Direct("SOFTWARE\\JavaSoft\\Java Development Kit"),
            "JavaHome",
        ),
        // Oracle (Java 9+)
        scan_registry_key(Subkey::Direct("SOFTWARE\\JavaSoft\\JRE"), "JavaHome"),
        scan_registry_key(Subkey::Direct("SOFTWARE\\JavaSoft\\JDK"), "JavaHome"),
        // Adoptium
        scan_registry_key(
            Subkey::RecursiveSkip {
                base: "SOFTWARE\\AdoptOpenJDK\\JRE",
                reach: "hotspot\\MSI",
            },
            "Path",
        ),
        scan_registry_key(
            Subkey::RecursiveSkip {
                base: "SOFTWARE\\AdoptOpenJDK\\JDK",
                reach: "hotspot\\MSI",
            },
            "Path",
        ),
        scan_registry_key(
            Subkey::RecursiveSkip {
                base: "SOFTWARE\\Eclipse Foundation\\JDK",
                reach: "hotspot\\MSI",
            },
            "Path",
        ),
        scan_registry_key(
            Subkey::RecursiveSkip {
                base: "SOFTWARE\\Eclipse Adoptium\\JRE",
                reach: "hotspot\\MSI",
            },
            "Path",
        ),
        scan_registry_key(
            Subkey::RecursiveSkip {
                base: "SOFTWARE\\Eclipse Adoptium\\JDK",
                reach: "hotspot\\MSI",
            },
            "Path",
        ),
        // IBM Semeru
        scan_registry_key(
            Subkey::RecursiveSkip {
                base: "SOFTWARE\\Semeru\\JRE",
                reach: "openj9\\MSI",
            },
            "Path",
        ),
        scan_registry_key(
            Subkey::RecursiveSkip {
                base: "SOFTWARE\\Semeru\\JDK",
                reach: "openj9\\MSI",
            },
            "Path",
        ),
        // Microsoft
        scan_registry_key(
            Subkey::RecursiveSkip {
                base: "SOFTWARE\\Microsoft\\JDK",
                reach: "hotspot\\MSI",
            },
            "Path",
        ),
        // Azul Zulu
        scan_registry_key(
            Subkey::Direct("SOFTWARE\\Azul Systems\\Zulu"),
            "InstallationPath",
        ),
        // BellSoft Liberica
        scan_registry_key(
            Subkey::Direct("SOFTWARE\\BellSoft\\Liberica"),
            "InstallationPath",
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub async fn scan_directories() -> Vec<Install> {
    let mut directories: Vec<PathBuf> = tokio::task::spawn_blocking(move || {
        platform_candidates()
            .into_iter()
            .map(PathBuf::from)
            .map(|path| {
                if cfg!(not(target_os = "windows")) {
                    scan_directory(&path)
                } else {
                    vec![path]
                }
            })
            .flatten()
            .collect()
    })
    .await
    .unwrap();

    directories.extend(scan_directory(&JAVA_DIR));

    directories.sort();
    directories.dedup();

    let mut task_set = tokio::task::JoinSet::new();
    for home in directories {
        task_set.spawn(scan_java_installation(home));
    }

    let mut results = Vec::new();
    while let Some(result) = task_set.join_next().await {
        match result {
            Ok(Ok(install)) => results.push(install),
            Ok(Err(e)) => log::warn!("failed to read java installation: {e}"),
            Err(e) => log::error!("failed to join task set: {:?}", e),
        }
    }
    results
}
