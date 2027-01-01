use super::Message;
use crate::{
    download_streamer::{DownloadFailure, DownloadRequest},
    fl,
    modrinth::ModrinthProjectType,
    stylefns::{
        DIALOG_PADDING, PAGE_SPACING, SCROLLABLE_SPACING, dialog_title, progress_bar_with_radius,
        weak_button,
    },
    widgets::Linear,
};
use iced::{
    Fill, Font,
    Length::Fit,
    Widget,
    widget::{column, container, right, scrollable, text},
};
use sweeten::widget::{button, list, progress_bar};

pub fn view_progress<'a>(
    files_downloaded: usize,
    files_total: usize,
    mono_font: Font,
    request: &'a DownloadRequest,
) -> impl Widget<Message> {
    let progress = if files_downloaded == 0 || files_total == 0 {
        0.0
    } else {
        files_downloaded as f32 / files_total as f32
    };

    column![
        dialog_title(fl!("please-wait")),
        text(match request {
            DownloadRequest::Profile(_) => fl!("downloading-minecraft"),
            DownloadRequest::Java(_) => fl!("downloading-java"),
            DownloadRequest::AuthlibPatch(_) | DownloadRequest::AuthlibInjector =>
                fl!("downloading-ely-patch"),
            DownloadRequest::Modrinth { project_type, .. } => match project_type {
                ModrinthProjectType::Mod => fl!("downloading-mod-modrinth"),
                ModrinthProjectType::Resourcepack => fl!("downloading-resourcepack-modrinth"),
                ModrinthProjectType::Shader => fl!("downloading-shaderpack-modrinth"),
                _ => String::new(),
            },
        }),
        progress_bar(0.0..=1.0, progress)
            .girth(8)
            .style(progress_bar_with_radius(progress_bar::primary, 4.0)),
        right(
            text(fl!(
                "download-files-left",
                files_downloaded = files_downloaded,
                files_total = files_total
            ))
            .font(mono_font),
        ),
        right(
            button(text(fl!("cancel")))
                .on_press(Message::Close)
                .style(weak_button)
        )
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .width(380)
    .height(Fit.max(250))
}

pub fn view_errors(
    errors: &list::Content<DownloadFailure>,
    mono_font: Font,
) -> impl Widget<Message> {
    column![
        dialog_title(fl!("download-errors-title")),
        text(fl!("download-errors", number = errors.len())),
        container(
            scrollable(list(errors, move |_, e| {
                text!("{}: {}", e.target, e.error)
                    .font(mono_font)
                    .wrapping(text::Wrapping::WordOrGlyph)
                    .selectable(true)
                    .width(Fill)
                    .boxed()
            }))
            .spacing(SCROLLABLE_SPACING)
            .click_to_scroll(true)
        )
        .style(container::bordered_box)
        .height(150)
        .width(Fill),
        right(
            button(text(fl!("close")))
                .on_press(Message::Close)
                .style(weak_button)
        )
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .width(500)
    .height(Fit.max(450))
}

pub enum PrepTitle {
    Minecraft,
    Java,
    Modrinth,
    ElyPatch,
}

pub fn view_prep(title: &PrepTitle) -> impl Widget<Message> {
    column![
        dialog_title(fl!("please-wait")),
        text(match title {
            PrepTitle::Minecraft => fl!("preparing-for-download-minecraft"),
            PrepTitle::Java => fl!("preparing-for-download-java"),
            PrepTitle::Modrinth => fl!("preparing-for-download-modrinth"),
            PrepTitle::ElyPatch => fl!("preparing-for-download-ely-patch"),
        }),
        Linear::new().width(Fill),
        right(
            button(text(fl!("cancel")))
                .on_press(Message::Close)
                .style(weak_button)
        )
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .width(350)
    .height(Fit.max(200))
}
