use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufWriter};

use iced::futures::{StreamExt, stream};
use iced::task::{Sipper, sipper};

use crate::{error::Localizable, fl, instances::Instance, modrinth};
use sha2::Digest;
use snafu::prelude::*;

use sweeten::widget::list;

#[derive(Debug, Clone)]
pub enum Checksum {
    Sha1(String),
    Sha256(String),
    Sha512(String),
}

#[derive(Debug, Clone)]
pub enum DownloadRequest {
    Game(Instance),
    Modrinth {
        base_path: PathBuf,
        project_type: modrinth::ModrinthProjectType,
        versions: Vec<modrinth::ModrinthVersion>,
    },
    Injector,
}

#[derive(Debug, Clone)]
pub struct DownloadEntry {
    pub url: String,
    pub path: PathBuf,
    pub checksum: Option<Checksum>,
    pub executable: bool,
}

#[derive(Debug, Clone)]
pub struct Batch {
    pub entries: Vec<DownloadEntry>,
}

#[derive(Debug, Clone)]
pub struct DownloadPlan {
    pub batches: Vec<Batch>,
}

#[derive(Debug, Clone)]
pub struct DownloadFailure {
    pub url: String,
    pub error: Arc<DownloadError>,
}

pub struct DownloadProgress {
    pub files_done: usize,
    pub files_total: usize,
    pub failed: list::Content<DownloadFailure>,
    pub request: DownloadRequest,
}

impl DownloadProgress {
    pub fn new(request: DownloadRequest) -> Self {
        Self {
            request,
            files_done: 0,
            files_total: 0,
            failed: list::Content::new(),
        }
    }
}

#[derive(Debug, Snafu)]
pub(crate) enum DownloadError {
    #[snafu(display("{} ({path})", source.localize()))]
    IoError {
        path: String,
        source: std::io::Error,
    },
    #[snafu(display("{}", source.localize()))]
    NetworkError { source: reqwest::Error },
    #[snafu(display("{}", fl!("download-error-checksum", expected = expected, got = got)))]
    ChecksumMismatch { expected: String, got: String },
}

type DownloadResult<T> = Result<T, DownloadError>;

enum Hasher {
    Sha1(sha1_smol::Sha1),
    Sha256(sha2::Sha256),
    Sha512(sha2::Sha512),
}

impl Hasher {
    fn update(&mut self, data: &[u8]) {
        match self {
            Self::Sha1(h) => h.update(data),
            Self::Sha256(h) => sha2::Sha256::update(h, data),
            Self::Sha512(h) => sha2::Sha512::update(h, data),
        }
    }

