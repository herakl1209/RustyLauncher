use iced::{
    Center, Element, Fill, Font,
    Length::Fit,
    widget::{button, column, container, row, scrollable, text},
};

use crate::{
    fl,
    handlers::logging::{Event, LogKind, MCLogger},
    instances::Instance,
    utils::{PAGE_PADDING, PAGE_SPACING, SCROLLABLE_SPACING, TIGHT_SPACING},
};
use sweeten::widget::list;

impl MCLogger {
    pub fn view<'a>(&'a self, held_instance: &'a Instance, font: Font) -> Element<'a, Event> {
        let log_column = list(&self.content, move |_, line| {
            if !self.legacy {
                row![
                    text(&line.timestamp_str).font(font).width(Fit.max(128)),
                    text!(
                        "[{}/{}]",
                        &line.thread,
                        match line.kind {
                            LogKind::Error => "ERROR",
                            LogKind::Warn => "WARN",
                            LogKind::Normal => "INFO",
                            LogKind::Stderr => "STDERR",
                        }
                    )
                    .font(font)
                    .style(|theme: &iced::Theme| {
                        match line.kind {
                            LogKind::Error | LogKind::Stderr => text::danger(theme),
                            LogKind::Warn => text::warning(theme),
                            LogKind::Normal => text::base(theme),
                        }
                    })
                    .wrapping(text::Wrapping::WordOrGlyph)
                    .width(Fit.max(250)),
                    text(&line.line)
                        .font(font)
                        .wrapping(text::Wrapping::WordOrGlyph)
                ]
                .spacing(TIGHT_SPACING)
                .into()
            } else {
                text(&line.line)
                    .style(|theme: &iced::Theme| match line.kind {
                        LogKind::Error | LogKind::Stderr => text::danger(theme),
                        LogKind::Warn => text::warning(theme),
                        LogKind::Normal => text::base(theme),
                    })
                    .font(font)
                    .wrapping(text::Wrapping::WordOrGlyph)
                    .into()
            }
        });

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
                    .spacing(SCROLLABLE_SPACING)
                    .anchor_bottom()
                    .auto_scroll(true)
                    .width(Fill)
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
