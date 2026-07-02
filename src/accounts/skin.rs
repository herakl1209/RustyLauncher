use super::{ImageSnafu, NetworkSnafu, OAuthResult, msa::MsaProfile};
use base64::{Engine, engine::general_purpose};
use serde::{Deserialize, Serialize};
use snafu::prelude::*;

pub fn crop_head(skin_bytes: &[u8]) -> OAuthResult<String> {
    let img = image::load_from_memory_with_format(skin_bytes, image::ImageFormat::Png)
        .context(ImageSnafu)?;

    let face = img.crop_imm(8, 8, 8, 8);
    let hat = img.crop_imm(40, 8, 8, 8);

    let mut head = face.to_rgba8();
    image::imageops::overlay(&mut head, &hat.to_rgba8(), 0, 0);

    let resized = image::imageops::resize(&head, 64, 64, image::imageops::FilterType::Nearest);

    let mut buf = Vec::new();
    resized
        .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .context(ImageSnafu)?;

    Ok(general_purpose::STANDARD.encode(&buf))
}

// These are just PNGs
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Skin {
    pub head: String,
}

const ELY_SKIN_URL: &str = "https://skinsystem.ely.by/skins";

impl Skin {
    pub async fn from_ely(username: &str) -> OAuthResult<Self> {
        let skin_bytes = reqwest::get(format!("{ELY_SKIN_URL}/{username}.png"))
            .await
            .context(NetworkSnafu)?
            .error_for_status()
            .context(NetworkSnafu)?
            .bytes()
            .await
            .context(NetworkSnafu)?;

        let head = crop_head(&skin_bytes)?;

        Ok(Self { head })
    }

    // we require the profile from mojang
    pub async fn from_mojang(profile: &MsaProfile) -> OAuthResult<Self> {
        let Some(skin) = profile.skins.first() else {
            whatever!("no skins available")
        };

        let skin_bytes = reqwest::get(&skin.url)
            .await
            .context(NetworkSnafu)?
            .error_for_status()
            .context(NetworkSnafu)?
            .bytes()
            .await
            .context(NetworkSnafu)?;

        let head = crop_head(&skin_bytes)?;

        Ok(Self { head })
    }
}