    fn finalize_hex(self) -> String {
        match self {
            Self::Sha1(h) => h.digest().to_string(),
            Self::Sha256(h) => {
                let digest = sha2::Digest::finalize(h);
                digest.iter().map(|b| format!("{b:02x}")).collect()
            }
            Self::Sha512(h) => {
                let digest = sha2::Digest::finalize(h);
                digest.iter().map(|b| format!("{b:02x}")).collect()
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum DownloadProgressMessage {
    FileDownloaded,
    FileFailed {
        url: String,
        error: Arc<DownloadError>,
    },
    SizeCalculated(usize),
}

async fn hash_check(path: &Path, checksum: &Checksum) -> DownloadResult<bool> {
    let mut file = tokio::fs::File::open(path).await.context(IoSnafu {
        path: path.display().to_string(),
    })?;
    let mut buf = [0u8; 8192];

    let mut hasher: Hasher = match checksum {
        Checksum::Sha1(_) => Hasher::Sha1(sha1_smol::Sha1::new()),
        Checksum::Sha256(_) => Hasher::Sha256(sha2::Sha256::new()),
        Checksum::Sha512(_) => Hasher::Sha512(sha2::Sha512::new()),
    };

    loop {
        let n = file.read(&mut buf).await.context(IoSnafu {
            path: path.display().to_string(),
        })?;
        if n == 0 {
            break;
        }

        hasher.update(&buf[..n]);
    }

    let file_hash = hasher.finalize_hex();

    let expected = match checksum {
        Checksum::Sha1(h) | Checksum::Sha256(h) | Checksum::Sha512(h) => h,
    };

    Ok(file_hash == *expected)
}

async fn load_file_into_hasher(path: &Path, hasher: &mut Hasher) -> DownloadResult<()> {
    let mut file = tokio::fs::File::open(path).await.context(IoSnafu {
        path: path.display().to_string(),
    })?;
    let mut buf = [0u8; 8192];

    loop {
        let n = file.read(&mut buf).await.context(IoSnafu {
            path: path.display().to_string(),
        })?;
        if n == 0 {
            break;
        }

        hasher.update(&buf[..n]);
    }

    Ok(())
}

async fn try_download_once(client: &reqwest::Client, entry: &DownloadEntry) -> DownloadResult<()> {
    if entry.path.exists() && entry.checksum.is_none() {
        return Ok(());
    } else if let Some(ref checksum) = entry.checksum
        && entry.path.exists()
        && hash_check(&entry.path, checksum).await?
    {
        return Ok(());
    }

    if let Some(parent) = entry.path.parent() {
        tokio::fs::create_dir_all(parent).await.context(IoSnafu {
            path: parent.display().to_string(),
        })?;
    }

    let part_path = entry.path.with_extension("part");

    let part_file = tokio::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(&part_path)
        .await
        .context(IoSnafu {
            path: entry.path.display().to_string(),
        })?;

    let part_size = part_file
        .metadata()
        .await
        .context(IoSnafu {
            path: entry.path.display().to_string(),
        })?
        .len();

    let mut part_writer = BufWriter::new(part_file);

    let mut hasher: Option<Hasher> = match &entry.checksum {
        Some(Checksum::Sha1(_)) => Some(Hasher::Sha1(sha1_smol::Sha1::new())),
        Some(Checksum::Sha256(_)) => Some(Hasher::Sha256(sha2::Sha256::new())),
        Some(Checksum::Sha512(_)) => Some(Hasher::Sha512(sha2::Sha512::new())),
        None => None,
    };

    if let Some(ref mut part_hash) = hasher {
        load_file_into_hasher(&part_path, part_hash).await?;
    };

    let mut response = client
        .get(&entry.url)
        .header(reqwest::header::RANGE, format!("bytes={part_size}-"))
        .send()
        .await
        .context(NetworkSnafu)?;

    let status = response.status();

    // 200 means the server doesn't understand, and RANGE_NOT_SATISFIABLE means that we can't trust the part file
    if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE || status == reqwest::StatusCode::OK {
        part_writer.get_ref().set_len(0).await.context(IoSnafu {
            path: part_path.display().to_string(),
        })?;
        part_writer
            .seek(SeekFrom::Start(0))
            .await
            .context(IoSnafu {
                path: part_path.display().to_string(),
            })?;
        // refresh the request without any sort of
        response = client
            .get(&entry.url)
            .send()
            .await
            .context(NetworkSnafu)?
            .error_for_status()
            .context(NetworkSnafu)?;
    } else {
        response.error_for_status_ref().context(NetworkSnafu)?;

        part_writer
            .seek(SeekFrom::Start(part_size))
            .await
            .context(IoSnafu {
                path: part_path.display().to_string(),
            })?;
    }

    while let Some(chunk) = response.chunk().await.context(NetworkSnafu)? {
        part_writer.write_all(&chunk).await.context(IoSnafu {
            path: part_path.display().to_string(),
        })?;

        if let Some(ref mut h) = hasher {
            h.update(&chunk);
        }
    }

    part_writer.flush().await.context(IoSnafu {
        path: part_path.display().to_string(),
    })?;

    if let Some(checksum) = &entry.checksum
        && let Some(hasher) = hasher
    {
        let got = hasher.finalize_hex();
        let expected = match checksum {
            Checksum::Sha1(h) | Checksum::Sha256(h) | Checksum::Sha512(h) => h,
        };
        if got != *expected {
            tokio::fs::remove_file(&part_path).await.context(IoSnafu {
                path: part_path.display().to_string(),
            })?;
            return ChecksumMismatchSnafu { expected, got }.fail();
        }
    }
    // rename part file back to normal lol
    tokio::fs::rename(&part_path, &entry.path)
        .await
        .context(IoSnafu {
            path: part_path.display().to_string(),
        })?;

    #[cfg(unix)]
    if entry.executable {
        use std::os::unix::fs::PermissionsExt;
        tokio::fs::set_permissions(&entry.path, std::fs::Permissions::from_mode(0o755))
            .await
            .context(IoSnafu {
                path: &entry.path.display().to_string(),
            })?;
    }

    Ok(())
}

async fn download_one(
    client: &reqwest::Client,
    entry: &DownloadEntry,
    output: &mut sipper::Sender<DownloadProgressMessage>,
) {
    for attempt in 0..3u32 {
        match try_download_once(client, entry).await {
            Ok(()) => {
                output.send(DownloadProgressMessage::FileDownloaded).await;
                return;
            }
            Err(e) if attempt == 2 => {
                output
                    .send(DownloadProgressMessage::FileFailed {
                        url: entry.url.clone(),
                        error: Arc::new(e),
                    })
                    .await;
                return;
            }
            Err(e) => spdlog::info!("retrying download: url={}, error={:?}", entry.url, e),
        }
    }
}

const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);
const FILE_LIMIT: usize = 24;

pub fn execute_plan(plan: DownloadPlan) -> impl Sipper<(), DownloadProgressMessage> {
    sipper(|mut output| async move {
        let client = reqwest::Client::builder()
            .http2_adaptive_window(false)
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .unwrap();

        let total_files: usize = plan.batches.iter().map(|b| b.entries.len()).sum();

        output
            .send(DownloadProgressMessage::SizeCalculated(total_files))
            .await;

        let all_entries: Vec<DownloadEntry> =
            plan.batches.into_iter().flat_map(|b| b.entries).collect();

        stream::iter(all_entries)
            .for_each_concurrent(FILE_LIMIT, |entry| {
                let client = client.clone();
                let mut output2 = output.clone();

                async move { download_one(&client, &entry, &mut output2).await }
            })
            .await;
    })
}
