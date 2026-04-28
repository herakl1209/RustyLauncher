use iced::{
    Alignment::Center,
    Element, Font,
    Length::Fill,
    Theme,
    widget::{Column, button, column, container, lazy, row, scrollable, text},
};

use crate::{
    App, Message, fl,
    types::{Log4R, LogLevel, LoggingPopup},
    utils::{
        PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SPINNER_SM_BAR, SPINNER_SM_SIZE,
        SUB_TITLE_SIZE, TIGHT_SPACING,
    },
    widgets::Circular,
};

impl App {
    pub(crate) fn view_log4r_popup(&self) -> Element<'_, Message> {
        let logs: Element<'_, Message> = if self.log4r_popup.detailed {
            container(
                scrollable(lazy(self.log4r_popup.lines.len(), move |_| {
                    let font = match self.settings.logging_family() {
                        Some(f) => Font::with_family(*f),
                        None => Font::MONOSPACE,
                    };

                    self.log4r_popup.lines.iter().fold(
                        Column::new().spacing(TIGHT_SPACING),
                        |col, line| {
                            let level = LoggingPopup::parse_level(line);
                            col.push(text(line.clone()).size(13).font(font).style(
                                move |theme: &Theme| match level {
                                    LogLevel::Info | LogLevel::Unknown => text::base(theme),
                                    LogLevel::Warn => text::warning(theme),
                                    LogLevel::Error => text::danger(theme),
                                },
                            ))
                        },
                    )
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
                Circular::new()
                    .size(SPINNER_SM_SIZE)
                    .bar_height(SPINNER_SM_BAR),
                text(
                    self.log4r_popup
                        .lines
                        .back()
                        .map(|s| s.as_str())
                        .unwrap_or("")
                )
                .ellipsis(text::Ellipsis::End)
                .size(SUB_TITLE_SIZE)
            ]
            .width(Fill)
            .height(32)
            .spacing(TIGHT_SPACING)
            .into()
        };

        let detailed = self.log4r_popup.detailed;

        // temporarily just make this a black container inside with logs
        column![
            text(&self.log4r_popup.title).size(PAGE_TITLE_SIZE),
            row![
                text(fl!("show-details")),
                button(if detailed {
                    crate::icons::arrow_up()
                } else {
                    crate::icons::arrow_down()
                })
                .on_press(Message::Logger(Log4R::Details(!detailed)))
            ]
            .align_y(Center)
            .spacing(TIGHT_SPACING),
            logs,
            self.log4r_popup
                .cancel_handle
                .is_some()
                .then(|| button(text(fl!("cancel"))).on_press(Message::Logger(Log4R::Cancel)))
        ]
        .width(Fill)
        .height(Fill)
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }
}
