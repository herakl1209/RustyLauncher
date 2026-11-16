use crate::{
    fl,
    stylefns::{DIALOG_PADDING, PAGE_SPACING, PAIR_SPACING, dialog_title, weak_button},
};
use iced::{
    Fit, Widget,
    widget::{column, right, row, text},
};
use sweeten::button;

#[derive(Debug, Clone)]
pub enum Message {
    Kill,
    Cancel,
}

pub fn view() -> impl Widget<Message> {
    column![
        dialog_title(fl!("kill-profile")),
        text(fl!("kill-profile-text")),
        right(
            row![
                button(text(fl!("kill")))
                    .on_press(Message::Kill)
                    .style(button::danger),
                button(text(fl!("cancel")))
                    .on_press(Message::Cancel)
                    .style(weak_button)
            ]
            .spacing(PAIR_SPACING)
        )
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .height(Fit.max(250))
    .width(Fit.max(400))
}
