use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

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

fn detect_version(java_bin: &PathBuf) -> (String, u32, String) {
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

/// Returns a HashMap of major version → JavaInstall (first found wins)
pub fn find_javas_by_version() -> BTreeMap<u32, JavaInstall> {
    let mut map = BTreeMap::new();

    for install in find_all_javas() {
        if install.major > 0 {
            map.entry(install.major).or_insert(install);
        }
    }

    map
}

fn java_binary_name() -> &'static str {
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

// match version name to directory
