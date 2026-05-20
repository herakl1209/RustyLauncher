use iced::widget::keyed_column;
use iced::{
    Alignment::Center,
    Element, Font,
    Length::Fill,
    widget::{button, column, container, keyed, row, scrollable, text},
};

use crate::{
    fl,
    handlers::logging::{Event, LogKind, MCLogger},
    instances::Instance,
    utils::{PAGE_PADDING, PAGE_SPACING, SCROLLABLE_SPACING, TIGHT_SPACING},
};

impl MCLogger {
    pub fn view<'a>(&'a self, held_instance: &'a Instance, font: Font) -> Element<'a, Event> {
        // Keyed Column rather than rich_text. Yes we lose the ability to select lots of parts, but this is mostly a temporary solution. But it makes everything much cheaper and less expensive!

        let log_column: keyed::Column<'_, u64, Event> =
            keyed_column(self.content.iter().map(|(id, line)| {
                if !self.legacy {
                    (
                        *id,
                        Element::from(
                            row![
                                text(&line.timestamp_str).font(font),
                                text(&line.thread).font(font),
                                text(match line.kind {
                                    LogKind::Error => "ERROR",
                                    LogKind::Warn => "WARN",
                                    LogKind::Normal => "INFO",
                                })
                                .font(font)
                                .style(|theme: &iced::Theme| {
                                    match line.kind {
                                        LogKind::Error => text::danger(theme),
                                        LogKind::Warn => text::warning(theme),
                                        LogKind::Normal => text::base(theme),
                                    }
                                }),
                                text(&line.line)
                                    .font(font)
                                    .wrapping(text::Wrapping::WordOrGlyph)
                            ]
                            .spacing(TIGHT_SPACING),
                        ),
                    )
                } else {
                    (
                        *id,
                        text(&line.line)
                            .style(|theme: &iced::Theme| match line.kind {
                                LogKind::Error => text::danger(theme),
                                LogKind::Warn => text::warning(theme),
                                LogKind::Normal => text::base(theme),
                            })
                            .font(font)
                            .wrapping(text::Wrapping::WordOrGlyph)
                            .into(),
                    )
                }
            }));

        column![
            text(&held_instance.metadata.display_name)
                .align_x(Center)
                .width(Fill)
                .size(32.0)
                .ellipsis(text::Ellipsis::End),
            row![
                button(text(fl!("go-to-bottom"))).on_press(Event::ScrollBottom),
                button(text(fl!("go-to-top"))).on_press(Event::ScrollTop)
            ]
            .spacing(TIGHT_SPACING),
            container(
                scrollable(log_column)
                    .width(Fill)
                    .height(Fill)
                    .spacing(SCROLLABLE_SPACING)
                    .anchor_bottom()
                    .id(self.scrollable_id.clone())
            )
            .width(Fill)
            .height(Fill)
            .style(container::dark)
        ]
        .padding(PAGE_PADDING)
        .spacing(PAGE_SPACING)
        .into()
    }
}
