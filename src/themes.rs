use std::path::Path;

use iced::Color;
use iced::Theme;
use iced::theme::palette::Seed;
use serde::Deserialize;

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

pub fn load_custom_themes(data_path: &Path) -> Vec<Theme> {
    let themes_dir = data_path.join("themes");
    let mut themes = Vec::new();

    let entries = match std::fs::read_dir(themes_dir) {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(?e, "failed to read custom themes");
            return themes;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();

        if !path.extension().is_some_and(|ext| ext == "ron") {
            tracing::warn!(?path, "wrong file extension detected in themes folder");
            continue;
        }

        match std::fs::read_to_string(&path) {
            Ok(s) => {
                if let Ok(theme) = ron::from_str::<ThemeFile>(&s) {
                    themes.push(theme.convert());
                }
            }
            Err(e) => {
                tracing::warn!(?path, ?e, "failed to read theme file");
                continue;
            }
        }
    }

    themes
}

pub fn import_theme(data_path: &Path) -> Option<Theme> {
    use native_dialog::DialogBuilder;

    let path = DialogBuilder::file()
        .add_filter("Theme", ["ron"])
        .open_single_file()
        .show()
        .ok()??;

    let read = match std::fs::read_to_string(&path) {
        Ok(h) => h,
        Err(e) => {
            tracing::warn!(?e, ?path, "failed to read theme file");
            return None;
        }
    };

    let theme_file: ThemeFile = match ron::from_str(&read) {
        Ok(h) => h,
        Err(e) => {
            tracing::warn!(?e, ?path, "failed to parse theme file");
            return None;
        }
    };

    let theme = theme_file.convert();

    let dest = data_path.join("themes").join(path.file_name()?);
    let _ = match std::fs::copy(&path, &dest) {
        Ok(_) => {}
        Err(e) => {
            tracing::warn!(?e, ?path, "failed to copy theme file");
            return None;
        }
    };

    Some(theme)
}
