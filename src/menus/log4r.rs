use iced::{
    Alignment::Center,
    Color, Element, Font,
    Length::Fill,
    widget::{Column, button, column, container, lazy, row, scrollable, text},
};

use crate::{App, Message, types::Log4R, utils::ui_utils, widgets::Circular};
use crate::{
    types::{LogLevel, LoggingPopup},
    utils::tr,
};
use iced_palace::widget::ellipsized_text;

impl App {
    pub(crate) fn view_log4r_popup(&self) -> Element<'_, Message> {
        let theme = self.current_theme();
        let palette = theme.palette();
        let danger = palette.danger.strong.color;
        let warn = palette.warning.strong.color;
        let text_color = theme.seed().text;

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
                Circular::new().size(32.0).bar_height(2.0),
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

        let detailed = self.log4r_popup.detailed;

        // temporarily just make this a black container inside with logs
        column![
            ui_utils::page_title(&self.log4r_popup.title),
            row![
                tr("misc.show_details"),
                button(if detailed {
                    crate::icons::arrow_up()
                } else {
                    crate::icons::arrow_down()
                })
                .on_press(Message::Logger(Log4R::Details(!detailed)))
            ]
            .align_y(Center)
            .spacing(4),
            logs,
            self.log4r_popup
                .cancel_handle
                .is_some()
                .then(|| button(tr("misc.cancel")).on_press(Message::Logger(Log4R::Cancel)))
        ]
        .width(Fill)
        .height(Fill)
        .spacing(8)
        .padding(8)
        .into()
    }
}
