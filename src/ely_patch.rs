use crate::{
    LIBRARIES_DIR, META_SERVER,
    download_streamer::{Checksum, DownloadEntry},
    error::Error,
    mojang::maven_to_path,
};
use const_format::formatcp;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct PatchedVersion {
    pub version: String,
    pub url: String,
    pub sha512: String,
}

pub const PATCH_URL: &str = formatcp!("{META_SERVER}/by.ely.authlib.json");

pub fn get_entry_for_authlib(
    authlib_version: &str,
    patched_versions: &[PatchedVersion],
) -> Result<DownloadEntry, Error> {
    let Some(patch) = patched_versions
        .iter()
        .find(|patch| patch.version == authlib_version)
    else {
        return Err(Error::Whatever(format!(
            "no ely.by patch for {authlib_version} found"
        )));
    };

    Ok(DownloadEntry::File {
        url: patch.url.clone(),
        path: LIBRARIES_DIR.join(ely_authlib_path(authlib_version)),
        checksum: Some(Checksum::Sha512(patch.sha512.clone())),
        #[cfg(unix)]
        executable: false,
    })
}

pub fn ely_authlib_path(version: &str) -> String {
    maven_to_path(&format!("by.ely:authlib:{version}"))
}

#[derive(Deserialize)]
pub struct AuthlibInjectorLatest {
    pub download_url: String,
    pub checksums: AuthlibInjectorChecksums,
}

#[derive(Deserialize)]
pub struct AuthlibInjectorChecksums {
    pub sha256: String,
}

const AUTHLIB_INJECTOR_LATEST_URL: &str = "https://authlib-injector.yushi.moe/artifact/latest.json";
pub const AUTHLIB_INJECTOR_SERVER: &str = "https://account.ely.by/api/authlib-injector";

pub async fn get_authlib_injector_entry(client: &reqwest::Client) -> Result<DownloadEntry, Error> {
    let latest: AuthlibInjectorLatest = client
        .get(AUTHLIB_INJECTOR_LATEST_URL)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Ok(DownloadEntry::File {
        url: latest.download_url.clone(),
        path: LIBRARIES_DIR.join(authlib_injector_path()),
        checksum: Some(Checksum::Sha256(latest.checksums.sha256.clone())),
        #[cfg(unix)]
        executable: false,
    })
}

pub fn authlib_injector_path() -> String {
    maven_to_path("moe.yushi:authlibinjector:latest")
}
