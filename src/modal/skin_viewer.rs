use crate::{
    fl,
    stylefns::{DIALOG_PADDING, PAGE_SPACING, dialog_title, weak_button},
};
use iced::{
    ContentFit, Fit, Widget,
    widget::{
        center_x, column,
        image::{self, viewer},
        right, text,
    },
};
use sweeten::button;

use super::Message;

pub fn view(handle: image::Handle) -> impl Widget<Message> {
    column![
        dialog_title(fl!("skin-viewer")),
        center_x(
            viewer(handle)
                .width(128)
                .height(128)
                .content_fit(ContentFit::Cover)
        ),
        right(
            button(text(fl!("close")))
                .on_press(Message::Close)
                .style(weak_button)
        )
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .height(Fit.max(300))
    .width(250)
}
