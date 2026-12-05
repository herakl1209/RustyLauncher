use fs::{File, OpenOptions};
use fs_err::tokio as fs;
use std::fmt::Debug;
use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufWriter};

use iced::futures::{StreamExt, stream};
use iced::task::{Sipper, sipper};

use crate::{error::Error, modrinth};
use sha1::{Digest, Sha1};
use sha2::{Sha256, Sha512};

#[derive(Debug, Clone)]
pub enum Checksum {
    Sha1(String),
    Sha256(String),
    Sha512(String),
}

#[derive(Debug, Clone)]
pub enum DownloadRequest {
    Profile(usize),
    Modrinth {
        profile_id: usize,
        project_type: modrinth::ModrinthProjectType,
        versions: Vec<modrinth::ModrinthVersion>,
    },
    Java(String),
    AuthlibPatch(String),
    AuthlibInjector,
}

#[derive(Debug, Clone)]
pub enum DownloadEntry {
    File {
        url: String,
        path: PathBuf,
        checksum: Option<Checksum>,
        #[cfg(unix)]
        executable: bool,
    },
    Link {
        original: PathBuf,
        link: PathBuf,
    },
}

#[derive(Debug, Clone)]
pub struct DownloadFailure {
    pub target: String,
    pub error: Error,
}

#[derive(Default)]
pub struct DownloadProgress {
    pub files_downloaded: usize,
    pub files_total: usize,
    pub failed: Vec<DownloadFailure>,
}

enum Hasher {
    Sha1(Sha1),
    Sha256(Sha256),
    Sha512(Sha512),
}

impl Hasher {
    fn update(&mut self, data: &[u8]) {
        match self {
            Self::Sha1(h) => h.update(data),
            Self::Sha256(h) => h.update(data),
            Self::Sha512(h) => h.update(data),
        }
    }

