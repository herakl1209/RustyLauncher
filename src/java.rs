use std::path::PathBuf;

pub struct JavaInstall {
    pub home: PathBuf,
    pub java_bin: PathBuf,
}

impl std::fmt::Display for JavaInstall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.home.display())
    }
}

pub fn find_all_javas() -> Vec<JavaInstall> {
    let mut results = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for dir in candidate_dirs() {
        scan_dir(&dir, &mut results, &mut seen);
    }

    results
}

fn java_binary_name() -> &'static str {
    if cfg!(windows) { "javaw.exe" } else { "java" }
}

fn scan_dir(dir: &PathBuf, results: &mut Vec<JavaInstall>, seen: &mut std::collections::HashSet<PathBuf>) {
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
                    results.push(JavaInstall {
                        home: candidate,
                        java_bin: bin,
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
