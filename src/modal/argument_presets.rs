use iced::{
    Alignment::Center,
    Fill, Font,
    Length::Fit,
    Padding, Widget,
    widget::{center, column, right, row, rule, scrollable, space, stack, text, text_input},
};
use itertools::Itertools;
use rustc_hash::FxHashSet;

use super::Instruction;
use crate::{Action, widgets::Linear};
use crate::{
    argument_presets::ArgumentPreset,
    fl,
    stylefns::{
        DIALOG_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING, SECONDARY_TEXT_SIZE,
        dialog_title, weak_button,
    },
};
use crate::{icons, loadable::Loadable};
use crate::{instances::ArgumentKind, stylefns::ITEM_PADDING};
use sweeten::button;

pub struct ArgumentPresets {
    pub profile_id: usize,
    pub search: String,
    pub kind: ArgumentKind,
    pub selected_presets: Vec<usize>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Search(String),
    SelectPreset(usize),
    DeselectPreset(usize),
    Add,
    Close,
}

impl ArgumentPresets {
    pub fn new(profile_id: usize, kind: ArgumentKind) -> Self {
        Self {
            profile_id,
            search: String::new(),
            kind,
            selected_presets: Vec::new(),
        }
    }

    pub fn update(
        &mut self,
        msg: Message,
        argument_presets: &Loadable<Vec<ArgumentPreset>>,
    ) -> Action<Instruction, Message> {
        match msg {
            Message::Search(s) => self.search = s,
            Message::SelectPreset(idx) => {
                self.selected_presets.push(idx);
            }
            Message::DeselectPreset(idx) => {
                if let Some(position) = self
                    .selected_presets
                    .iter()
                    .position(|iter_idx| *iter_idx == idx)
                {
                    self.selected_presets.remove(position);
                }
            }
            Message::Add => {
                let Some(presets) = argument_presets.maybe_get() else {
                    return Action::none();
                };

                let arguments: String = self
                    .selected_presets
                    .iter()
                    .filter_map(|idx| {
                        let Some(preset) = presets.get(*idx).map(|preset| &preset.preset) else {
                            return None;
                        };

                        Some(
                            preset
                                .arguments
                                .iter()
                                .map(String::as_str)
                                .collect::<Vec<&str>>(),
                        )
                    })
                    .flatten()
                    .unique()
                    .join(" ");

                return Action::instruction(Instruction::AddArguments(arguments));
            }
            Message::Close => return Action::instruction(Instruction::Close),
        }
        Action::none()
    }

    pub fn view<'a>(
        &'a self,
        argument_presets: &'a Loadable<Vec<ArgumentPreset>>,
        path_binaries: &'a FxHashSet<String>,
        mono_font: Font,
        java_major: Option<u16>,
    ) -> impl Widget<Message> {
        let search = self.search.to_lowercase();

        column![
            dialog_title(match &self.kind {
                ArgumentKind::Wrapper => fl!("argument-presets-title-wrapper"),
                ArgumentKind::Game => fl!("argument-presets-title-game"),
                ArgumentKind::Java => fl!("argument-presets-title-java"),
            }),
            stack![
                text_input(fl!("search"), &self.search)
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
            match argument_presets {
                Loadable::NotAsked | Loadable::Loading => center(
                    column![Linear::new(), text(fl!("loading"))]
                        .spacing(PAIR_SPACING)
                        .align_x(Center)
                )
                .width(Fill)
                .height(200)
                .boxed(),
                Loadable::Failed(error) => text(error.to_string()).font(mono_font).boxed(),
                Loadable::Loaded(argument_presets) => {
                    let presets_filtered: Vec<(usize, &ArgumentPreset)> = argument_presets
                        .iter()
                        .enumerate()
                        .filter(|(_, argument_preset)| {
                            argument_preset.preset.kind == self.kind
                                && argument_preset
                                    .preset
                                    .display_name
                                    .to_lowercase()
                                    .contains(&search)
                                && argument_preset
                                    .requirements
                                    .platforms
                                    .iter()
                                    .any(|os| os == std::env::consts::OS)
                                && java_major.is_some_and(|java_major| {
                                    argument_preset
                                        .requirements
                                        .java_version
                                        .as_ref()
                                        .is_some_and(|version_requirement| {
                                            version_requirement.contains(&java_major)
                                        })
                                })
                                && argument_preset
                                    .requirements
                                    .bin
                                    .as_ref()
                                    .is_none_or(|bin| path_binaries.contains(bin))
                        })
                        .collect();

                    if !presets_filtered.is_empty() {
                        scrollable(column(presets_filtered.into_iter().flat_map(
                            |(idx, argument_preset)| {
                                let selected = self.selected_presets.contains(&idx);
                                let preset = &argument_preset.preset;

                                [
                                    button(
                                        row![
                                            text(&preset.display_name).width(Fill),
                                            if selected {
                                                icons::check().view().boxed()
                                            } else {
                                                space()
                                                    .height(icons::DEFAULT_SIZE)
                                                    .width(icons::DEFAULT_SIZE)
                                                    .boxed()
                                            }
                                        ]
                                        .align_y(Center)
                                        .height(32),
                                    )
                                    .on_press(if selected {
                                        Message::DeselectPreset(idx)
                                    } else {
                                        Message::SelectPreset(idx)
                                    })
                                    .padding(ITEM_PADDING)
                                    .style(if selected {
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
                }
            },
            argument_presets.maybe_get().and_then(|presets| {
                let presets: Vec<&ArgumentPreset> = self
                    .selected_presets
                    .iter()
                    .filter_map(|idx| presets.get(*idx))
                    .collect();

                (!presets.is_empty()).then(|| {
                    column![
                        text(fl!("preview"))
                            .size(SECONDARY_TEXT_SIZE)
                            .style(text::secondary),
                        text(
                            presets
                                .iter()
                                .map(|argument_preset| &argument_preset.preset.arguments)
                                .flatten()
                                .unique()
                                .join(" ")
                        )
                        .size(SECONDARY_TEXT_SIZE)
                        .style(text::secondary)
                        .font(mono_font)
                        .height(32)
                        .ellipsis(text::Ellipsis::Middle)
                        .wrapping(text::Wrapping::WordOrGlyph)
                    ]
                    .spacing(PAIR_SPACING)
                })
            }),
            right(
                row![
                    button(text(fl!("cancel")))
                        .on_press(Message::Close)
                        .style(weak_button),
                    button(text(fl!("add")))
                        .on_press(Message::Add)
                        .style(button::success)
                ]
                .spacing(PAIR_SPACING)
            )
        ]
        .padding(DIALOG_PADDING)
        .spacing(PAGE_SPACING)
        .height(Fit.max(450))
        .width(450)
    }
}
