use std::collections::HashMap;

use crate::{
    PROFILES_DIR,
    action::Action,
    fl, icons,
    loadable::Loadable,
    profiles::{self, LoaderInstall},
    settings::SidebarPlacement,
    stylefns::{
        ITEM_PADDING, ITEM_SPACING, PAGE_PADDING, PAIR_SPACING, SCROLLABLE_SPACING,
        button_with_radius, sidebar_button,
    },
    themes::{SillyIcon, display_silly_icon},
    widgets::Circular,
};
use iced::{
    Center, Fill, Font, Widget, border,
    futures::channel::oneshot,
    widget::{center, column, container, mouse_area, row, rule, scrollable, space, text},
};
use iced_palace::widget::capsule;
use sweeten::{button, fit_text, widget::drag::DragEvent};

#[derive(Debug, Clone)]
pub enum HoverAction {
    Play,
    Redownload,
    Settings,
    Delete,
    Kill,
}

#[derive(Debug, Clone)]
pub enum Message {
    Reorder(DragEvent),
    HoverAction { id: usize, action: HoverAction },
    OpenDirectory,
    OpenProfileCreation,
}

#[derive(Debug, Clone)]
pub enum Event {
    Play,
    Redownload,
    Settings,
    Delete,
    Kill,
}

#[derive(Debug, Clone)]
pub struct HoverInstruction {
    pub id: usize,
    pub event: Event,
}

pub enum Instruction {
    Hover(HoverInstruction),
    OpenProfileCreation,
}

pub fn update(
    msg: Message,
    profiles: &mut Loadable<profiles::Cache>,
) -> Action<Instruction, Message> {
    match msg {
        Message::Reorder(drag_event) => match drag_event {
            DragEvent::Dropped {
                index,
                target_index,
            } => {
                if let Some(profiles) = profiles.maybe_get_mut()
                    && index < profiles.len()
                    && target_index < profiles.len()
                {
                    profiles.move_index(index, target_index);

                    for (i, (_, profile)) in profiles.iter_mut().enumerate() {
                        profile.metadata.index = i;
                        // profile metadata will be saved on app drop
                    }
                }
            }
            _ => {}
        },
        Message::HoverAction { id, action } => match action {
            HoverAction::Play => {
                return Action::instruction(Instruction::Hover(HoverInstruction {
                    id,
                    event: Event::Play,
                }));
            }
            HoverAction::Redownload => {
                return Action::instruction(Instruction::Hover(HoverInstruction {
                    id,
                    event: Event::Redownload,
                }));
            }
            HoverAction::Settings => {
                return Action::instruction(Instruction::Hover(HoverInstruction {
                    id,
                    event: Event::Settings,
                }));
            }
            HoverAction::Delete => {
                return Action::instruction(Instruction::Hover(HoverInstruction {
                    id,
                    event: Event::Delete,
                }));
            }
            HoverAction::Kill => {
                return Action::instruction(Instruction::Hover(HoverInstruction {
                    id,
                    event: Event::Kill,
                }));
            }
        },
        Message::OpenDirectory => {
            let _ = opener::open(&**PROFILES_DIR);
        }
        Message::OpenProfileCreation => {
            return Action::instruction(Instruction::OpenProfileCreation);
        }
    }
    Action::none()
}

pub fn title() -> String {
    fl!("navbar-profiles")
}

