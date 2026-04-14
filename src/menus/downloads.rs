use crate::widgets::Circular;
use crate::{
    App, Message,
    downloads::BatchLabel,
    handlers::download::{DownloadErrorMsg, DownloadMessage},
    handlers::download_prep::PrepMessage,
    utils::{tr, trs, ui_utils},
};
use iced::{
    Center, Element,
    Length::Fill,
    widget::{Column, button, column, container, progress_bar, row, scrollable, text},
};

impl App {
    pub(crate) fn view_downloads_popup(&self) -> (Element<'_, Message>, String) {
        let updater = column![Circular::new().size(64.0).bar_height(4.0)].align_x(Center);

        let Some(ref progress) = self.download_progress else {
            return (updater.into(), t!("misc.loading").to_string());
        };

        let p = progress.lock();

        let label = match p.current_batch {
            BatchLabel::Libraries => trs("download_progress.libraries"),
            BatchLabel::Assets => trs("download_progress.assets"),
            BatchLabel::Injector => trs("download_progress.injector"),
            BatchLabel::Client => trs("download_progress.client"),
            BatchLabel::Java => trs("instance_settings_menu.java"),
            BatchLabel::Mods => trs("minecraft_terms.mods"),
            BatchLabel::Resourcepacks => trs("minecraft_terms.resourcepacks"),
            BatchLabel::Shaderpacks => trs("minecraft_terms.shaderpacks"),
            _ => "(?)".to_string(),
        };

        (
            column![
                text!("{}", &p.current_file)
                    .height(32)
                    .ellipsis(text::Ellipsis::End),
                text!(
                    "{:.1} / {:.1} MB ({:.1} MB/s)",
                    p.bytes_downloaded as f64 / 1_000_000.0,
                    p.bytes_total as f64 / 1_000_000.0,
                    p.speed_bytes_per_sec / 1_000_000.0
                ),
                row![
                    progress_bar(
                        0.0..=100.0,
                        p.bytes_downloaded as f32 / p.bytes_total as f32 * 100.0
                    )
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
                    text!("{} / {}", p.files_done, p.files_total)
                ]
                .spacing(4)
                .align_y(Center),
                iced_dialog::button(
                    t!("misc.cancel"),
                    Message::Download(DownloadMessage::Cancel)
                )
            ]
            .spacing(8)
            .into(),
            t!("download_progress.downloading", name = label).to_string(),
        )
    }

    pub(crate) fn view_download_errors_popup(&self) -> Element<'_, Message> {
        let details = self
            .download_error_popup
            .failures
            .iter()
            .fold(Column::new(), |col, f| {
                col.push(text!("{}: {}", f.url, f.error))
            });

        let show_details = self.download_error_popup.show_details;

        column![
            ui_utils::page_title(t!(
                "download_msg.errors",
                number = self.download_error_popup.failures.len()
            )),
            row![
                tr("misc.show_details"),
                button(if show_details {
                    crate::icons::arrow_up()
                } else {
                    crate::icons::arrow_down()
                })
                .on_press(Message::DownloadErrors(DownloadErrorMsg::ShowDetails(
                    !show_details
                )))
            ]
            .spacing(4)
            .align_y(Center),
            show_details.then(|| scrollable(details).height(150)),
            iced_dialog::button("OK", Message::DownloadErrors(DownloadErrorMsg::Cancel))
        ]
        .spacing(8)
        .into()
    }

    pub(crate) fn view_download_prep(&self) -> Element<'_, Message> {
        container(column![
            Circular::new().size(48.0).bar_height(3.5),
            self.download_prep
                .as_ref()
                .and_then(|prep| { ui_utils::sub_title(prep.label.resolve()).into() }),
            self.download_prep
                .as_ref()
                .and_then(|p| p.cancel.as_ref())
                .and_then(|_| iced_dialog::button(
                    t!("misc.cancel"),
                    Message::PrepMessage(PrepMessage::Cancel)
                )
                .into())
        ])
        .center_x(Fill)
        .center_y(Fill)
        .into()
    }
}
