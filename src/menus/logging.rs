use iced::{
    Alignment::Center,
    Element, Font,
    Length::Fill,
    theme::palette::Seed,
    widget::{button, column, container, row, scrollable, text},
};
use iced_selection::{
    span,
    text::{Rich, Span},
};

use crate::{
    fl,
    handlers::logging::{Event, LogKind, MCLogger},
    instances::Instance,
    utils::{PAGE_PADDING, PAGE_SPACING, SCROLLABLE_SPACING, TIGHT_SPACING},
};

impl MCLogger {
    pub fn view<'a>(
        &'a self,
        held_instance: &'a Instance,
        font: Font,
        seed: &Seed,
    ) -> Element<'a, Event> {
        let spans: Vec<Span> = self.content.iter().fold(vec![], |mut col, line| {
            if !self.legacy {
                let ts = jiff::Timestamp::from_millisecond(line.timestamp)
                    .unwrap_or(jiff::Timestamp::UNIX_EPOCH);

                let zoned = ts.to_zoned(jiff::tz::TimeZone::system());

                col.push(span(format!(
                    "\n{} ",
                    zoned.strftime("%H:%M:%S%.3f").to_string()
                )));
                col.push(span(format!(" {}", line.thread)));
                col.push(
                    span(match line.kind {
                        LogKind::Error => " ERROR ",
                        LogKind::Warn => " WARN ",
                        LogKind::Normal => " INFO ",
                    })
                    .color(match line.kind {
                        LogKind::Error => seed.danger,
                        LogKind::Warn => seed.warning,
                        LogKind::Normal => seed.text,
                    }),
                );
                col.push(span(&line.line));
            } else {
                col.push(span(format!("\n{}", line.line)).color(match line.kind {
                    LogKind::Error => seed.danger,
                    LogKind::Warn => seed.warning,
                    LogKind::Normal => seed.text,
                }))
            }
            col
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
                .spacing(SCROLLABLE_SPACING)
                .id(self.scrollable_id.clone())
                .anchor_bottom()
            )
            .style(container::dark)
            .width(Fill)
            .height(Fill)
        ]
        .padding(PAGE_PADDING)
        .spacing(PAGE_SPACING)
        .into()
    }
}
