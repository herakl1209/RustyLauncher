use iced::{
    Alignment::Center,
    Color, Element, Font,
    Length::Fill,
    theme::palette::Seed,
    widget::{column, container, scrollable, text},
};
use iced_selection::{
    span,
    text::{Rich, Span},
};

use crate::{
    handlers::logging::{Event, LogKind, MCLogger},
    instances::Instance,
    utils::{PAGE_PADDING, PAGE_SPACING},
};

impl MCLogger {
    pub fn view<'a>(
        &'a self,
        held_instance: &'a Instance,
        font: Font,
        seed: &Seed,
    ) -> Element<'a, Event> {
        let spans: Vec<Span> = self.content.iter().fold(vec![], |mut col, line| {
            col.push(span(&line.line).color(match line.kind {
                LogKind::Error => seed.danger,
                LogKind::Warn => seed.warning,
                LogKind::Normal => seed.text,
            }));
            col
        });

        column![
            text(&held_instance.metadata.display_name)
                .align_x(Center)
                .width(Fill)
                .size(32.0)
                .ellipsis(text::Ellipsis::End),
            container(
                scrollable(
                    container(Rich::with_spans(spans).height(Fill).width(Fill).font(font))
                        .padding(PAGE_PADDING)
                )
                .direction(scrollable::Direction::Both {
                    vertical: scrollable::Scrollbar::default(),
                    horizontal: scrollable::Scrollbar::default()
                })
                .width(Fill)
                .height(Fill)
                .anchor_bottom()
            )
            .style(container::dark)
            .width(Fill)
            .height(Fill)
            .padding(PAGE_PADDING)
        ]
        .spacing(PAGE_SPACING)
        .into()
    }
}
