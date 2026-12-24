use crate::{
    fl,
    stylefns::{
        DIALOG_PADDING, ITEM_SPACING, PAGE_SPACING, dialog_title, link_button, weak_button,
    },
    widgets::Circular,
};
use iced::{
    Center,
    Length::Fit,
    Widget,
    widget::{center_x, column, right, row, space, text},
};
use sweeten::button;

pub enum OAuth {
    Loaded(String),
    Loading,
}

#[derive(Debug, Clone)]
pub enum Message {
    Open,
    Cancel,
}

impl OAuth {
    pub fn view(&self) -> impl Widget<Message> {
        let content = match self {
            OAuth::Loading => {
                row![text(fl!("loading")), space::horizontal(), Circular::new()].boxed()
            }
            OAuth::Loaded(_) => center_x(
                column![link_button(fl!("link-open-title"), Message::Open),]
                    .spacing(ITEM_SPACING)
                    .align_x(Center),
            )
            .boxed(),
        };

        column![
            dialog_title(fl!("account-sign-in")),
            content,
            right(
                button(text(fl!("cancel")))
                    .on_press(Message::Cancel)
                    .style(weak_button)
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(DIALOG_PADDING)
        .width(300)
        .height(Fit.max(350))
    }
}
