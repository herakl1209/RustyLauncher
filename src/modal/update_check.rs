use iced::{
    Center, Fill, Fit, Font, Widget,
    widget::{center_y, column, right, row, rule, scrollable, space, text},
};
use sweeten::button;

use crate::{
    action::Action,
    error::Error,
    fl, icons,
    modrinth::{ModrinthProjectType, ModrinthVersion},
    profiles,
    stylefns::{
        DIALOG_PADDING, ITEM_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING, dialog_title,
        weakest_button,
    },
    widgets::Circular,
};

pub struct UpdateCheck {
    pub profile_id: usize,
    pub project_type: ModrinthProjectType,
    pub check_state: CheckState,
}

pub enum CheckState {
    Checking,
    Failed(Error),
    Ready {
        selected: Vec<usize>,
        versions: Vec<ModrinthVersion>,
    },
}
use super::Instruction;

#[derive(Debug, Clone)]
pub enum Message {
    Cancel,
    Update,
    Select(usize),
    Deselect(usize),
}

impl UpdateCheck {
    pub fn new(profile_id: usize, project_type: ModrinthProjectType) -> Self {
        Self {
            profile_id,
            project_type,
            check_state: CheckState::Checking,
        }
    }

    pub fn update(&mut self, msg: Message) -> Action<Instruction, Message> {
        match msg {
            Message::Cancel => return Action::instruction(Instruction::Close),
            Message::Update => return Action::instruction(Instruction::UpdateContent),
            Message::Select(idx) => {
                let CheckState::Ready { selected, .. } = &mut self.check_state else {
                    return Action::none();
                };

                selected.push(idx);
            }
            Message::Deselect(idx) => {
                let CheckState::Ready { selected, .. } = &mut self.check_state else {
                    return Action::none();
                };

                if let Some(position) = selected.iter().position(|iter_idx| *iter_idx == idx) {
                    selected.remove(position);
                }
            }
        }
        Action::none()
    }

    pub fn view(
        &self,
        rinth_meta: &profiles::ModrinthData,
        mono_font: Font,
    ) -> impl Widget<Message> {
        column![
            dialog_title(fl!("update-checker")),
            match &self.check_state {
                CheckState::Checking => row![text(fl!("checking")).width(Fill), Circular::new()]
                    .align_y(Center)
                    .spacing(PAIR_SPACING)
                    .boxed(),
                CheckState::Failed(error) => text(error.to_string())
                    .font(mono_font)
                    .ellipsis(text::Ellipsis::End)
                    .wrapping(text::Wrapping::WordOrGlyph)
                    .boxed(),
                CheckState::Ready { selected, versions } => {
                    let new_versions: Vec<(usize, &ModrinthVersion)> = versions
                        .iter()
                        .enumerate()
                        .filter(|(_, version)| {
                            rinth_meta
                                .0
                                .get(&version.project_id)
                                .is_none_or(|meta| meta.version_id != version.id)
                        })
                        .collect();

                    column![
                        text(fl!("update-checker-select-for-update")),
                        if !new_versions.is_empty() {
                            scrollable(column(new_versions.into_iter().flat_map(
                                |(idx, version)| {
                                    let is_selected = selected.contains(&idx);

                                    [
                                        button(row![
                                            text!(
                                                "{} -> {}",
                                                rinth_meta
                                                    .0
                                                    .get(&version.project_id)
                                                    .map(|meta| meta.filename.clone())
                                                    .unwrap_or_else(|| fl!("unknown")),
                                                &version
                                                    .primary_file()
                                                    .map(|file| &file.filename)
                                                    .unwrap_or(&version.name)
                                            )
                                            .width(Fill)
                                            .ellipsis(text::Ellipsis::End)
                                            .wrapping(text::Wrapping::WordOrGlyph),
                                            center_y(if is_selected {
                                                icons::check().view().boxed()
                                            } else {
                                                space()
                                                    .width(icons::DEFAULT_SIZE)
                                                    .height(icons::DEFAULT_SIZE)
                                                    .boxed()
                                            })
                                        ])
                                        .on_press(if is_selected {
                                            Message::Deselect(idx)
                                        } else {
                                            Message::Select(idx)
                                        })
                                        .height(72)
                                        .padding(ITEM_PADDING)
                                        .style(if is_selected {
                                            button::subtle
                                        } else {
                                            button::text
                                        })
                                        .boxed(),
                                        rule::horizontal(1).boxed(),
                                    ]
                                },
                            )))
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
                    ]
                    .spacing(PAIR_SPACING)
                    .boxed()
                }
            },
            right(
                row![
                    button(text(fl!("cancel")))
                        .on_press(Message::Cancel)
                        .style(weakest_button),
                    if let CheckState::Ready { selected, .. } = &self.check_state {
                        Some(
                            button(text(fl!("update")))
                                .on_press_maybe((!selected.is_empty()).then_some(Message::Update))
                                .style(button::success),
                        )
                    } else {
                        None
                    }
                ]
                .spacing(PAIR_SPACING)
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(DIALOG_PADDING)
        .height(Fit.max(400))
        .width(450)
    }
}