    fn finalize_hex(self) -> String {
        match self {
            Self::Sha1(h) => {
                let digest = h.finalize();
                digest.iter().map(|b| format!("{b:02x}")).collect()
            }
            Self::Sha256(h) => {
                let digest = h.finalize();
                digest.iter().map(|b| format!("{b:02x}")).collect()
            }
            Self::Sha512(h) => {
                let digest = h.finalize();
                digest.iter().map(|b| format!("{b:02x}")).collect()
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    FileDownloaded,
    FileFailed(DownloadFailure),
    TotalFilesCalculated(usize),
}

async fn hash_check(path: &Path, checksum: &Checksum) -> Result<bool, Error> {
    let mut file = fs::File::open(path).await?;
    let mut buf = [0u8; 8192];

    let mut hasher: Hasher = match checksum {
        Checksum::Sha1(_) => Hasher::Sha1(Sha1::new()),
        Checksum::Sha256(_) => Hasher::Sha256(Sha256::new()),
        Checksum::Sha512(_) => Hasher::Sha512(Sha512::new()),
    };

    loop {
        let n = file.read(&mut buf).await?;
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

async fn load_file_into_hasher(path: &Path, hasher: &mut Hasher) -> Result<(), Error> {
    let mut file = File::open(path).await?;
    let mut buf = [0u8; 8192];

    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }

        hasher.update(&buf[..n]);
    }

    Ok(())
}

async fn try_download_once(client: &reqwest::Client, entry: &DownloadEntry) -> Result<(), Error> {
    match entry {
        DownloadEntry::File {
            url,
            path,
            checksum,
            #[cfg(unix)]
            executable,
        } => {
            if path.exists() && checksum.is_none() {
                return Ok(());
            } else if let Some(checksum) = checksum
                && path.exists()
                && hash_check(&path, checksum).await?
            {
                return Ok(());
            }

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).await?;
            }

            let part_path = path.with_extension("part");

            let part_file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(&part_path)
                .await?;

            let part_size = part_file.metadata().await?.len();

            let mut part_writer = BufWriter::new(part_file);

            let mut hasher: Option<Hasher> = match &checksum {
                Some(Checksum::Sha1(_)) => Some(Hasher::Sha1(Sha1::new())),
                Some(Checksum::Sha256(_)) => Some(Hasher::Sha256(Sha256::new())),
                Some(Checksum::Sha512(_)) => Some(Hasher::Sha512(Sha512::new())),
                None => None,
            };

            if let Some(ref mut part_hash) = hasher {
                load_file_into_hasher(&part_path, part_hash).await?;
            };

            let mut response = client
                .get(url)
                .header(reqwest::header::RANGE, format!("bytes={part_size}-"))
                .send()
                .await?;

            let status = response.status();

            // 200 means the server doesn't understand, and RANGE_NOT_SATISFIABLE means that we can't trust the part file
            if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE
                || status == reqwest::StatusCode::OK
            {
                part_writer.get_ref().set_len(0).await?;
                part_writer.seek(SeekFrom::Start(0)).await?;
                // refresh the request without any sort of
                response = client.get(url).send().await?.error_for_status()?;
            } else {
                response.error_for_status_ref()?;

                part_writer.seek(SeekFrom::Start(part_size)).await?;
            }

            while let Some(chunk) = response.chunk().await? {
                part_writer.write_all(&chunk).await?;

                if let Some(ref mut h) = hasher {
                    h.update(&chunk);
                }
            }

            part_writer.flush().await?;

            if let Some(checksum) = &checksum
                && let Some(hasher) = hasher
            {
                let got = hasher.finalize_hex();
                let expected = match checksum {
                    Checksum::Sha1(h) | Checksum::Sha256(h) | Checksum::Sha512(h) => h,
                };
                if got != *expected {
                    fs::remove_file(&part_path).await?;
                    return Err(Error::Whatever(format!(
                        "checksum mismatch. expected {expected}, got {got}"
                    )));
                }
            }
            fs::rename(&part_path, &path).await?;

            #[cfg(unix)]
            if *executable {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).await?;
            }
        }
        DownloadEntry::Link { original, link } => {
            if link.exists() {
                fs::remove_file(&link).await?;
            };

            if let Some(parent) = link.parent() {
                fs::create_dir_all(parent).await?;
            };

            #[cfg(unix)]
            fs::symlink(original, link).await?;

            #[cfg(target_os = "windows")]
            fs::symlink_file(original, link).await?;
        }
    }

    Ok(())
}

fn download_one(client: reqwest::Client, entry: DownloadEntry) -> impl Sipper<(), Message> {
    sipper(async move |mut output| {
        for attempt in 0..3 {
            match try_download_once(&client, &entry).await {
                Ok(()) => {
                    output.send(Message::FileDownloaded).await;
                    return;
                }
                Err(error) if attempt == 2 => {
                    output
                        .send(Message::FileFailed(DownloadFailure {
                            target: match entry {
                                DownloadEntry::File { url, .. } => url.to_owned(),
                                DownloadEntry::Link { original, link } => {
                                    format!("{:?}, {:?}", original, link)
                                }
                            },
                            error,
                        }))
                        .await;
                    return;
                }
                Err(e) => log::info!("retrying download {:?}, error={:?}", entry, e),
            }
        }
    })
}

const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);
const FILE_LIMIT: usize = 24;

pub fn download_entries(entries: Vec<DownloadEntry>) -> impl Sipper<(), Message> {
    sipper(async move |mut output| {
        let client = reqwest::Client::builder()
            .http2_adaptive_window(false)
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(READ_TIMEOUT)
            .build()
            .unwrap();

        output
            .send(Message::TotalFilesCalculated(entries.len()))
            .await;

        stream::iter(entries)
            .for_each_concurrent(FILE_LIMIT, |entry| {
                let client = client.clone();
                let output_clone = output.clone();

                async move { download_one(client, entry).run(&output_clone).await }
            })
            .await;
    })
}