pub fn view<'a>(
    profiles: &'a Loadable<profiles::Cache>,
    running_profiles: &'a HashMap<usize, oneshot::Sender<()>>,
    mono_font: Font,
    sidebar_placement: SidebarPlacement,
) -> impl Widget<Message> {
    match profiles {
        Loadable::NotAsked | Loadable::Loading => center(
            column![Circular::new(), text(fl!("loading"))]
                .spacing(PAIR_SPACING)
                .align_x(Center),
        )
        .boxed(),
        Loadable::Failed(e) => text(e.to_string()).font(mono_font).center().boxed(),
        Loadable::Loaded(profiles) => {
            if !profiles.is_empty() {
                scrollable(
                    sweeten::widget::row(profiles.iter().map(|(id, profile)| {
                        let running = running_profiles.contains_key(&id);
                        let is_installed =
                            !matches!(profile.metadata.install, LoaderInstall::Pending { .. });

                        capsule(move |hovered: bool| {
                            let card =
                                container(if hovered {
                                    column![
                                        text(&profile.settings.display_name)
                                            .wrapping(text::Wrapping::None)
                                            .ellipsis(text::Ellipsis::End),
                                        row![
                                            button(icons::settings().view())
                                                .on_press(capsule::Event::Message(
                                                    HoverAction::Settings
                                                ))
                                                .width(Fill)
                                                .style(button_with_radius(
                                                    button::primary,
                                                    border::left(4)
                                                )),
                                            mouse_area(
                                                button(
                                                    if !is_installed {
                                                        icons::download()
                                                    } else if running {
                                                        icons::pause()
                                                    } else {
                                                        icons::play()
                                                    }
                                                    .view()
                                                )
                                                .on_press(capsule::Event::Message(if !running {
                                                    HoverAction::Play
                                                } else {
                                                    HoverAction::Kill
                                                }))
                                                .width(Fill)
                                                .style(button_with_radius(
                                                    if !running {
                                                        button::success
                                                    } else {
                                                        button::danger
                                                    },
                                                    border::radius(1)
                                                ))
                                            )
                                            .on_middle_press(capsule::Event::Message(
                                                HoverAction::Redownload
                                            )),
                                            button(icons::delete().view())
                                                .on_press_maybe((!running).then_some(
                                                    capsule::Event::Message(HoverAction::Delete)
                                                ))
                                                .width(Fill)
                                                .style(button_with_radius(
                                                    button::danger,
                                                    border::right(4)
                                                ))
                                        ]
                                        .spacing(PAIR_SPACING)
                                    ]
                                    .height(Fill)
                                    .align_x(Center)
                                    .spacing(PAIR_SPACING)
                                    .boxed()
                                } else {
                                    fit_text(&profile.settings.display_name)
                                        .wrapping(text::Wrapping::WordOrGlyph)
                                        .min_size(14)
                                        .max_size(24)
                                        .height(Fill)
                                        .width(Fill)
                                        .align_y(Center)
                                        .align_x(Center)
                                        .boxed()
                                })
                                .width(160)
                                .height(100)
                                .padding(ITEM_PADDING)
                                .align_x(Center)
                                .align_y(Center)
                                .style(if hovered {
                                    container::rounded_box
                                } else {
                                    container::bordered_box
                                });

                            mouse_area(card)
                                .on_enter(capsule::Event::Set(true))
                                .on_exit(capsule::Event::Set(false))
                        })
                        .map(|action| Message::HoverAction { id: *id, action })
                    }))
                    .on_drag(Message::Reorder)
                    .spacing(ITEM_SPACING)
                    .padding(PAGE_PADDING)
                    .style(|theme: &iced::Theme| sweeten::widget::row::Style {
                        scale: 1.1,
                        ..sweeten::widget::row::default(theme)
                    })
                    .width(Fill)
                    .wrap(),
                )
                .spacing(SCROLLABLE_SPACING)
                .boxed()
            } else {
                center(
                    row![
                        (sidebar_placement == SidebarPlacement::Left)
                            .then(|| icons::left_point().view_secondary()),
                        text(fl!("inst-add-profiles")).style(text::secondary),
                        (sidebar_placement == SidebarPlacement::Right)
                            .then(|| icons::right_point().view_secondary())
                    ]
                    .align_y(Center)
                    .spacing(PAIR_SPACING),
                )
                .boxed()
            }
        }
    }
}

pub fn sidebar(icon: &Option<SillyIcon>, are_profiles_loading: bool) -> impl Widget<Message> {
    column![
        sidebar_button(icons::plus(), fl!("inst-add"), false)
            .on_press_maybe((!are_profiles_loading).then_some(Message::OpenProfileCreation)),
        rule::horizontal(1),
        sidebar_button(icons::folder(), fl!("inst-folder"), false).on_press(Message::OpenDirectory),
        space::vertical(),
        display_silly_icon(icon)
    ]
    .spacing(ITEM_SPACING)
    .align_x(Center)
}
