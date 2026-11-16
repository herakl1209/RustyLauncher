use iced::{
    Length::Fit,
    Widget,
    widget::{column, markdown, right, row, text},
};
use sweeten::widget::{button, checkbox};

use crate::{
    fl,
    stylefns::{DIALOG_PADDING, PAGE_SPACING, PAIR_SPACING, dialog_title, weak_button},
};

#[derive(Debug, Clone)]
pub enum Message {
    Yes,
    No,
    Toggle(bool),
}

pub fn view<'a>(uri: &'a markdown::Uri, toggle: bool) -> impl Widget<Message> {
    column![
        dialog_title(fl!("link-open-title")),
        text(fl!("link-open-warn", link = uri))
            .ellipsis(text::Ellipsis::Start)
            .height(Fit.max(400)),
        checkbox(toggle)
            .on_toggle(Message::Toggle)
            .label(fl!("modrinth-dont-ask-again")),
        right(
            row![
                button(text(fl!("no")))
                    .on_press(Message::No)
                    .style(weak_button),
                button(text(fl!("yes"))).on_press(Message::Yes)
            ]
            .spacing(PAIR_SPACING)
        )
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .width(350)
    .height(Fit.max(550))
}
