use crate::{
    error::Localizable,
    io::{IoResult, load_json, save_json},
};
use serde::{Deserialize, Serialize};
use snafu::prelude::*;
use std::{collections::HashMap, path::Path};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HttpIconCacheItem {
    pub etag: String,
    pub max_age: i64,
    pub received_at: i64,
}

#[derive(Serialize, Deserialize, Default)]
pub struct HttpIconCacheData(pub HashMap<String, HttpIconCacheItem>);

impl HttpIconCacheData {
    pub fn load(cache_dir: &Path, filename: &str) -> IoResult<Self> {
        load_json(cache_dir, filename)
    }

    pub fn save(&self, cache_dir: &Path, filename: &str) -> IoResult<()> {
        save_json(&self, cache_dir, filename)
    }
}

#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum HttpIconCacheError {
    #[snafu(display("{}", source.localize()))]
    NetworkError { source: reqwest::Error },
    #[snafu(display("{}", source.localize()))]
    IoError { source: std::io::Error },
    #[snafu(whatever, display("{message}"))]
    Whatever { message: String },
}

pub type HttpIconCacheResult<T, E = HttpIconCacheError> = Result<T, E>;

pub fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

pub fn get_max_age(headers: &reqwest::header::HeaderMap) -> Option<i64> {
    headers
        .get(reqwest::header::CACHE_CONTROL)?
        .to_str()
        .ok()?
        .split(',')
        .find_map(|directive| {
            let (key, value) = directive.split_once('=')?;
            key.trim()
                .eq_ignore_ascii_case("max-age")
                .then(|| value.trim().parse::<i64>().ok())
                .flatten()
        })
}

pub async fn evict_all(cache_dir: &Path) -> HttpIconCacheResult<()> {
    tokio::fs::remove_dir_all(&cache_dir)
        .await
        .context(IoSnafu)?;
    tokio::fs::create_dir_all(&cache_dir)
        .await
        .context(IoSnafu)?;

    Ok(())
}

pub trait HttpIconCache<T> {
    const FILENAME: &'static str;

    fn hash(url: &str) -> String;

    async fn get_icon(
        now: i64,
        entry: Option<HttpIconCacheItem>,
        path: &Path,
        client: &reqwest::Client,
        url: &str,
    ) -> HttpIconCacheResult<(T, Option<HttpIconCacheItem>)>;
}
