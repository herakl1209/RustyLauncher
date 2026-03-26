use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::Context;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use sha2::Digest;

use crate::instances::Instance;

#[derive(Debug, Clone)]
pub enum BatchLabel {
    Libraries,
    Assets,
    Injector,
    Client,
    Mods,
    Shaderpacks,
    Resourcepacks,
    Java,
    Empty,
}

#[derive(Debug, Clone)]
pub enum Checksum {
    Sha1(String),
    Sha256(String),
}

#[derive(Debug, Clone)]
pub enum DownloadRequest {
    Game(Instance),
}

#[derive(Debug, Clone)]
pub struct DownloadEntry {
    pub url: String,
    pub path: PathBuf,
    pub checksum: Option<Checksum>,
    pub size: Option<u64>,
    pub extract_to: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct Batch {
    pub label: BatchLabel,
    pub entries: Vec<DownloadEntry>,
    pub max_parallel: usize,
}

#[derive(Debug, Clone)]
pub struct DownloadPlan {
    pub batches: Vec<Batch>,
}

#[derive(Debug, Clone)]
pub struct DownloadFailure {
    pub url: String,
    pub error: String,
}

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub current_batch: BatchLabel,
    pub batch_index: usize,
    pub total_batches: usize,
    pub files_done: usize,
    pub files_total: usize,
    pub bytes_downloaded: u64,
    pub bytes_total: u64,
    pub speed_bytes_per_sec: f64,
    pub last_speed_bytes: u64,
    pub last_speed_time: std::time::Instant,
    pub current_file: String,
    pub failed: Vec<DownloadFailure>,
    pub finished: bool,
    pub request: DownloadRequest,
}

impl DownloadProgress {
    pub fn new(request: DownloadRequest) -> Self {
        Self {
            current_batch: BatchLabel::Empty,
            batch_index: 0,
            total_batches: 0,
            files_done: 0,
            files_total: 0,
            bytes_downloaded: 0,
            bytes_total: 0,
            speed_bytes_per_sec: 0.0,
            last_speed_bytes: 0,
            last_speed_time: std::time::Instant::now(),
            current_file: String::new(),
            failed: Vec::new(),
            finished: false,
            request: request,
        }
    }
}

fn extract_archive(archive: &Path, dest: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(dest)?;

    if archive.extension().is_some_and(|e| e == "gz") {
        let tmp = std::env::temp_dir().join("rustylauncher_java_extract");
        let file = std::fs::File::open(archive)?;
        tar::Archive::new(flate2::read::GzDecoder::new(file)).unpack(&tmp)?;
        let extracted = std::fs::read_dir(&tmp)?
            .next()
            .context("empty archive")??
            .path();
        std::fs::rename(extracted, dest)?;
        std::fs::remove_dir(tmp)?;
    } else {
        //zip
        let tmp = std::env::temp_dir().join("rustylauncher_java_zip_extract");
        zip::ZipArchive::new(std::fs::File::open(archive)?)?.extract(&tmp)?;
        let extracted = std::fs::read_dir(&tmp)?
            .next()
            .context("empty archive")??
            .path();
        std::fs::rename(extracted, dest)?;
        std::fs::remove_dir(tmp)?;
    }

    Ok(())
}

