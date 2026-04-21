use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::Context;
use iced::futures::stream::{self, StreamExt};
use parking_lot::Mutex;
use sha2::Digest;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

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
    Injector,
}

#[derive(Debug, Clone)]
pub struct DownloadEntry {
    pub url: String,
    pub path: PathBuf,
    pub checksum: Option<Checksum>,
    pub size: Option<u64>,
    pub extract_to: Option<PathBuf>,
    pub executable: bool,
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
            request,
        }
    }
}

pub fn extract_archive(archive: &Path, dest: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(dest)?;

    let tmp = tempfile::tempdir()?;

    if archive.extension().is_some_and(|e| e == "gz") {
        let file = std::fs::File::open(archive)?;
        tar::Archive::new(flate2::read::GzDecoder::new(file)).unpack(&tmp)?;
        let extracted = std::fs::read_dir(&tmp)?
            .next()
            .context("empty archive")??
            .path();
        std::fs::rename(extracted, dest)?;
    } else {
        zip::ZipArchive::new(std::fs::File::open(archive)?)?.extract(&tmp)?;
        let extracted = std::fs::read_dir(&tmp)?
            .next()
            .context("empty archive")??
            .path();
        std::fs::rename(extracted, dest)?;
    }

    Ok(())
}

pub trait StreamHasher: Send {
    fn update(&mut self, data: &[u8]);
    fn finalize_hex(self: Box<Self>) -> String;
}

impl StreamHasher for sha1_smol::Sha1 {
    fn update(&mut self, data: &[u8]) {
        self.update(data);
    }
    fn finalize_hex(self: Box<Self>) -> String {
        self.digest().to_string()
    }
}

impl StreamHasher for sha2::Sha256 {
    fn update(&mut self, data: &[u8]) {
        <Self as sha2::Digest>::update(self, data);
    }
    fn finalize_hex(self: Box<Self>) -> String {
        let digest = <Self as sha2::Digest>::finalize(*self);
        digest.iter().map(|b| format!("{b:02x}")).collect()
    }
}

async fn download_one(
    client: &reqwest::Client,
    entry: &DownloadEntry,
    progress: &Arc<Mutex<DownloadProgress>>,
    cancel: &Arc<AtomicBool>,
) -> anyhow::Result<()> {
    // Check if file already exists, and if it does - verify hash...
    // Also check if extracts_to exists, if it does - check if it exists and thats it, since checksums will be different
    if let Some(ref real_extract) = entry.extract_to {
        if real_extract.exists() {
            let mut p = progress.lock();
            p.files_done += 1;
            p.bytes_downloaded += entry.size.unwrap_or(0);
            return Ok(());
        }
    } else if entry.path.exists() && entry.checksum.is_none() {
        let mut p = progress.lock();
        p.files_done += 1;
        p.bytes_downloaded += entry.size.unwrap_or(0);
        return Ok(());
    } else if entry.path.exists()
        && let Some(ref checksum) = entry.checksum
    {
        use std::io::Read;
        let mut file = std::fs::File::open(&entry.path)?;
        let mut buf = [0u8; 8192];
        let file_hash = match checksum {
            Checksum::Sha1(_) => {
                let mut h = sha1_smol::Sha1::new();
                loop {
                    let n = file.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    h.update(&buf[..n]);
                }
                h.digest().to_string()
            }
            Checksum::Sha256(_) => {
                let mut h = sha2::Sha256::new();
                loop {
                    let n = file.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    sha2::Digest::update(&mut h, &buf[..n]);
                }
                sha2::Digest::finalize(h)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect()
            }
        };
        let expected = match checksum {
            Checksum::Sha1(h) | Checksum::Sha256(h) => h,
        };

        if file_hash == *expected {
            let mut p = progress.lock();
            p.files_done += 1;
            p.bytes_downloaded += entry.size.unwrap_or(0);
            return Ok(());
        }
    }

    if let Some(parent) = entry.path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    {
        // let name = entry
        //     .path
        //     .file_name()
        //     .map(|f| f.to_string_lossy().to_string())
        //     .unwrap_or_else(|| entry.url.clone());
        progress.lock().current_file = entry.url.clone();
    }

    let mut file = std::fs::File::create(&entry.path)?;
    let mut hasher: Option<Box<dyn StreamHasher>> = match &entry.checksum {
        Some(Checksum::Sha1(_)) => Some(Box::new(sha1_smol::Sha1::new())),
        Some(Checksum::Sha256(_)) => Some(Box::new(sha2::Sha256::new())),
        None => None,
    };

    let mut response = client.get(&entry.url).send().await?.error_for_status()?;

    while let Some(chunk) = response.chunk().await? {
        if cancel.load(Ordering::Relaxed) {
            anyhow::bail!("Download cancelled");
        }
        file.write_all(&chunk)?;
        if let Some(ref mut h) = hasher {
            h.update(&chunk);
        }
        progress.lock().bytes_downloaded += chunk.len() as u64;
    }

    if let Some(checksum) = &entry.checksum {
        let got = hasher.unwrap().finalize_hex();
        let expected = match checksum {
            Checksum::Sha1(h) | Checksum::Sha256(h) => h,
        };
        if got != *expected {
            std::fs::remove_file(&entry.path)?;
            anyhow::bail!("checksum mismatch: expected {expected}, got {got}")
        }
    }

    #[cfg(unix)]
    if entry.executable {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&entry.path, std::fs::Permissions::from_mode(0o755))
            .context("failed to set file permissions on executable")?;
    }

    if let Some(ref extract_to) = entry.extract_to {
        let archive = entry.path.clone();
        let dest = extract_to.clone();
        tokio::task::spawn_blocking(move || extract_archive(&archive, &dest)).await??;
    }

    progress.lock().files_done += 1;

    Ok(())
}

const DOWNLOAD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

pub async fn execute_plan(
    plan: DownloadPlan,
    progress: Arc<Mutex<DownloadProgress>>,
    cancel: Arc<AtomicBool>,
) {
    let client = reqwest::Client::builder()
        .timeout(DOWNLOAD_TIMEOUT)
        .build()
        .unwrap();

    let total_files: usize = plan.batches.iter().map(|b| b.entries.len()).sum();
    let total_bytes: u64 = plan
        .batches
        .iter()
        .flat_map(|b| &b.entries)
        .filter_map(|e| e.size)
        .sum();

    {
        let mut p = progress.lock();
        p.files_total = total_files;
        p.bytes_total = total_bytes;
        p.total_batches = plan.batches.len();
    }

    for (idx, batch) in plan.batches.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        {
            let mut p = progress.lock();
            p.current_batch = batch.label.clone();
            p.batch_index = idx;
        }

        let failures: Arc<Mutex<Vec<DownloadFailure>>> = Arc::new(Mutex::new(Vec::new()));

        stream::iter(batch.entries)
            .for_each_concurrent(batch.max_parallel, |entry| {
                let client = client.clone();
                let progress = progress.clone();
                let cancel = cancel.clone();
                let failures = failures.clone();

                async move {
                    if cancel.load(Ordering::Relaxed) {
                        return;
                    }

                    let mut last_err = None;
                    for attempt in 0..3u32 {
                        match download_one(&client, &entry, &progress, &cancel).await {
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
                        failures.lock().push(DownloadFailure {
                            url: entry.url.clone(),
                            error: format!("{e:#}"),
                        });
                    }
                }
            })
            .await;

        let batch_failures = Arc::try_unwrap(failures).unwrap().into_inner();
        progress.lock().failed.extend(batch_failures);
    }

    progress.lock().finished = true;
}
