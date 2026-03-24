use iced::Color;
use iced::Theme;
use iced::theme::Palette;
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct ThemeFile {
    pub name: String,
    pub background: String,
    pub text: String,
    pub primary: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
}

fn parse_hex(hex: &str) -> Option<Color> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color::from_rgb8(r, g, b))
}

impl ThemeFile {
    pub fn to_theme(&self) -> Option<Theme> {
        let palette = Palette {
            background: parse_hex(&self.background)?,
            text: parse_hex(&self.text)?,
            primary: parse_hex(&self.primary)?,
            success: parse_hex(&self.success)?,
            warning: parse_hex(&self.warning)?,
            danger: parse_hex(&self.danger)?,
        };
        Some(Theme::custom(self.name.clone(), palette))
    }
}

pub fn load_custom_themes(data_path: &Path) -> Vec<Theme> {
    let themes_dir = data_path.join("themes");
    let mut themes = Vec::new();

    let entries = match std::fs::read_dir(&themes_dir) {
        Ok(e) => e,
        Err(_) => return themes,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "toml") {
            match std::fs::read_to_string(&path) {
                Ok(content) => match toml::from_str::<ThemeFile>(&content) {
                    Ok(theme_file) => {
                        if let Some(theme) = theme_file.to_theme() {
                            themes.push(theme);
                        } else {
                            tracing::warn!(?path, "invalid hex colors");
                        }
                    }
                    Err(e) => tracing::warn!(path = ?path, error = ?e, "Ffailed to parse theme"),
                },
                Err(e) => tracing::warn!(path = ?path, error = ?e, "failed to read theme"),
            }
        }
    }

    themes
}

pub fn import_theme(data_path: &Path) -> Option<Theme> {
    use native_dialog::DialogBuilder;

    let path = DialogBuilder::file()
        .add_filter("Theme", &["toml"])
        .open_single_file()
        .show()
        .ok()??;

    let content = std::fs::read_to_string(&path).ok()?;
    let theme_file: ThemeFile = toml::from_str(&content).ok()?;
    let theme = theme_file.to_theme()?;

    // Copy to themes dir
    let dest = data_path.join("themes").join(path.file_name()?);
    let _ = std::fs::copy(&path, &dest);

    Some(theme)
}
