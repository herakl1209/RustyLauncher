use crate::ferris::{CORRO, FERRIS, SillyIcon, themed_svg};
use crate::{App, Message};
use iced::widget::{Space, button, container, svg, text};
use iced::{Color, Element, Fill, Font, Theme, font};

pub(crate) fn themed_container(
    multiplier: f32,
    border: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |theme: &Theme| {
        let palette = theme.palette();
        container::Style {
            background: Some(iced::Background::Color(Color::from_rgb(
                palette.background.r * multiplier,
                palette.background.g * multiplier,
                palette.background.b * multiplier,
            ))),
            border: iced::Border {
                color: if border {
                    palette.primary
                } else {
                    Color::TRANSPARENT
                },
                width: if border { 1.0 } else { 0.0 },
                radius: 6.0.into(),
            },
            text_color: Some(palette.text),
            ..Default::default()
        }
    }
}

// helper utilities for consistency and cleaner code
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

impl App<'_> {
    pub(crate) fn view_sidebar<'a>(&self, element: Element<'a, Message>) -> Element<'a, Message> {
        container(element)
            .style(themed_container(0.8, false))
            .height(Fill)
            .padding(10)
            .width(150)
            .into()
    }

    pub(crate) fn create_sidebar_button(
        &self,
        human_readable_text: &str,
        message: impl Into<Option<Message>>,
    ) -> Element<'_, Message> {
        button(text(human_readable_text.to_string()).center().width(Fill))
            .width(Fill)
            .on_press_maybe(message.into())
            .into()
    }

    pub(crate) fn get_silly_icon(&self) -> Element<'_, Message> {
        let palette = self.theme().palette();
        let (chooser, dark) = match self.real_settings.theming.icon {
            SillyIcon::Ferris => (FERRIS, false),
            SillyIcon::Corro => (CORRO, true),
        };

        svg::Svg::new(themed_svg(chooser, palette.primary, dark))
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
