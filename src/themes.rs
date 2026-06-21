use std::path::Path;

use crate::error::Localizable;
use iced::Color;
use iced::Theme;
use iced::theme::palette::Seed;
use iced::widget::svg;
use serde::{Deserialize, Serialize};
use snafu::prelude::*;
use std::sync::LazyLock;

#[derive(Debug, Deserialize)]
pub struct ThemeFile {
    pub name: String,
    pub background: (f32, f32, f32, f32),
    pub text: (f32, f32, f32, f32),
    pub primary: (f32, f32, f32, f32),
    pub success: (f32, f32, f32, f32),
    pub warning: (f32, f32, f32, f32),
    pub danger: (f32, f32, f32, f32),
}

pub fn color_map((r, g, b, a): (f32, f32, f32, f32)) -> Color {
    Color::from_rgba(r, g, b, a)
}

#[derive(Debug, Snafu)]
pub enum ThemeError {
    #[snafu(display("No file picked!"))]
    NoHandleError,
    #[snafu(display("io error: {}", source.localize()))]
    IoError { source: std::io::Error },
    #[snafu(display("ron parsing error: {source}"))]
    RonError { source: ron::de::SpannedError },
    #[snafu(display("utf8 error: {source}"))]
    Utf8Error { source: std::string::FromUtf8Error },
}

type ThemeResult<T> = Result<T, ThemeError>;

impl ThemeFile {
    pub fn convert(&self) -> Theme {
        let palette = Seed {
            background: color_map(self.background),
            text: color_map(self.text),
            primary: color_map(self.primary),
            success: color_map(self.success),
            warning: color_map(self.warning),
            danger: color_map(self.danger),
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

        if !path.extension().is_some_and(|ext| ext == "ron") {
            spdlog::warn!("wrong file extension detected in themes folder: {:?}", path);
            continue;
        }

        let read = std::fs::read_to_string(&path).context(IoSnafu)?;
        themes.push(
            ron::from_str::<ThemeFile>(&read)
                .context(RonSnafu)?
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

    let theme_file: ThemeFile = ron::from_str(&read).context(RonSnafu)?;

    let theme = theme_file.convert();

    let dest = data_path.join("themes").join(path.file_name());

    std::fs::copy(path.path(), &dest).context(IoSnafu)?;

    Ok(theme)
}

// ferris and stuff idk

pub const BLOBCAT: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/blobcat.svg")));
pub const BLOBCAT_HISS: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/blobcat_hiss.svg")));
pub const FERRIS: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/ferris.svg")));
pub const FERRIS_EYES: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/ferris_eyes.svg")));

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
pub enum SillyIcon {
    Ferris,
    Blobcat,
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
