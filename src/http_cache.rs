use crate::{CACHE_DIR, DATA_DIR, error::Error};
use bytes::Bytes;
use httpdate::parse_http_date;
use iced::task::{Sipper, sipper};
use reqwest::{StatusCode, header};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::{
    collections::HashMap,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::fs;

#[derive(Deserialize, Serialize, Default)]
pub struct HttpCache(pub HashMap<String, HttpCacheEntry>);

#[derive(Deserialize, Serialize, Debug, Clone)]
pub enum HttpCacheEntry {
    ETagBased {
        etag: String,
        max_age: u64,
        received_at: u64,
    },
    LastModifiedBased {
        valid_until: u64,
        last_modified: String,
    },
    AlwaysRefresh,
}

const MAX_AGE_DIRECTIVE: &str = "max-age";

fn find_max_age(cache_control: &str) -> Option<u64> {
    cache_control.split(',').into_iter().find_map(|directive| {
        let (key, value) = directive.split_once('=')?;

        if key.trim() == MAX_AGE_DIRECTIVE {
            return value.parse::<u64>().ok();
        };

        None
    })
}

impl HttpCache {
    pub fn load() -> Result<Self, Error> {
        use std::fs;

        if !Self::path().exists() {
            return Ok(Self::default());
        };

        let http_cache = fs::read_to_string(Self::path())?;
        let http_cache: Self = serde_json::from_str(&http_cache)?;

        Ok(http_cache)
    }

    pub fn save(&self) -> Result<(), Error> {
        use std::fs;

        let http_cache = serde_json::to_string(&self)?;

        fs::write(Self::path(), http_cache)?;

        Ok(())
    }

    fn path() -> PathBuf {
        DATA_DIR.join("asset-cache.json")
    }

    pub fn hash(url: &str) -> String {
        let digest = Sha1::digest(url);
        digest.iter().map(|b| format!("{b:02x}")).collect()
    }

    pub async fn cache_to_disk(
        original_entry: Option<HttpCacheEntry>,
        url: &str,
        preprocess_fn: impl Fn(Bytes) -> Result<Bytes, Error>,
        client: &reqwest::Client,
    ) -> Result<CachedToDisk, Error> {
        let hash = Self::hash(url);
        let path = CACHE_DIR.join(&hash);

        if let Some(entry) = original_entry
            && path.exists()
        {
            let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

            match entry {
                HttpCacheEntry::ETagBased {
                    etag,
                    max_age,
                    received_at,
                } => {
                    if (now - received_at) >= max_age {
                        let new_content_request = client
                            .get(url)
                            .header(header::IF_NONE_MATCH, etag.clone())
                            .send()
                            .await?
                            .error_for_status()?;

                        let received_headers = new_content_request.headers().clone();

                        if new_content_request.status() != StatusCode::NOT_MODIFIED {
                            // content has been modified

                            if let Some(new_etag) = received_headers
                                .get(header::ETAG)
                                .and_then(|v| v.to_str().ok())
                                && let Some(new_max_age) = received_headers
                                    .get(header::CACHE_CONTROL)
                                    .and_then(|v| find_max_age(v.to_str().ok()?))
                            {
                                let bytes = new_content_request.bytes().await?;

                                fs::write(&path, preprocess_fn(bytes)?).await?;

                                return Ok(CachedToDisk {
                                    path,
                                    new_entry: HttpCacheEntry::ETagBased {
                                        etag: new_etag.to_owned(),
                                        max_age: new_max_age,
                                        received_at: now,
                                    },
                                });
                            } else {
                                return Err(Error::Whatever(
                                    "Cache-Control header used for cache control, but ETag or Max-Age not found".into()
                                ));
                            }
                        } else {
                            return Ok(CachedToDisk {
                                path,
                                new_entry: HttpCacheEntry::ETagBased {
                                    etag,
                                    received_at: now,
                                    max_age,
                                },
                            });
                        }
                    }
                }
                HttpCacheEntry::LastModifiedBased {
                    valid_until,
                    last_modified,
                } => {
                    if now >= valid_until {
                        let new_content_request = client
                            .get(url)
                            .header(header::IF_MODIFIED_SINCE, last_modified.clone())
                            .send()
                            .await?
                            .error_for_status()?;

                        let received_headers = new_content_request.headers().clone();

                        if new_content_request.status() != StatusCode::NOT_MODIFIED {
                            // content has been modified

                            if let Some(date) = received_headers
                                .get(header::DATE)
                                .and_then(|v| v.to_str().ok())
                                && let Some(new_last_modified) = received_headers
                                    .get(header::LAST_MODIFIED)
                                    .and_then(|v| v.to_str().ok())
                            {
                                let date_secs =
                                    parse_http_date(date)?.duration_since(UNIX_EPOCH)?.as_secs();
                                let new_last_modified_secs =
                                    parse_http_date(date)?.duration_since(UNIX_EPOCH)?.as_secs();

                                let lifetime = date_secs.saturating_sub(new_last_modified_secs)
                                    / TIME_SINCE_CHANGED_PERCENTAGE;
                                let new_valid_until = date_secs + lifetime;

                                let bytes = new_content_request.bytes().await?;

                                fs::write(&path, preprocess_fn(bytes)?).await?;

                                return Ok(CachedToDisk {
                                    path,
                                    new_entry: HttpCacheEntry::LastModifiedBased {
                                        last_modified: new_last_modified.to_owned(),
                                        valid_until: new_valid_until,
                                    },
                                });
                            } else {
                                return Err(Error::Whatever("Last-Modified header used for cache control, but Date OR Last-Modified header not found".into()));
                            }
                        } else {
                            return Ok(CachedToDisk {
                                path,
                                new_entry: HttpCacheEntry::LastModifiedBased {
                                    last_modified,
                                    valid_until,
                                },
                            });
                        }
                    }
                }
                HttpCacheEntry::AlwaysRefresh => {}
            }
        }

        let new_request = client.get(url).send().await?.error_for_status()?;
        let headers = new_request.headers().clone();

        let entry = if let Some(etag) = headers.get(header::ETAG).and_then(|v| v.to_str().ok())
            && let Some(max_age) = headers
                .get(header::CACHE_CONTROL)
                .and_then(|v| find_max_age(v.to_str().ok()?))
        {
            // use Etag based caching

            let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

            HttpCacheEntry::ETagBased {
                etag: etag.to_owned(),
                max_age,
                received_at: now,
            }
        } else if let Some(last_modified) = headers
            .get(header::LAST_MODIFIED)
            .and_then(|v| v.to_str().ok())
            && let Some(date) = headers.get(header::DATE).and_then(|v| v.to_str().ok())
        {
            // use Last-Modified based caching

            let date_secs = parse_http_date(date)?.duration_since(UNIX_EPOCH)?.as_secs();
            let last_modified_secs = parse_http_date(&last_modified)?
                .duration_since(UNIX_EPOCH)?
                .as_secs();

            let lifetime =
                date_secs.saturating_sub(last_modified_secs) / TIME_SINCE_CHANGED_PERCENTAGE;
            let valid_until = date_secs + lifetime;

            HttpCacheEntry::LastModifiedBased {
                valid_until,
                last_modified: last_modified.to_owned(),
            }
        } else {
            HttpCacheEntry::AlwaysRefresh
        };

        let bytes = new_request.bytes().await?;

        fs::write(&path, preprocess_fn(bytes)?).await?;

        Ok(CachedToDisk {
            path,
            new_entry: entry,
        })
    }

    pub fn evict_all_entries(&self) -> impl Sipper<(), String> + 'static {
        let hashes: Vec<String> = self.0.keys().map(|h| h.to_string()).collect();

        sipper(async move |mut output| {
            for hash in hashes.into_iter() {
                match fs::remove_file(CACHE_DIR.join(&hash)).await {
                    Ok(_) => {}
                    Err(error) => log::warn!("failed to delete HttpCache file: {:?}", error),
                };

                output.send(hash).await;
            }
        })
    }
}

#[derive(Debug, Clone)]
pub struct CachedToDisk {
    pub path: PathBuf,
    pub new_entry: HttpCacheEntry,
}

const TIME_SINCE_CHANGED_PERCENTAGE: u64 = 10;
