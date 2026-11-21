use crate::{
    fl,
    stylefns::{DIALOG_PADDING, PAGE_SPACING, PAIR_SPACING, dialog_title, weak_button},
};
use iced::{
    Fit, Widget,
    widget::{column, right, row, text},
};

#[derive(Debug, Clone)]
pub enum Message {
    Yes,
    No,
}
use sweeten::button;

pub fn view() -> impl Widget<Message> {
    column![
        dialog_title(fl!("inst-move-to-trash-title")),
        text(fl!("inst-move-to-trash-warning")),
        right(
            row![
                button(text(fl!("no")))
                    .on_press(Message::No)
                    .style(weak_button),
                button(text(fl!("yes")))
                    .on_press(Message::Yes)
                    .style(button::danger)
            ]
            .spacing(PAIR_SPACING)
        )
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .height(Fit.max(250))
    .width(Fit.max(400))
}
