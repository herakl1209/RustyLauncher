use super::Instruction;

use crate::{
    action::Action,
    fl,
    profiles::MAX_DISPLAY_NAME_CHARS,
    stylefns::{DIALOG_PADDING, PAGE_SPACING, PAIR_SPACING, dialog_title, weak_button},
};
use iced::{
    Length::Fit,
    Widget,
    widget::{column, right, row, text, text_input},
};
use sweeten::button;

#[derive(Debug, Clone)]
pub enum Message {
    Name(String),
    Change,
    Cancel,
}

pub struct ChangeProfileName {
    pub new_name: String,
    pub profile_id: usize,
}

impl ChangeProfileName {
    pub fn new(profile_id: usize) -> Self {
        Self {
            new_name: String::new(),
            profile_id,
        }
    }

    pub fn update(&mut self, msg: Message) -> Action<Instruction, Message> {
        match msg {
            Message::Name(s) => self.new_name = s.chars().take(MAX_DISPLAY_NAME_CHARS).collect(),
            Message::Change => return Action::instruction(Instruction::ChangeProfileName),
            Message::Cancel => return Action::instruction(Instruction::Close),
        }

        Action::none()
    }

    pub fn view(&self) -> impl Widget<Message> {
        column![
            dialog_title(fl!("change-profile-name-title")),
            text_input(fl!("change-profile-name-input"), &self.new_name).on_input(Message::Name),
            right(
                row![
                    button(text(fl!("cancel")))
                        .on_press(Message::Cancel)
                        .style(weak_button),
                    button(text(fl!("change")))
                        .on_press_maybe((!self.new_name.is_empty()).then_some(Message::Change))
                        .style(button::success),
                ]
                .spacing(PAIR_SPACING)
            )
        ]
        .padding(DIALOG_PADDING)
        .spacing(PAGE_SPACING)
        .height(Fit.max(250))
        .width(450)
    }
}
