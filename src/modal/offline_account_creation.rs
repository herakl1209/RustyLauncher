use super::Instruction;
use crate::{
    accounts::create_offline_account,
    action::Action,
    fl,
    stylefns::{DIALOG_PADDING, PAGE_SPACING, PAIR_SPACING, dialog_title, weak_button},
};

use iced::{
    Length::Fit,
    Widget,
    widget::{column, right, row, text, text_input},
};

use sweeten::button;

pub struct OfflineAccountCreation {
    pub name: String,
    pub error: Option<Error>,
}

pub enum Error {
    Empty,
    Short,
    IllegalCharacters,
}

#[derive(Debug, Clone)]
pub enum Message {
    Name(String),
    Cancel,
    Create,
}

const MAX_NAME_LENGTH: usize = 16;
const MINIMUM_NAME_LENGTH: usize = 3;

impl OfflineAccountCreation {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            error: None,
        }
    }

    pub fn update(&mut self, msg: Message) -> Action<Instruction, Message> {
        match msg {
            Message::Name(s) => self.name = s.chars().take(MAX_NAME_LENGTH).collect(),
            Message::Cancel => {
                return Action::instruction(Instruction::Close);
            }
            Message::Create => {
                let fixed_name = self.name.trim();

                if fixed_name.is_empty() {
                    self.error = Some(Error::Empty);
                } else if fixed_name.len() < MINIMUM_NAME_LENGTH {
                    self.error = Some(Error::Short);
                } else if !fixed_name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    self.error = Some(Error::IllegalCharacters);
                } else {
                    self.error = None;
                };

                if self.error.is_some() {
                    return Action::none();
                }

                let account = create_offline_account(fixed_name.to_string());

                return Action::instruction(Instruction::CreateOfflineAccount(account));
            }
        }
        Action::none()
    }

    pub fn view(&self) -> impl Widget<Message> {
        column![
            dialog_title(fl!("offline-acc-title")),
            text_input(fl!("offline-acc-user-input"), &self.name).on_input(Message::Name),
            right(
                row![
                    button(text(fl!("cancel")))
                        .on_press(Message::Cancel)
                        .style(weak_button),
                    button(text(fl!("create")))
                        .on_press(Message::Create)
                        .style(button::success)
                ]
                .spacing(PAIR_SPACING)
            ),
            self.error.as_ref().map(|err| text(match err {
                Error::Short => fl!("offline-acc-err-short"),
                Error::Empty => fl!("offline-acc-err-empty"),
                Error::IllegalCharacters => fl!("offline-acc-err-illegal-characters"),
            }))
        ]
        .spacing(PAGE_SPACING)
        .padding(DIALOG_PADDING)
        .width(450)
        .height(Fit.max(250))
    }
}
