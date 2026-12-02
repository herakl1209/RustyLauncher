use super::Instruction;
use crate::{
    accounts::create_offline_account,
    action::Action,
    fl,
    stylefns::{
        DIALOG_PADDING, PAGE_SPACING, PAIR_SPACING, TOOLTIP_GAP, TOOLTIP_PADDING, dialog_title,
        weak_button,
    },
};

use iced::{
    Length::Fit,
    Widget,
    widget::{column, container, right, row, text, text_input, tooltip},
};

use sweeten::{button, checkbox};

pub struct OfflineAccountCreation {
    pub name: String,
    pub non_latin_characters: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    Name(String),
    ToggleNonLatinCharacters(bool),
    Cancel,
    Create,
}

const MAX_NAME_LENGTH: usize = 16;
const MIN_NAME_LENGTH: usize = 3;

impl OfflineAccountCreation {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            non_latin_characters: false,
        }
    }

    pub fn update(&mut self, msg: Message) -> Action<Instruction, Message> {
        match msg {
            Message::Name(s) => self.name = s.chars().take(MAX_NAME_LENGTH).collect(),
            Message::ToggleNonLatinCharacters(t) => self.non_latin_characters = t,
            Message::Cancel => {
                return Action::instruction(Instruction::Close);
            }
            Message::Create => {
                let account = create_offline_account(self.name.trim().into());

                return Action::instruction(Instruction::CreateOfflineAccount(account));
            }
        }
        Action::none()
    }

    pub fn view(&self) -> impl Widget<Message> {
        let username_empty = self.name.is_empty();
        let username_short = self.name.len() < MIN_NAME_LENGTH;
        let non_latin_characters = !self
            .name
            .chars()
            .any(|c| c.is_ascii_alphanumeric() || c == '_');

        column![
            dialog_title(fl!("offline-acc-title")),
            text_input(fl!("offline-acc-user-input"), &self.name).on_input(Message::Name),
            checkbox(self.non_latin_characters)
                .on_toggle(Message::ToggleNonLatinCharacters)
                .label(fl!("offline-acc-allow-non-latin-characters")),
            right(
                row![
                    button(text(fl!("cancel")))
                        .on_press(Message::Cancel)
                        .style(weak_button),
                    tooltip(
                        button(text(fl!("create")))
                            .on_press_maybe(
                                (!username_empty
                                    && !username_short
                                    && (self.non_latin_characters || !non_latin_characters))
                                    .then_some(Message::Create)
                            )
                            .style(button::success),
                        if username_empty {
                            Some(fl!("offline-acc-empty"))
                        } else if username_short {
                            Some(fl!("offline-acc-short", min = MIN_NAME_LENGTH))
                        } else if !self.non_latin_characters && non_latin_characters {
                            Some(fl!("offline-acc-non-latin-characters"))
                        } else {
                            None
                        }
                        .map(|tooltip_text| container(text(tooltip_text))
                            .width(Fit.max(200))
                            .padding(TOOLTIP_PADDING)
                            .style(container::rounded_box))
                    )
                    .gap(TOOLTIP_GAP)
                    .position(tooltip::Position::Bottom)
                ]
                .spacing(PAIR_SPACING)
            ),
        ]
        .spacing(PAGE_SPACING)
        .padding(DIALOG_PADDING)
        .width(450)
        .height(Fit.max(250))
    }
}
