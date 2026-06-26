use crate::{
    App, Message,
    download_streamer::DownloadRequest,
    fl,
    handlers::{
        download::{DownloadErrorMsg, DownloadMessage},
        download_prep::PrepMessage,
    },
    modrinth::ModrinthProjectType,
    stylefns::{dialog, progress_bar_style},
    utils::{FORM_SPACING, SCROLLABLE_SPACING, SUB_TITLE_SIZE, TIGHT_SPACING},
    widgets::Linear,
};

use iced::{
    Center, Element, Fill,
    widget::{Column, button, column, row, scrollable, space, text, void},
};
use sweeten::widget::progress_bar;

impl App {
    pub(crate) fn view_download_popup(&self) -> Element<'_, Message> {
        let Some(progress) = self.download_progress.as_ref() else {
            return void().into();
        };

        let safe_progress = if progress.files_done == 0 || progress.files_total == 0 {
            0.0
        } else {
            progress.files_done as f32 / progress.files_total as f32
        };

        column![
            row![
                text(match progress.request {
                    DownloadRequest::Game(_) => fl!("downloading-minecraft"),
                    DownloadRequest::Injector => fl!("downloading-skin-system"),
                    DownloadRequest::Modrinth { project_type, .. } => match project_type {
                        ModrinthProjectType::Mod => fl!("downloading-mod-modrinth"),
                        ModrinthProjectType::Resourcepack =>
                            fl!("downloading-resourcepack-modrinth"),
                        ModrinthProjectType::Shader => fl!("downloading-shaderpack-modrinth"),
                        _ => String::new(),
                    },
                }),
                space::horizontal(),
                text!("{} / {}", progress.files_done, progress.files_total)
            ],
            progress_bar(0.0..=1.0, safe_progress)
                .girth(8)
                .style(progress_bar_style),
            self.download_cancel.is_some().then(|| iced_dialog::button(
                fl!("cancel"),
                Message::Download(DownloadMessage::Cancel)
            ))
        ]
        .spacing(FORM_SPACING)
        .into()
    }

    pub(crate) fn view_download_errors_popup(&self) -> Element<'_, Message> {
        let font = self.monospace_font();

        let details = self
            .download_error_popup
            .failures
            .iter()
            .fold(Column::new(), |col: Column<'_, Message>, f| {
                col.push(text!("{}: {}", f.url, f.error).font(font))
            });

        let show_details = self.download_error_popup.show_details;

        column![
            text(fl!(
                "download-errors",
                number = self.download_error_popup.failures.len()
            ))
            .size(SUB_TITLE_SIZE),
            row![
                text(fl!("show-details")),
                button(if show_details {
                    crate::icons::arrow_up()
                } else {
                    crate::icons::arrow_down()
                })
                .on_press(Message::DownloadErrors(DownloadErrorMsg::ShowDetails(
                    !show_details
                )))
            ]
            .spacing(TIGHT_SPACING)
            .align_y(Center),
            show_details.then(|| scrollable(details)
                .spacing(SCROLLABLE_SPACING)
                .height(150)
                .direction(scrollable::Direction::Both {
                    vertical: scrollable::Scrollbar::default(),
                    horizontal: scrollable::Scrollbar::default()
                })),
            iced_dialog::button("OK", Message::DownloadErrors(DownloadErrorMsg::Cancel))
        ]
        .spacing(FORM_SPACING)
        .into()
    }

    pub(crate) fn view_download_prep(&self) -> Element<'_, Message> {
        column![
            Linear::new().width(Fill),
            self.download_prep.as_ref().and_then(|prep| {
                text(fl!(
                    "download-prep-sub",
                    kind = prep.label,
                    name = prep.name
                ))
                .size(SUB_TITLE_SIZE)
                .into()
            }),
            self.download_prep.is_some().then(|| iced_dialog::button(
                fl!("cancel"),
                Message::PrepMessage(PrepMessage::Cancel)
            ))
        ]
        .spacing(FORM_SPACING)
        .into()
    }

    pub(crate) fn overlay_download_dialogs<'a>(
        &'a self,
        base: Element<'a, Message>,
    ) -> Element<'a, Message> {
        if self.download_progress.is_some() {
            return dialog(true, base, self.view_download_popup())
                .title(fl!("please-wait"))
                .max_width(450)
                .max_height(200)
                .into();
        };

        if self.download_error_popup.open {
            return dialog(true, base, self.view_download_errors_popup())
                .title(fl!("download-errors-title"))
                .max_width(600)
                .max_height(450)
                .into();
        };

        dialog(
            self.download_prep.is_some(),
            base,
            self.view_download_prep(),
        )
        .title(fl!("download-prep-title"))
        .max_width(300)
        .max_height(250)
        .into()
    }
}
