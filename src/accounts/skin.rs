use anyhow::Context;
use base64::{Engine, engine::general_purpose};
use serde::{Deserialize, Serialize};

pub fn crop_head(skin_bytes: &[u8]) -> anyhow::Result<String> {
    let img = image::load_from_memory_with_format(skin_bytes, image::ImageFormat::Png)?;

    let face = img.crop_imm(8, 8, 8, 8);
    let hat = img.crop_imm(40, 8, 8, 8);

    let mut head = face.to_rgba8();
    image::imageops::overlay(&mut head, &hat.to_rgba8(), 0, 0);

    let resized = image::imageops::resize(&head, 64, 64, image::imageops::FilterType::Nearest);

    let mut buf = Vec::new();
    resized.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)?;

    Ok(general_purpose::STANDARD.encode(&buf))
}

// These are just PNGs
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Skin {
    pub head: String,
}

impl Skin {
    pub async fn from_ely(username: &str) -> anyhow::Result<Self> {
        let skin_texture_data =
            reqwest::get(format!("https://skinsystem.ely.by/textures/{username}"))
                .await
                .with_context(|| {
                    format!("Failed to fetch skin addresses for Ely.by skin {username}")
                })?;

        if skin_texture_data.status().as_u16() == 204 {
            // Not Found :(
            anyhow::bail!("No textures found for {username} :(")
        }

        let textures: serde_json::Value = skin_texture_data.json().await?;
        let skin_url = textures["SKIN"]["url"]
            .as_str()
            .context("SKIN url not found in textures")?;

        let skin_bytes = reqwest::get(skin_url)
            .await?
            .error_for_status()
            .context("Failed to fetch SKIN texture")?
            .bytes()
            .await
            .context("Failed to read SKIN texture bytes")?;

        let head = crop_head(&skin_bytes)?;

        Ok(Self { head: head })
    }

    // we require the profile from mojang
    pub async fn from_mojang(profile: &serde_json::Value) -> anyhow::Result<Self> {
        let skin_url = profile["skins"][0]["url"]
            .as_str()
            .context("No skin URL in MC profile")?;

        let skin_bytes = reqwest::get(skin_url)
            .await?
            .error_for_status()
            .context("Failed to fetch Mojang SKIN texture")?
            .bytes()
            .await
            .context("Failed to read Mojang SKIN texture bytes")?;

        let head = crop_head(&skin_bytes)?;

        Ok(Self { head: head })
    }
}
