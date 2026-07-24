// UI utilities...

use std::path::Path;

use crate::fl;
use crate::io::IoResult;
use crate::widgets::toast::Toast;

use crate::accounts::Account;
use crate::instances::Instance;
use crate::themes::{BLOBCAT, BLOBCAT_HISS, FERRIS, FERRIS_EYES, SillyIcon};
use crate::{App, Message};
use iced::widget::{Space, mouse_area, svg};
use iced::{Element, Fill, Font, Theme, time};

pub const PAGE_TITLE_SIZE: f32 = 32.0;
pub const SUB_TITLE_SIZE: f32 = 16.0;
pub const SECTION_HEADER_SIZE: f32 = 18.0;
pub const SMOL_TEXT_SIZE: f32 = 12.0;

pub const PAGE_PADDING: f32 = 10.0;
pub const PAGE_SPACING: f32 = 10.0;
pub const FORM_SPACING: f32 = 8.0;
pub const TIGHT_SPACING: f32 = 4.0;

pub const SPINNER_LG_SIZE: f32 = 64.0;
pub const SPINNER_LG_BAR: f32 = 4.0;

pub const SCROLLABLE_SPACING: f32 = 6.0;

pub(crate) fn decode_png(bytes: &[u8]) -> anyhow::Result<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)?;
    let rgba = img.to_rgba8();
    Ok((rgba.width(), rgba.height(), rgba.into_raw()))
}

pub enum GenericLoadable<T, E> {
    NotAsked,
    Loading,
    Failed(E),
    Loaded(T),
}

impl<T, E> GenericLoadable<T, E> {
    pub fn not_asked(&self) -> bool {
        matches!(&self, GenericLoadable::NotAsked)
    }

    pub fn is_loading(&self) -> bool {
        matches!(&self, GenericLoadable::Loading)
    }

    pub fn error(&self) -> Option<&E> {
        if let GenericLoadable::Failed(e) = self {
            Some(e)
        } else {
            None
        }
    }

    pub fn maybe_get(&self) -> Option<&T> {
        if let GenericLoadable::Loaded(v) = self {
            Some(v)
        } else {
            None
        }
    }

    pub fn maybe_get_mut(&mut self) -> Option<&mut T> {
        if let GenericLoadable::Loaded(v) = self {
            Some(v)
        } else {
            None
        }
    }
}

// App utils
impl App {
    pub(crate) fn try_save_accounts(&mut self) {
        match self.account_store.save(&self.data_path) {
            Ok(_) => {}
            Err(e) => {
                spdlog::error!("failed to save account store: {:?}", e);
                self.toaster.push(Toast::error(fl!(
                    "try-save-account-data",
                    error = format!("{e:#}")
                )));
            }
        }
    }

    pub(crate) fn update_cached_instance(
        &mut self,
        id: &usize,
        f: impl FnOnce(&mut Instance) -> IoResult<()>,
    ) {
        if let Some(instance) = self
            .cached_instances
            .maybe_get_mut()
            .and_then(|c| c.get_mut(id))
        {
            if let Err(e) = f(instance) {
                spdlog::warn!("failed to update cached instance: {:?}", e);
                self.toaster.push(Toast::error(fl!(
                    "inst-cache-update-fail",
                    name = instance.metadata.display_name.as_str(),
                    error = e.to_string()
                )));
            }
        }
    }

    pub(crate) fn update_cached_instance_path(
        &mut self,
        path: &Path,
        f: impl FnOnce(&mut Instance) -> IoResult<()>,
    ) {
        if let Some((_, instance)) = self
            .cached_instances
            .maybe_get_mut()
            .and_then(|c| c.iter_mut().find(|(_, i)| i.path == path))
        {
            if let Err(e) = f(instance) {
                spdlog::warn!("failed to update cached instance: {:?}", e);

                self.toaster.push(Toast::error(fl!(
                    "inst-cache-update-fail",
                    name = instance.metadata.display_name.as_str(),
                    error = e.to_string()
                )));
            }
        }
    }

    pub(crate) fn get_silly_icon(&self) -> Element<'_, Message> {
        let chooser = match self.settings.appearance.icon {
            SillyIcon::Ferris => FERRIS.clone(),
            SillyIcon::Blobcat => BLOBCAT.clone(),
            SillyIcon::None => return Space::new().height(100).width(Fill).into(),
        };
        let val = self.ferry_anim.interpolate(1.0, 0.0, time::Instant::now());

        mouse_area(
            svg::Svg::new(chooser)
                .width(Fill)
                .height(100)
                .opacity(val)
                .style(|theme: &Theme, _| svg::Style {
                    color: Some(theme.palette().background.stronger.color),
                }),
        )
        .on_enter(Message::FerryToggle(true))
        .on_exit(Message::FerryToggle(false))
        .into()
    }

    pub(crate) fn get_thinking_icon(&self, width: f32, height: f32) -> Element<'_, iced::Never> {
        let chooser = match self.settings.appearance.icon {
            SillyIcon::Ferris => FERRIS_EYES.clone(),
            SillyIcon::Blobcat => BLOBCAT_HISS.clone(),
            SillyIcon::None => return crate::icons::question().size(64.0).into(),
        };

        svg(chooser)
            .width(width)
            .height(height)
            .style(|theme: &Theme, _| svg::Style {
                color: Some(theme.palette().background.stronger.color),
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

    pub(crate) fn active_account(&self) -> Option<&Account> {
        let uuid = self.account_store.active_account.as_deref()?;
        self.account_store.accounts.iter().find(|a| a.uuid == uuid)
    }

    pub(crate) fn monospace_font(&self) -> Font {
        match self.settings.logging_family() {
            Some(f) => Font::with_family(*f),
            None => Font::MONOSPACE,
        }
    }
}
