use std::{path::Path, sync::LazyLock};

use crate::{error::Localizable, fl};
use serde::{Deserialize, Serialize};
use snafu::prelude::*;

use iced::{Color, Theme, theme::palette::Seed, widget::svg};

#[derive(Debug, Deserialize)]
pub struct FileColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[derive(Debug, Deserialize)]
pub struct ThemeFile {
    pub name: String,
    pub background: FileColor,
    pub text: FileColor,
    pub primary: FileColor,
    pub success: FileColor,
    pub warning: FileColor,
    pub danger: FileColor,
}

pub fn color_map(color: &FileColor) -> Color {
    Color::from_rgba(color.r, color.g, color.b, color.a)
}

#[derive(Debug, Snafu)]
pub enum ThemeError {
    #[snafu(display("{}", fl!("no-file-picked-error")))]
    NoHandleError,
    #[snafu(display("{}", source.localize()))]
    IoError { source: std::io::Error },
    #[snafu(display("{}", fl!("toml-de-error", error = source.message())))]
    TomlError { source: toml::de::Error },
    #[snafu(display("utf8 error: {source}"))]
    Utf8Error { source: std::string::FromUtf8Error },
}

type ThemeResult<T> = Result<T, ThemeError>;

impl ThemeFile {
    pub fn convert(&self) -> Theme {
        let palette = Seed {
            background: color_map(&self.background),
            text: color_map(&self.text),
            primary: color_map(&self.primary),
            success: color_map(&self.success),
            warning: color_map(&self.warning),
            danger: color_map(&self.danger),
        };

        Theme::custom(self.name.clone(), palette)
    }
}

pub fn load_custom_themes(data_path: &Path) -> ThemeResult<Vec<Theme>> {
    let themes_dir = data_path.join("themes");
    let mut themes = Vec::new();

    let entries = std::fs::read_dir(themes_dir).context(IoSnafu)?;

    for entry in entries.flatten() {
        let path = entry.path();

        if path.extension().is_none_or(|ext| ext != "toml") {
            spdlog::warn!("wrong file extension detected in themes folder: {:?}", path);
            continue;
        }

        let read = std::fs::read_to_string(&path).context(IoSnafu)?;
        themes.push(
            toml::from_str::<ThemeFile>(&read)
                .context(TomlSnafu)?
                .convert(),
        );
    }

    Ok(themes)
}

pub async fn import_theme(data_path: &Path) -> ThemeResult<Theme> {
    use rfd::AsyncFileDialog;

    let path = AsyncFileDialog::new()
        .add_filter("Theme", &["ron"])
        .pick_file()
        .await
        .context(NoHandleSnafu)?;

    let read = String::from_utf8(path.read().await).context(Utf8Snafu)?;

    let theme_file: ThemeFile = toml::from_str(&read).context(TomlSnafu)?;

    let theme = theme_file.convert();

    let dest = data_path.join("themes").join(path.file_name());

    std::fs::copy(path.path(), &dest).context(IoSnafu)?;

    Ok(theme)
}

// ferris and stuff idk

pub static BLOBCAT: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/blobcat.svg")));
pub static BLOBCAT_HISS: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/blobcat_hiss.svg")));
pub static FERRIS: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/ferris.svg")));
pub static FERRIS_EYES: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/ferris_eyes.svg")));

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Default)]
pub enum SillyIcon {
    Ferris,
    Blobcat,
    #[default]
    None,
}

impl SillyIcon {
    pub const ALL: [SillyIcon; 3] = [SillyIcon::Ferris, SillyIcon::Blobcat, SillyIcon::None];
}

impl std::fmt::Display for SillyIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
