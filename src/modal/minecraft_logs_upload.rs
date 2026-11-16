use crate::{
    fl, icons,
    stylefns::{
        DIALOG_PADDING, PAGE_SPACING, PAIR_SPACING, dialog_title, link_button, weak_button,
    },
    widgets::Linear,
};
use iced::{
    Fill,
    Length::Fit,
    Widget,
    widget::{column, right, row, text},
};
use sweeten::button;

#[derive(Debug, Clone)]
pub enum Message {
    Open,
    Copy,
    Close,
}

pub fn view(link: Option<&String>) -> impl Widget<Message> {
    column![
        dialog_title(if link.is_none() {
            fl!("please-wait")
        } else {
            fl!("minecraft-logs-uploaded")
        }),
        if link.is_some() {
            link_button(fl!("minecraft-logs-uploaded-link"), Message::Open).boxed()
        } else {
            Linear::new().width(Fill).boxed()
        },
        right(
            row![
                link.is_some()
                    .then(|| button(icons::copy_to_clipboard().view()).on_press(Message::Copy)),
                button(text(fl!("close")))
                    .on_press(Message::Close)
                    .style(weak_button)
            ]
            .spacing(PAIR_SPACING)
        )
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .width(300)
    .height(Fit.max(250))
}
