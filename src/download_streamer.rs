use std::path::Path;
use std::{io::Write, path::PathBuf};

use iced::futures::{StreamExt, stream};
use iced::task::{Sipper, sipper};

use crate::instances::Instance;
use sha2::Digest;
use snafu::prelude::*;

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
            request,
        }
    }
}

#[derive(Debug, Snafu)]
pub(crate) enum DownloadError {
    #[snafu(display("io error {source} at path {path}"))]
    IoError {
        path: String,
        source: std::io::Error,
    },
    #[snafu(display("network error: {source}"))]
    NetworkError { source: reqwest::Error },
    #[snafu(display("checksum mismatch: expected {expected}, got {got}"))]
    ChecksumMismatch { expected: String, got: String },
}

type DownloadResult<T> = Result<T, DownloadError>;

enum Hasher {
    Sha1(sha1_smol::Sha1),
    Sha256(sha2::Sha256),
}

impl Hasher {
    fn update(&mut self, data: &[u8]) {
        match self {
            Self::Sha1(h) => h.update(data),
            Self::Sha256(h) => sha2::Sha256::update(h, data),
        }
    }

    fn finalize_hex(self) -> String {
        match self {
            Self::Sha1(h) => h.digest().to_string(),
            Self::Sha256(h) => {
                let digest = sha2::Digest::finalize(h);
                digest.iter().map(|b| format!("{b:02x}")).collect()
            }
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum DownloadProgressMessage {
    Chonk(u64),
    Rewind(u64),
    FileStarted(String),
    FileDone,
    FileFailed { url: String, error: String },
    BatchStarted(BatchLabel, usize),
    BytenFileCalc { bytes: u64, files: usize },
}

async fn hash_check(path: &Path, checksum: &Checksum) -> DownloadResult<bool> {
    use std::io::Read;

    let mut file = std::fs::File::open(path).context(IoSnafu {
        path: path.display().to_string(),
    })?;
    let mut buf = [0u8; 8192];

    let mut hasher: Hasher = match checksum {
        Checksum::Sha1(_) => Hasher::Sha1(sha1_smol::Sha1::new()),
        Checksum::Sha256(_) => Hasher::Sha256(sha2::Sha256::new()),
    };

    loop {
        let n = file.read(&mut buf).context(IoSnafu {
            path: path.display().to_string(),
        })?;
        if n == 0 {
            break;
        }

        hasher.update(&buf[..n]);
    }

    let file_hash = hasher.finalize_hex();

    let expected = match checksum {
        Checksum::Sha1(h) | Checksum::Sha256(h) => h,
    };

    Ok(file_hash == *expected)
}

async fn try_download_once(
    client: &reqwest::Client,
    entry: &DownloadEntry,
    attempt_bytes: &mut u64,
    output: &mut sipper::Sender<DownloadProgressMessage>,
) -> DownloadResult<()> {
    output
        .send(DownloadProgressMessage::FileStarted(entry.url.clone()))
        .await;

    if entry.path.exists() && entry.checksum.is_none() {
        output
            .send(DownloadProgressMessage::Chonk(entry.size.unwrap_or(0)))
            .await;
        return Ok(());
    } else if let Some(ref checksum) = entry.checksum
        && entry.path.exists()
    {
        if hash_check(&entry.path, checksum).await? {
            output
                .send(DownloadProgressMessage::Chonk(entry.size.unwrap_or(0)))
                .await;
            return Ok(());
        }
    }

    if let Some(parent) = entry.path.parent() {
        std::fs::create_dir_all(parent).context(IoSnafu {
            path: parent.display().to_string(),
        })?;
    }
    // todo: add Range support, continuing .part files if they are already there rather than truncating automatically with std::fs::File::create
    let part_path = entry.path.with_added_extension("part"); // create a Part file. this is overall cleaner, and... more useful for resuming unfinished downloads! Mojang's CDN supports RANGE!!!

    let mut file = std::fs::File::create(&part_path).context(IoSnafu {
        path: &entry.path.display().to_string(),
    })?;

    let mut hasher: Option<Hasher> = match &entry.checksum {
        Some(Checksum::Sha1(_)) => Some(Hasher::Sha1(sha1_smol::Sha1::new())),
        Some(Checksum::Sha256(_)) => Some(Hasher::Sha256(sha2::Sha256::new())),
        None => None,
    };

    let mut response = client
        .get(&entry.url)
        .send()
        .await
        .context(NetworkSnafu)?
        .error_for_status()
        .context(NetworkSnafu)?;

    while let Some(chunk) = response.chunk().await.context(NetworkSnafu)? {
        file.write_all(&chunk).context(IoSnafu {
            path: &entry.path.display().to_string(),
        })?;
        if let Some(ref mut h) = hasher {
            h.update(&chunk);
        }
        let n = chunk.len() as u64;
        *attempt_bytes += n;
        output.send(DownloadProgressMessage::Chonk(n)).await;
    }

    if let Some(checksum) = &entry.checksum
        && let Some(hasher) = hasher
    {
        let got = hasher.finalize_hex();
        let expected = match checksum {
            Checksum::Sha1(h) | Checksum::Sha256(h) => h,
        };
        if got != *expected {
            std::fs::remove_file(&part_path).context(IoSnafu {
                path: &entry.path.display().to_string(),
            })?;
            return ChecksumMismatchSnafu { expected, got }.fail();
        }
    }
    // rename part file back to normal lol
    std::fs::rename(&part_path, &entry.path).context(IoSnafu {
        path: part_path.display().to_string(),
    })?;

    #[cfg(unix)]
    if entry.executable {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&entry.path, std::fs::Permissions::from_mode(0o755)).context(
            IoSnafu {
                path: &entry.path.display().to_string(),
            },
        )?;
    }

    Ok(())
}

async fn download_one(
    client: &reqwest::Client,
    entry: &DownloadEntry,
    output: &mut sipper::Sender<DownloadProgressMessage>,
) {
    let mut attempt_bytes = 0u64;
    for attempt in 0..3u32 {
        if attempt > 0 {
            output
                .send(DownloadProgressMessage::Rewind(attempt_bytes))
                .await;
            attempt_bytes = 0;
        }
        match try_download_once(client, entry, &mut attempt_bytes, output).await {
            Ok(()) => {
                output.send(DownloadProgressMessage::FileDone).await;
                return;
            }
            Err(e) if attempt == 2 => {
                output
                    .send(DownloadProgressMessage::FileFailed {
                        url: entry.url.clone(),
                        error: e.to_string(),
                    })
                    .await;
                return;
            }
            Err(e) => spdlog::warn!("retrying download: url={}, error={:?}", entry.url, e),
        }
    }
    unreachable!("as you can see above, the match statement should return in every case")
}

const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

pub fn execute_plan(plan: DownloadPlan) -> impl Sipper<(), DownloadProgressMessage> {
    sipper(|mut output| async move {
        let client = reqwest::Client::builder()
            .http2_adaptive_window(false)
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .unwrap();

        let total_files: usize = plan.batches.iter().map(|b| b.entries.len()).sum();

        let total_bytes: u64 = plan
            .batches
            .iter()
            .flat_map(|b| &b.entries)
            .filter_map(|e| e.size)
            .sum();

        output
            .send(DownloadProgressMessage::BytenFileCalc {
                bytes: total_bytes,
                files: total_files,
            })
            .await;

        for (idx, batch) in plan.batches.into_iter().enumerate() {
            output
                .send(DownloadProgressMessage::BatchStarted(batch.label, idx))
                .await;

            stream::iter(batch.entries)
                .for_each_concurrent(batch.max_parallel, |entry| {
                    let client = client.clone();
                    let mut output2 = output.clone();

                    async move { download_one(&client, &entry, &mut output2).await }
                })
                .await
        }

        ()
    })
}
