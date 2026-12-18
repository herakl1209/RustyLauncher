use crate::{
    LIBRARIES_DIR,
    download_streamer::{Checksum, DownloadEntry},
    error::Error,
    mojang::{Library, LibraryDownloads, maven_to_path},
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct PatchedVersionList {
    versions: Vec<PatchVersion>,
}

#[derive(Deserialize)]
pub struct PatchVersion {
    version: String,
}

pub const PATCH_BASE_URL: &str = "https://elyprismlauncher.github.io/meta/v1/by.ely.authlib";

// pub async fn get_patched_versions(client: &reqwest::Client) -> Result<Vec<String>, Error> {
//     Ok(client
//         .get(PATCH_BASE_URL)
//         .send()
//         .await?
//         .error_for_status()?
//         .json::<PatchedVersionList>()
//         .await?
//         .versions
//         .into_iter()
//         .map(|version| version.version)
//         .collect())
// }

pub fn get_patched_versions(version_list: PatchedVersionList) -> Vec<String> {
    version_list
        .versions
        .into_iter()
        .map(|version| version.version)
        .collect()
}

#[derive(Deserialize)]
struct Patch {
    libraries: Vec<Library>,
}

pub async fn get_entry_for_authlib(
    authlib_version: &str,
    client: &reqwest::Client,
) -> Result<DownloadEntry, Error> {
    let patch: Patch = client
        .get(format!("{PATCH_BASE_URL}/{authlib_version}.json"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let Some(Library {
        downloads:
            Some(LibraryDownloads {
                artifact: Some(artifact),
                ..
            }),
        ..
    }) = patch.libraries.into_iter().next()
    else {
        return Err(Error::Whatever(format!(
            "Ely.by patch for {authlib_version} doesn't have/has an invalid library"
        )));
    };

    Ok(DownloadEntry::File {
        url: artifact.url,
        path: LIBRARIES_DIR.join(ely_authlib_path(authlib_version)),
        checksum: Some(Checksum::Sha1(artifact.sha1)),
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
