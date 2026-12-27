use std::path::PathBuf;

use super::Instruction;
use crate::{
    action::Action,
    fl, icons,
    java::{self, Install},
    stylefns::{
        DIALOG_PADDING, ITEM_PADDING, ITEM_SPACING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING,
        dialog_title,
    },
    widgets::Circular,
};
use iced::{
    Center, Fill,
    Length::Fit,
    Padding, Widget,
    alignment::Horizontal,
    widget::{center, column, right, row, rule, scrollable, space, stack, text, text_input},
};
use sweeten::button;

pub struct JavaPicker {
    pub profile_id: usize,
    pub search: String,
}

#[derive(Debug, Clone)]
pub enum Message {
    Pick(PathBuf),
    OpenHomeFolder(PathBuf),
    Search(String),
    Refresh,
    Close,
}

impl JavaPicker {
    pub fn new(profile_id: usize) -> Self {
        Self {
            profile_id,
            search: String::new(),
        }
    }

    pub fn update(
        &mut self,
        msg: Message,
        selected_java_home: &mut Option<PathBuf>,
    ) -> Action<Instruction, Message> {
        match msg {
            Message::Pick(java_home) => {
                if selected_java_home
                    .as_ref()
                    .is_some_and(|selected| *selected == java_home)
                {
                    *selected_java_home = None;
                } else {
                    *selected_java_home = Some(java_home);
                }
            }
            Message::OpenHomeFolder(java_home) => {
                let _ = opener::open(&java_home);
            }
            Message::Search(s) => self.search = s,
            Message::Refresh => return Action::instruction(Instruction::RefreshJavaInstallations),
            Message::Close => return Action::instruction(Instruction::Close),
        }
        Action::none()
    }

    pub fn view<'a>(
        &'a self,
        javas: Option<&'a [java::Install]>,
        selected_java_home: Option<&'a PathBuf>,
    ) -> impl Widget<Message> {
        column![
            dialog_title(fl!("inst-settings-jvm-dialog-title")),
            stack![
                text_input(
                    fl!("inst-settings-jvm-dialog-input-placeholder"),
                    &self.search
                )
                .on_input(Message::Search)
                .padding(Padding {
                    right: 28.0,
                    ..text_input::DEFAULT_PADDING
                }),
                right(
                    button(icons::clear().view())
                        .on_press_with(|| Message::Search(String::new()))
                        .style(button::text)
                )
            ],
            row![
                text(fl!("inst-settings-jvm-dialog-version")).width(96.0),
                text(fl!("path")).width(Fill).ellipsis(text::Ellipsis::End),
            ]
            .padding(ITEM_PADDING)
            .spacing(ITEM_SPACING),
            match javas {
                None => center(
                    column![Circular::new(), text(fl!("loading"))]
                        .align_x(Center)
                        .spacing(PAIR_SPACING)
                )
                .height(200)
                .width(Fill)
                .boxed(),
                Some(installations) => {
                    let installs: Vec<&Install> = installations
                        .iter()
                        .filter(|install| install.version.contains(&self.search))
                        .collect();

                    if !installs.is_empty() {
                        scrollable(column(installs.into_iter().flat_map(|install| {
                            let selected =
                                selected_java_home.is_some_and(|home| home == &install.home);

                            let view = row![
                                text(&install.version).width(96.0),
                                install.home.to_str().map(|path| {
                                    text(path)
                                        .width(Fill)
                                        .ellipsis(text::Ellipsis::End)
                                        .wrapping(text::Wrapping::None)
                                }),
                                button(icons::folder().view())
                                    .on_press_with(|| {
                                        Message::OpenHomeFolder(install.home.clone())
                                    })
                                    .style(button::text),
                                if selected {
                                    icons::check().view().boxed()
                                } else {
                                    space()
                                        .height(icons::DEFAULT_SIZE)
                                        .width(icons::DEFAULT_SIZE)
                                        .boxed()
                                },
                            ]
                            .spacing(ITEM_SPACING)
                            .align_y(Center);

                            [
                                button(view)
                                    .on_press_with(|| Message::Pick(install.home.clone()))
                                    .style(if selected {
                                        button::subtle
                                    } else {
                                        button::text
                                    })
                                    .padding(ITEM_PADDING)
                                    .boxed(),
                                rule::horizontal(1).boxed(),
                            ]
                        })))
                        .spacing(SCROLLABLE_SPACING)
                        .height(200)
                        .boxed()
                    } else {
                        text("...")
                            .style(text::secondary)
                            .width(Fill)
                            .height(200)
                            .center()
                            .boxed()
                    }
                }
            },
            right(
                column![
                    button(icons::refresh().view())
                        .on_press_maybe(javas.is_some().then_some(Message::Refresh))
                        .style(button::text),
                    button(text(fl!("close"))).on_press(Message::Close)
                ]
                .spacing(PAIR_SPACING)
                .align_x(Horizontal::Right)
            ),
        ]
        .spacing(PAGE_SPACING)
        .padding(DIALOG_PADDING)
        .height(Fit.max(500))
        .width(550)
    }
}
