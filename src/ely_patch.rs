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

#[derive(Debug, Clone, Deserialize)]
pub struct AuthlibInjector {
    pub url: String,
    pub sha256: String,
    pub arguments: Vec<String>,
    pub server: String,
}

pub const AUTHLIB_INJECTOR_URL: &str = formatcp!("{META_SERVER}/moe.yushi.authlib-injector.json");

pub fn get_authlib_injector_entry(authlib_injector: &AuthlibInjector) -> DownloadEntry {
    DownloadEntry::File {
        url: authlib_injector.url.clone(),
        path: LIBRARIES_DIR.join(authlib_injector_path()),
        checksum: Some(Checksum::Sha256(authlib_injector.sha256.clone())),
        #[cfg(unix)]
        executable: false,
    }
}

pub fn authlib_injector_path() -> String {
    maven_to_path("moe.yushi:authlibinjector:latest")
}
