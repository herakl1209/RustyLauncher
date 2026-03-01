use serde::{Deserialize, Serialize};

// VM here stands for Version Manifest

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum VersionType {
    Release,
    Snapshot,
    OldAlpha,
    OldBeta,
}

impl std::fmt::Display for VersionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VersionType::Release => write!(f, "Release"),
            VersionType::Snapshot => write!(f, "Snapshot"),
            VersionType::OldAlpha => write!(f, "Alpha"),
            VersionType::OldBeta => write!(f, "Beta"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct LatestVM {
    pub release: String,
    pub snapshot: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionVM {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: VersionType,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub(crate) struct VersionManifest {
    pub latest: LatestVM,
    pub versions: Vec<VersionVM>,
}

pub(crate) fn fetch_version_manifest() -> anyhow::Result<VersionManifest> {
    Ok(
        ureq::get("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json")
            .call()?
            .body_mut()
            .read_json()?,
    )
}
