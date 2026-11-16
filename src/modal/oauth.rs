use crate::{
    fl, icons,
    stylefns::{
        DIALOG_PADDING, ITEM_SPACING, PAGE_SPACING, PAIR_SPACING, dialog_title, link_button,
        section_title, weak_button,
    },
};
use iced::{
    Center,
    Length::Fit,
    Widget,
    widget::{center_x, column, qr_code, right, row, text},
};
use sweeten::button;

pub enum OAuth {
    Loaded {
        user_code: String,
        link: String,
        qr_data: Option<qr_code::Data>,
    },
    Loading,
}

#[derive(Debug, Clone)]
pub enum Message {
    Open,
    Copy,
    Cancel,
}

impl OAuth {
    pub fn view(&self) -> impl Widget<Message> {
        let content = match self {
            OAuth::Loading => text(fl!("loading")).boxed(),
            OAuth::Loaded {
                user_code,
                link,
                qr_data,
            } => center_x(
                column![
                    qr_data.as_ref().map(|data| qr_code(data)),
                    link_button(link.clone(), Message::Open),
                    row![
                        section_title(user_code),
                        button(icons::copy_to_clipboard().view())
                            .on_press(Message::Copy)
                            .style(button::text)
                    ]
                    .spacing(PAIR_SPACING)
                    .align_y(Center)
                ]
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
