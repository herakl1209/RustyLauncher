use std::path::Path;

use anyhow::Context;
use serde::Deserialize;

use crate::download_streamer::{Batch, BatchLabel, Checksum, DownloadEntry};
use crate::moyang::maven_to_path;

#[derive(Deserialize, Debug)]
pub struct AuthlibLatest {
    download_url: String,
    checksums: AuthlibChecksums,
}

#[derive(Deserialize, Debug)]
pub struct AuthlibChecksums {
    sha256: String,
}

const AUTHLIB_LATEST_URL: &str = "https://authlib-injector.yushi.moe/artifact/latest.json";

async fn fetch_latest() -> anyhow::Result<AuthlibLatest> {
    let raw: AuthlibLatest = reqwest::get(AUTHLIB_LATEST_URL)
        .await
        .context("failed to fetch authlib latest")?
        .error_for_status()
        .context("failed to fetch authlib latest")?
        .json()
        .await
        .context("failed to fetch authlib latest struct")?;

    Ok(raw)
}

pub async fn get_batch(data_path: &Path) -> anyhow::Result<Batch> {
    let latest = fetch_latest().await?;

    Ok(Batch {
        label: BatchLabel::Injector,
        entries: vec![DownloadEntry {
            url: latest.download_url,
            path: data_path
                .join("libraries")
                .join(maven_to_path("moe.yushi:authlibinjector:0.0.0")),
            checksum: Some(Checksum::Sha256(latest.checksums.sha256)),
            size: None,
            extract_to: None,
            executable: false,
        }],
        max_parallel: 1,
    })
}
