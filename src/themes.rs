use std::sync::LazyLock;

use crate::{THEMES_DIR, error::Error};
use serde::{Deserialize, Serialize};

use iced::{
    Color, Fill, Theme, Widget,
    theme::palette::Seed,
    widget::{space, svg},
};

#[derive(Debug, Deserialize)]
pub struct FileColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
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
    Color::from_rgba8(color.r, color.g, color.b, color.a)
}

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

pub fn load_custom_themes() -> Result<Vec<Theme>, Error> {
    let mut themes = Vec::new();

    let entries = std::fs::read_dir(&*THEMES_DIR)?;

    for entry in entries.flatten() {
        let path = entry.path();

        if path.extension().is_none_or(|ext| ext != "toml") {
            log::warn!("wrong file extension detected in themes folder: {:?}", path);
            continue;
        }

        let read = std::fs::read_to_string(&path)?;
        themes.push(toml::from_str::<ThemeFile>(&read)?.convert());
    }

    Ok(themes)
}

// ferris and stuff idk

pub static BLOBCAT: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/blobcat.svg")));
pub static FERRIS: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../assets/mascot/ferris.svg")));

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
pub enum SillyIcon {
    Ferris,
    Blobcat,
}

impl SillyIcon {
    pub const ALL: [SillyIcon; 2] = [SillyIcon::Ferris, SillyIcon::Blobcat];
}

impl std::fmt::Display for SillyIcon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub fn display_silly_icon<'a, Message>(icon: &Option<SillyIcon>) -> impl Widget<Message>
where
    Message: 'a + Clone,
{
    if let Some(icon) = icon {
        svg(match icon {
            SillyIcon::Ferris => FERRIS.clone(),
            SillyIcon::Blobcat => BLOBCAT.clone(),
        })
        .height(100)
        .width(Fill)
        .style(|theme: &Theme, _: svg::Status| svg::Style {
            color: Some(theme.palette().background.stronger.color),
        })
        .boxed()
    } else {
        space().height(100).width(Fill).boxed()
    }
}
