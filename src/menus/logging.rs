use iced::{
    Element, Font,
    Length::Fill,
    widget::{column, text, text_editor},
};

use crate::{
    handlers::logging::{Event, MCLogger},
    instances::Instance,
    utils::PAGE_SPACING,
};

impl MCLogger {
    pub fn view<'a>(&'a self, held_instance: &'a Instance, font: Font) -> Element<'a, Event> {
        column![
            text(&held_instance.metadata.display_name)
                .width(Fill)
                .size(16.0),
            text_editor(&self.content)
                .on_action(Event::Action)
                .height(Fill)
                .font(font)
                .padding(8)
        ]
        .spacing(PAGE_SPACING)
        .into()
    }
}
