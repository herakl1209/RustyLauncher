use super::Message;
use crate::fl;
use crate::stylefns::{DIALOG_PADDING, PAGE_SPACING, dialog_title};
use crate::widgets::Linear;
use iced::{
    Fill, Fit, Widget,
    widget::{column, text},
};

pub fn view() -> impl Widget<Message> {
    column![
        dialog_title(fl!("please-wait")),
        text(fl!("http-cache-cleared")),
        Linear::new().width(Fill)
    ]
    .spacing(PAGE_SPACING)
    .padding(DIALOG_PADDING)
    .width(350)
    .height(Fit.max(200))
}
