use crate::utils::{
    FORM_SPACING, SCROLLABLE_SPACING, SPINNER_LG_BAR, SPINNER_LG_SIZE, SUB_TITLE_SIZE,
    TIGHT_SPACING,
};
use crate::widgets::{Circular, Linear};
use crate::{
    App, Message,
    download_streamer::BatchLabel,
    fl,
    handlers::download::{DownloadErrorMsg, DownloadMessage},
    handlers::download_prep::PrepMessage,
};
use iced::widget::space::horizontal;
use iced::{
    Center, Element,
    Length::{Fill, Fixed},
    widget::{Column, button, column, container, row, scrollable, text},
};
use sweeten::widget::progress_bar;

impl App {
    pub(crate) fn view_downloads_popup(&self) -> (Element<'_, Message>, String) {
        let updater = column![
            Circular::new()
                .size(SPINNER_LG_SIZE)
                .bar_height(SPINNER_LG_BAR)
        ]
        .align_x(Center);

        let Some(ref p) = self.download_progress else {
            return (updater.into(), fl!("loading"));
        };

        let label = match p.current_batch {
            BatchLabel::Libraries => fl!("download-progress-type", kind = "lib"),
            BatchLabel::Assets => fl!("download-progress-type", kind = "assets"),
            BatchLabel::Injector => fl!("download-progress-type", kind = "auth"),
            BatchLabel::Client => fl!("download-progress-type", kind = "client"),
            BatchLabel::Java => "Java".to_string(),
            BatchLabel::Mods => fl!("mc-terms", term = "mod", number = 2),
            BatchLabel::Resourcepacks => fl!("mc-terms", term = "resource", number = 2),
            BatchLabel::Shaderpacks => fl!("mc-terms", term = "shader", number = 2),
            _ => "(?)".to_string(),
        };

        (
            column![
                text!("{}", &p.current_file)
                    .height(32)
                    .ellipsis(text::Ellipsis::End),
                row![
                    text!(
                        "{:.1} / {:.1} MB ({:.1} MB/s)",
                        p.bytes_downloaded as f64 / 1_000_000.0,
                        p.bytes_total as f64 / 1_000_000.0,
                        p.speed_bytes_per_sec / 1_000_000.0
                    )
                    .size(16.0)
                    .height(Fixed(20.0)),
                    horizontal(),
                    text!("{} / {}", p.files_done, p.files_total)
                        .size(16.0)
                        .height(Fixed(20.0)),
                ]
                .align_y(Center)
                .spacing(TIGHT_SPACING),
                progress_bar(0.0..=1.0, p.bytes_downloaded as f32 / p.bytes_total as f32)
                    .girth(8)
                    .style(|theme: &iced::Theme| {
                        let mut style = progress_bar::primary(theme);
                        style.border = iced::Border {
                            color: iced::Color::TRANSPARENT,
                            width: 0.0,
                            radius: 6.0.into(),
                        };
                        style
                    }),
                self.download_cancel.is_some().then(|| iced_dialog::button(
                    fl!("cancel"),
                    Message::Download(DownloadMessage::Cancel)
                ))
            ]
            .spacing(FORM_SPACING)
            .into(),
            fl!(
                "download-progress-title",
                name = format!("{label} ({}/{})", &p.batch_index, &p.total_batches)
            )
            .to_string(),
        )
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
        container(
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
                self.download_prep
                    .as_ref()
                    .and_then(|p| p.cancel.as_ref())
                    .and_then(|_| iced_dialog::button(
                        fl!("cancel"),
                        Message::PrepMessage(PrepMessage::Cancel)
                    )
                    .into())
            ]
            .spacing(FORM_SPACING),
        )
        .center_x(Fill)
        .center_y(Fill)
        .into()
    }
}
