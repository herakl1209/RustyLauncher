use iced::{
    Alignment::Center,
    Element, Font,
    Length::Fill,
    widget::{Column, Space, button, column, container, lazy, row, scrollable, text},
};

use crate::{App, Message, types::Log4R, utils::ui_utils};
use crate::{
    types::{LogLevel, LoggingPopup},
    utils::tr,
};
use iced_aw::Spinner;
use iced_palace::widget::ellipsized_text;

impl App {
    pub(crate) fn view_log4r_popup(&self) -> Element<'_, Message> {
        let theme = self.current_theme();
        let palette = theme.extended_palette();
        let text_color = theme.palette().text;
        let danger = palette.danger.strong.color;
        let warn = palette.warning.strong.color;

        let logs: Element<'_, Message> = if self.log4r_popup.detailed {
            container(
                scrollable(lazy(self.log4r_popup.lines.len(), move |_| {
                    self.log4r_popup
                        .lines
                        .iter()
                        .fold(Column::new().spacing(4), |col, line| {
                            col.push(text(line.clone()).size(13).font(Font::MONOSPACE).color(
                                match LoggingPopup::parse_level(line) {
                                    LogLevel::Error => danger,
                                    LogLevel::Warn => warn,
                                    LogLevel::Info | LogLevel::Unknown => text_color,
                                },
                            ))
                        })
                }))
                .anchor_bottom()
                .width(Fill)
                .height(Fill),
            )
            .style(container::dark)
            .width(Fill)
            .height(Fill)
            .into()
        } else {
            row![
                Spinner::new().width(32).height(32).circle_radius(8.0),
                ellipsized_text(
                    self.log4r_popup
                        .lines
                        .back()
                        .map(|s| s.as_str())
                        .unwrap_or("")
                )
                .size(16.0)
            ]
            .width(Fill)
            .height(32)
            .spacing(4)
            .into()
        };

        let details_button = button(match self.log4r_popup.detailed {
            true => crate::icons::arrow_up(),
            false => crate::icons::arrow_down(),
        })
        .on_press(Message::Logger(Log4R::Details(!self.log4r_popup.detailed)));

        let cancel_button: Element<'_, Message> = if self.log4r_popup.cancel_handle.is_some() {
            button(tr("misc.cancel"))
                .on_press(Message::Logger(Log4R::Cancel))
                .into()
        } else {
            Space::new().into()
        };

        // temporarily just make this a black container inside with logs
        column![
            ui_utils::page_title(&self.log4r_popup.title),
            row![tr("misc.show_details"), details_button]
                .align_y(Center)
                .spacing(4),
            logs,
            cancel_button
        ]
        .width(Fill)
        .height(Fill)
        .spacing(8)
        .padding(8)
        .into()
    }
}
