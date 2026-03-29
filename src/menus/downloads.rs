use crate::{
    App, Message,
    downloads::BatchLabel,
    types::{DownloadErrorMsg, DownloadMessage, PrepMessage},
    utils::{tr, trs, ui_utils},
};
use iced::{
    Center, Element,
    Length::Fill,
    widget::{Column, Space, button, column, container, progress_bar, row, scrollable, text},
};
use iced_aw::Spinner;

impl App {
    pub(crate) fn view_downloads_popup(&self) -> (Element<'_, Message>, String) {
        let updater =
            column![Spinner::new().width(64).height(64).circle_radius(15.0)].align_x(Center);

        let Some(ref progress) = self.download_progress else {
            return (updater.into(), t!("misc.loading").to_string());
        };

        let Ok(p) = progress.lock() else {
            return (updater.into(), t!("misc.loading").to_string());
        };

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
                ui_utils::sub_title(&p.current_file),
                text(format!(
                    "{:.1} / {:.1} MB ({:.1} MB/s)",
                    p.bytes_downloaded as f64 / 1_000_000.0,
                    p.bytes_total as f64 / 1_000_000.0,
                    p.speed_bytes_per_sec / 1_000_000.0
                )),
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
                    text(format!("{} / {}", p.files_done, p.files_total))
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

        let details_button = button(match self.download_error_popup.show_details {
            true => crate::icons::arrow_up(),
            false => crate::icons::arrow_down(),
        })
        .on_press(Message::DownloadErrors(DownloadErrorMsg::ShowDetails(
            !self.download_error_popup.show_details,
        )));

        let mut col = column![
            ui_utils::page_title(t!(
                "download_msg.errors",
                number = self.download_error_popup.failures.len()
            )),
            row![tr("misc.show_details"), details_button]
                .align_y(Center)
                .spacing(4),
        ]
        .spacing(8);

        if self.download_error_popup.show_details {
            col = col.push(scrollable(details).height(150));
        }

        col = col.push(iced_dialog::button(
            "OK",
            Message::DownloadErrors(DownloadErrorMsg::Cancel),
        ));
        col.into()
    }

    pub(crate) fn view_download_prep(&self) -> Element<'_, Message> {
        let download_text: Element<'_, Message> = match &self.download_prep {
            Some(translation_key) => ui_utils::sub_title(trs(translation_key)).into(),
            None => Space::new().into(),
        };

        let cancel_element: Element<'_, Message> = match self.download_prep_handle {
            Some(_) => iced_dialog::button(t!("misc.cancel"), Message::PrepMessage(PrepMessage::Cancel)).into(),
            None => Space::new().into()
        };

        container(
            column![
                Spinner::new().width(48).height(48).circle_radius(10.0),
                download_text,
                cancel_element
            ]
            .spacing(8),
        )
        .center_x(Fill)
        .center_y(Fill)
        .into()
    }
}
