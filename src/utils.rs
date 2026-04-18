// UI utilities...

use crate::fl;
use std::path::Path;

use crate::accounts::base::Account;
use crate::icons::Icon;
use crate::instances::Instance;
use crate::themes::{BOBCAT, BOBCAT_HISS, CUDDLY_FERRIS, FERRIS_EYES, SillyIcon};
use crate::{App, Message};
use iced::widget::text::Ellipsis;
use iced::widget::{Button, Space, button, container, mouse_area, row, svg, text};
use iced::{Border, Color, Element, Fill, Theme, time};
use iced_toaster::error_toast;

pub(crate) fn themed_container(border: bool, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |theme: &Theme| {
        let palette = theme.palette();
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

// // helper utilities for text
// // wrap in a mod for dead code, some of these are unused...
// // Removed old font stuff, caused the fonts to be weird on some OS's.
// #[allow(dead_code)]
// pub mod ui_utils {
//     use crate::Message;
//     use iced::{Element, widget::text};
//     pub(crate) fn page_title(title: impl ToString) -> Element<'static, Message> {
//         text(title.to_string()).size(32.0).into()
//     }

//     pub(crate) fn page_title_sized(title: impl ToString, size: f32) -> Element<'static, Message> {
//         text(title.to_string()).size(size).into()
//     }

//     pub(crate) fn sub_title(title: impl ToString) -> Element<'static, Message> {
//         text(title.to_string()).size(16.0).into()
//     }

//     pub(crate) fn sub_title_sized(title: impl ToString, size: f32) -> Element<'static, Message> {
//         text(title.to_string()).size(size).into()
//     }
// }

pub const PAGE_TITLE_SIZE: f32 = 32.0;
pub const SUB_TITLE_SIZE: f32 = 16.0;
pub const SECTION_HEADER_SIZE: f32 = 18.0;

pub const PAGE_PADDING: f32 = 10.0;
pub const PAGE_SPACING: f32 = 10.0;
pub const FORM_SPACING: f32 = 8.0;
pub const TIGHT_SPACING: f32 = 4.0;

pub const SPINNER_SM_SIZE: f32 = 32.0;
pub const SPINNER_SM_BAR: f32 = 2.0;
pub const SPINNER_MD_SIZE: f32 = 48.0;
pub const SPINNER_MD_BAR: f32 = 3.5;
pub const SPINNER_LG_SIZE: f32 = 64.0;
pub const SPINNER_LG_BAR: f32 = 4.0;

pub(crate) fn decode_png(bytes: &[u8]) -> anyhow::Result<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)?;
    let rgba = img.to_rgba8();
    Ok((rgba.width(), rgba.height(), rgba.into_raw()))
}

// // For i18n, so Iced's buttons don't get angry
// pub(crate) fn tr(key: &str) -> iced::widget::Text<'static> {
//     iced::widget::text(t!(key).to_string())
// }

// // For i18n, when you need an owned String (e.g. text_input placeholders)
// pub(crate) fn trs(key: &str) -> String {
//     t!(key).to_string()
// }

// App utils
impl App {
    pub(crate) fn view_sidebar<'a>(&self, element: Element<'a, Message>) -> Element<'a, Message> {
        container(
            container(element)
                .style(container::bordered_box)
                .height(Fill)
                .padding(10)
                .width(180),
        )
        .padding(8)
        .into()
    }

    pub(crate) fn try_save_settings(&mut self) {
        match self.settings.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => {
                tracing::error!(?e, "failed to save settings");
                self.toaster.push(error_toast!(fl!(
                    "try-save-settings",
                    error = format!("{e:#}")
                )));
            }
        }
    }

    pub(crate) fn try_save_accounts(&mut self) {
        match self.account_store.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => {
                tracing::error!(?e, "failed to save accounts");
                self.toaster.push(error_toast!(fl!(
                    "try-save-account-data",
                    error = format!("{e:#}")
                )));
            }
        }
    }

    pub(crate) fn update_cached_instance(&mut self, path: &Path, f: impl FnOnce(&mut Instance)) {
        if let Some(ref mut instances) = self.cached_instances
            && let Some(cached) = instances.iter_mut().find(|i| i.path == path)
        {
            f(cached);
        }
    }

    pub(crate) fn create_sidebar_button(
        &self,
        human_readable_text: impl ToString,
        icon: Icon,
        message: impl Into<Option<Message>>,
    ) -> Button<'static, Message> {
        button(
            row![
                icon.size(16.0),
                text(human_readable_text.to_string()) // ellipsized text, just in case
                    .width(Fill)
                    .ellipsis(Ellipsis::End)
                    .center(),
            ]
            .align_y(iced::Center),
        )
        .width(Fill)
        .on_press_maybe(message.into())
    }

    pub(crate) fn get_silly_icon(&self) -> Element<'_, Message> {
        let chooser = match self.settings.theming.icon {
            SillyIcon::Ferris => CUDDLY_FERRIS.clone(),
            SillyIcon::Blobcat => BOBCAT.clone(),
            SillyIcon::None => return Space::new().height(100).width(Fill).into(),
        };
        let val = self
            .ferry_anim
            .interpolate_with(|val| val, time::Instant::now());

        mouse_area(
            svg::Svg::new(chooser)
                .width(Fill)
                .height(100)
                .opacity(val)
                .style(|theme: &Theme, _| svg::Style {
                    color: Some(theme.palette().background.neutral.color),
                }),
        )
        .on_enter(Message::FerryToggle(true))
        .on_exit(Message::FerryToggle(false))
        .into()
    }

    pub(crate) fn get_thinking_icon(&self) -> Element<'_, Message> {
        let chooser = match self.settings.theming.icon {
            SillyIcon::Ferris => FERRIS_EYES.clone(),
            SillyIcon::Blobcat => BOBCAT_HISS.clone(),
            SillyIcon::None => return crate::icons::question().size(64.0).into(),
        };

        svg::Svg::new(chooser)
            .width(64)
            .height(64)
            .style(|theme: &Theme, _| svg::Style {
                color: Some(theme.palette().background.neutral.color),
            })
            .into()
    }

    pub(crate) fn base64_to_image_handle(
        &self,
        base64_string: &str,
    ) -> Option<iced::widget::image::Handle> {
        let cache = self.base64_cache.borrow();
        if let Some(handle) = cache.get(base64_string) {
            return Some(handle.clone());
        };
        drop(cache);

        use base64::{Engine, engine::general_purpose};
        let bytes = general_purpose::STANDARD.decode(base64_string).ok()?;
        let (width, height, rgba) = decode_png(&bytes).ok()?;
        let handle = iced::widget::image::Handle::from_rgba(width, height, rgba);
        self.base64_cache
            .borrow_mut()
            .insert(base64_string.to_owned(), handle.clone());
        Some(handle)
    }

    pub(crate) fn all_themes(&self) -> Vec<Theme> {
        let mut themes: Vec<Theme> = Theme::ALL.to_vec();
        themes.extend(self.custom_themes.clone());
        themes
    }

    pub(crate) fn spacer(&self) -> Element<'_, Message> {
        // literally just a spacer helper, lol
        Space::new().height(Fill).into()
    }

    pub(crate) fn active_account(&self) -> Option<&Account> {
        let uuid = self.account_store.active_account.as_deref()?;
        self.account_store.accounts.iter().find(|a| a.uuid == uuid)
    }
}
