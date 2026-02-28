// UI utilities...

use crate::ferris::{CORRO, FERRIS, SillyIcon};
use crate::{App, Message};
use iced::widget::{Space, button, container, row, svg, text};
use iced::{Border, Color, Element, Fill, Font, Theme, font};
use iced_toasts::{Toast, ToastLevel, toast};

pub(crate) fn themed_container(border: bool, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |theme: &Theme| {
        let palette = theme.extended_palette();
        let bg = palette.background.weakest.color;

        container::Style {
            background: Some(iced::Background::Color(bg)),
            border: Border {
                color: if border {
                    palette.background.strongest.color
                } else {
                    Color::TRANSPARENT
                },
                width: if border { 2.0 } else { 0.0 },
                radius: radius.into(),
            },
            text_color: Some(palette.background.weak.text),
            ..Default::default()
        }
    }
}

pub(crate) fn themed_button(
    border: bool,
    radius: f32,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme: &Theme, status: button::Status| {
        let palette = theme.extended_palette();

        let bg = match status {
            button::Status::Active => palette.primary.base.color,
            button::Status::Disabled => palette.primary.weak.color,
            button::Status::Pressed => palette.primary.base.color,
            button::Status::Hovered => palette.primary.strong.color,
        };

        button::Style {
            background: Some(iced::Background::Color(bg)),
            text_color: palette.background.base.color,
            border: iced::Border {
                width: if border { 1.0 } else { 0.0 },
                color: if border {
                    palette.primary.strong.color
                } else {
                    Color::TRANSPARENT
                },
                radius: radius.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}

// helper utilities for text
pub(crate) fn page_title(title: impl ToString) -> Element<'static, Message> {
    text(title.to_string())
        .font(Font {
            family: font::Family::SansSerif,
            weight: font::Weight::Black,
            ..Font::default()
        })
        .size(32.0)
        .into()
}

pub(crate) fn page_title_sized(title: impl ToString, size: f32) -> Element<'static, Message> {
    text(title.to_string())
        .font(Font {
            family: font::Family::SansSerif,
            weight: font::Weight::Black,
            ..Font::default()
        })
        .size(size)
        .into()
}

pub(crate) fn sub_title(title: impl ToString) -> Element<'static, Message> {
    text(title.to_string())
        .font(Font {
            family: font::Family::SansSerif,
            weight: font::Weight::Semibold,
            ..Font::default()
        })
        .size(16.0)
        .into()
}

pub(crate) fn sub_title_sized(title: impl ToString, size: f32) -> Element<'static, Message> {
    text(title.to_string())
        .font(Font {
            family: font::Family::SansSerif,
            weight: font::Weight::Semibold,
            ..Font::default()
        })
        .size(size)
        .into()
}

// App utils
impl App<'_> {
    pub(crate) fn view_sidebar<'a>(&self, element: Element<'a, Message>) -> Element<'a, Message> {
        container(element)
            .style(themed_container(false, 0.0))
            .height(Fill)
            .padding(10)
            .width(150)
            .into()
    }

    pub(crate) fn push_toast(&mut self, t: Toast<Message>) {
        if self.toast_count < 5 {
            self.toast_count += 1;
            self.toasts.push(t);
        }
    }

    pub(crate) fn try_save_settings(&mut self) {
        match self.real_settings.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => self.toasts.push(
                toast(&format!("Failed to save to settings.toml, error: {e}"))
                    .title("RustyLauncher")
                    .level(ToastLevel::Error),
            ),
        }
    }

    pub(crate) fn try_save_accounts(&mut self) {
        match self.account_store.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => self.toasts.push(
                toast(&format!("Failed to save to accounts.dat, error: {e}"))
                    .title("RustyLauncher")
                    .level(ToastLevel::Error),
            ),
        }
    }

    pub(crate) fn create_sidebar_button(
        &self,
        human_readable_text: &str,
        icon: &str,
        message: impl Into<Option<Message>>,
    ) -> Element<'_, Message> {
        button(
            row![
                svg::Svg::new(self.theme_svg(icon)).width(16).height(16),
                text(human_readable_text.to_string()).width(Fill).center(),
                Space::new().width(16)
            ]
            .align_y(iced::Center),
        )
        .width(Fill)
        .on_press_maybe(message.into())
        .style(themed_button(false, 6.0))
        .into()
    }

    pub(crate) fn get_silly_icon(&self) -> Element<'_, Message> {
        let chooser = match self.real_settings.theming.icon {
            SillyIcon::Ferris => FERRIS,
            SillyIcon::Corro => CORRO,
        };

        svg::Svg::new(self.theme_svg(chooser))
            .width(Fill)
            .height(100)
            .into()
    }

    pub(crate) fn base64_to_image_handle(
        &self,
        base64_string: &str,
    ) -> Option<iced::widget::image::Handle> {
        use base64::{Engine, engine::general_purpose};

        let bytes = general_purpose::STANDARD.decode(base64_string).ok()?;

        let img = image::load_from_memory(&bytes).ok()?;
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();

        Some(iced::widget::image::Handle::from_rgba(
            width,
            height,
            rgba.into_raw(),
        ))
    }

    pub(crate) fn spacer(&self) -> Element<'_, Message> {
        // literally just a spacer helper, lol
        Space::new().height(Fill).into()
    }

    pub(crate) fn convert_timestamp(&self, timestamp: &u64) -> String {
        if let Some(cached) = self.cached_timestamps.borrow().get(&timestamp) {
            return cached.clone();
        }

        use chrono::{Local, TimeZone};

        let formatted = Local
            .timestamp_opt(*timestamp as i64, 0)
            .single()
            .map(|dt| dt.format("%d-%m-%Y %H:%M:%S").to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        self.cached_timestamps
            .borrow_mut()
            .insert(*timestamp, formatted.clone());

        formatted
    }
}