fn download_one(
    agent: &ureq::Agent,
    entry: &DownloadEntry,
    progress: &Arc<Mutex<DownloadProgress>>,
    cancel: &Arc<AtomicBool>,
) -> anyhow::Result<()> {
    // Check if file already exists, and if it does - verify hash...
    // Also check if extracts_to exists, if it does - check if it exists and thats it, since checksums will be different
    if let Some(ref real_extract) = entry.extract_to.as_ref() {
        if real_extract.exists() {
            let mut p = progress.lock().unwrap();
            p.files_done += 1;
            p.bytes_downloaded += entry.size.unwrap_or(0);
            return Ok(());
        }
    } else {
        if entry.path.exists() {
            if let Some(ref checksum) = entry.checksum {
                let data = std::fs::read(&entry.path)?;

                let (file_hash, expected) = match checksum {
                    Checksum::Sha1(h) => (sha1_smol::Sha1::from(&data).digest().to_string(), h),
                    Checksum::Sha256(h) => (format!("{:x}", sha2::Sha256::digest(&data)), h),
                };

                if file_hash == *expected {
                    let mut p = progress.lock().unwrap();
                    p.files_done += 1;
                    p.bytes_downloaded += entry.size.unwrap_or(0);
                    return Ok(());
                }
            }
        }
    }

    if let Some(parent) = entry.path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    {
        let name = entry
            .path
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_else(|| entry.url.clone());
        progress.lock().unwrap().current_file = name;
    }

    let mut response = agent.get(&entry.url).call()?;
    let mut data = Vec::with_capacity(entry.size.unwrap_or(1024 * 64) as usize);
    let mut buf = [0u8; 8192];
    let mut reader = response.body_mut().as_reader();

    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if cancel.load(Ordering::Relaxed) {
                    anyhow::bail!("Download cancelled");
                }
                data.extend_from_slice(&buf[..n]);
                progress.lock().unwrap().bytes_downloaded += n as u64;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.into()),
        }
    }

    if let Some(ref checksum) = entry.checksum {
        let (got, expected) = match checksum {
            Checksum::Sha1(h) => (sha1_smol::Sha1::from(&data).digest().to_string(), h),
            Checksum::Sha256(h) => (format!("{:x}", sha2::Sha256::digest(&data)), h),
        };

        if got != *expected {
            anyhow::bail!("Checksum mismatch: expected {expected}, got {got}")
        }
    }

    std::fs::write(&entry.path, &data)?;

    // Extract if there's an extract to
    if let Some(ref extract_to) = entry.extract_to.as_ref() {
        extract_archive(&entry.path, extract_to)?;
    }

    progress.lock().unwrap().files_done += 1;

    Ok(())
}

const DOWNLOAD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

pub fn execute_plan(
    plan: DownloadPlan,
    progress: Arc<Mutex<DownloadProgress>>,
    cancel: Arc<AtomicBool>,
) {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        .build()
        .new_agent();

    let total_files: usize = plan.batches.iter().map(|b| b.entries.len()).sum();
    let total_bytes: u64 = plan
        .batches
        .iter()
        .flat_map(|b| &b.entries)
        .filter_map(|e| e.size)
        .sum();

    {
        let mut p = progress.lock().unwrap();
        p.files_total = total_files;
        p.bytes_total = total_bytes;
        p.total_batches = plan.batches.len();
    }

    for (idx, batch) in plan.batches.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        {
            let mut p = progress.lock().unwrap();
            p.current_batch = batch.label.clone();
            p.batch_index = idx;
        }

        let failures: Arc<Mutex<Vec<DownloadFailure>>> = Arc::new(Mutex::new(Vec::new()));
        let work = Arc::new(Mutex::new(batch.entries.into_iter()));

        std::thread::scope(|s| {
            for _ in 0..batch.max_parallel {
                let work = work.clone();
                let progress = progress.clone();
                let cancel_clone = cancel.clone();
                let agent = &agent;
                let failures = failures.clone();

                let _ = s.spawn(move || {
                    loop {
                        if cancel_clone.load(Ordering::Relaxed) {
                            break;
                        }
                        let entry = work.lock().unwrap().next();
                        let Some(entry) = entry else { break };

                        let mut last_err = None;
                        for attempt in 0..3 {
                            match download_one(agent, &entry, &progress, &cancel_clone) {
                                Ok(()) => {
                                    last_err = None;
                                    break;
                                }
                                Err(e) => {
                                    tracing::warn!(
                                        attempt = attempt + 1,
                                        max_attempts = 3,
                                        url = %entry.url,
                                        err = ?e,
                                        "download attempt failed",
                                    );
                                    last_err = Some(e);
                                }
                            }
                        }

                        if let Some(e) = last_err {
                            failures.lock().unwrap().push(DownloadFailure {
                                url: entry.url.clone(),
                                error: format!("{e:#}"),
                            })
                        }
                    }
                });
            }
        });

        let batch_failures = Arc::try_unwrap(failures).unwrap().into_inner().unwrap();
        progress.lock().unwrap().failed.extend(batch_failures);
    }

    progress.lock().unwrap().finished = true;
}
