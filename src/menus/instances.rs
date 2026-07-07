use crate::{
    App, InstancePopupMessage, Message, fl,
    handlers::instances::{InstanceLoadable, InstanceMsg},
    instances::LoaderInstall,
    loaders::forge::InstallEvent,
    stylefns::{dialog, progress_bar_style, sidebar, sidebar_button},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING,
        SPINNER_LG_BAR, SPINNER_LG_SIZE, SUB_TITLE_SIZE, TIGHT_SPACING,
    },
    widgets::Circular,
};

use iced::{
    Center, Element, Fill,
    widget::{
        button, center, column, container, mouse_area, responsive, row, rule, scrollable, space,
        text,
    },
};
use sweeten::widget::{fit_text, progress_bar};

impl App {
    fn instance_sidebar(&self) -> Element<'_, Message> {
        sidebar(
            column![
                sidebar_button(
                    crate::icons::plus(),
                    fl!("inst-add"),
                    self.instance_popup.open
                )
                .on_press_maybe(
                    (self.cached_instances.maybe_get().is_some())
                        .then_some(Message::InstancePopup(InstancePopupMessage::Open))
                ),
                rule::horizontal(1),
                sidebar_button(crate::icons::folder(), fl!("inst-folder"), false)
                    .on_press_with(|| Message::OpenPath(self.data_path.join("instances"))),
                space::vertical(),
                self.get_silly_icon()
            ]
            .spacing(FORM_SPACING),
        )
    }

    fn instance_grid(&self) -> Element<'_, InstanceMsg> {
        match &self.cached_instances {
            InstanceLoadable::NotAsked | InstanceLoadable::Loading => center(
                column![
                    Circular::new()
                        .size(SPINNER_LG_SIZE)
                        .bar_height(SPINNER_LG_BAR),
                    text(fl!("loading")).size(SUB_TITLE_SIZE)
                ]
                .align_x(Center)
                .spacing(FORM_SPACING),
            )
            .into(),
            InstanceLoadable::Failed(e) => center(
                text(e.to_string())
                    .font(self.monospace_font())
                    .size(SUB_TITLE_SIZE)
                    .wrapping(text::Wrapping::WordOrGlyph),
            )
            .into(),
            InstanceLoadable::Loaded(list) if list.is_empty() => {
                center(text(fl!("inst-zero")).size(PAGE_TITLE_SIZE)).into()
            }
            InstanceLoadable::Loaded(list) => scrollable(
                sweeten::widget::Row::with_children(list.iter().map(|inst| {
                    let hovered = self
                        .hovered_instance
                        .as_ref()
                        .is_some_and(|h| h.path == inst.path);
                    let running = self.running_instances.contains_key(&inst.path);

                    let card = container(if hovered {
                        Element::new(
                            column![
                                text(&inst.metadata.display_name)
                                    .size(SUB_TITLE_SIZE)
                                    .wrapping(text::Wrapping::None)
                                    .ellipsis(text::Ellipsis::End),
                                row![
                                    button(
                                        if matches!(
                                            inst.metadata.install,
                                            LoaderInstall::Pending { .. }
                                        ) {
                                            crate::icons::download()
                                        } else if running {
                                            crate::icons::pause()
                                        } else {
                                            crate::icons::play()
                                        }
                                    )
                                    .on_press(if !running {
                                        InstanceMsg::Play
                                    } else {
                                        InstanceMsg::KillRequest
                                    })
                                    .style(if !running {
                                        button::success
                                    } else {
                                        button::danger
                                    }),
                                    button(crate::icons::settings())
                                        .on_press(InstanceMsg::OpenSettings),
                                    button(crate::icons::delete())
                                        .on_press_maybe(
                                            (!running).then_some(InstanceMsg::OpenDelete)
                                        )
                                        .style(button::danger)
                                ]
                                .align_y(Center)
                                .spacing(TIGHT_SPACING)
                            ]
                            .height(Fill)
                            .align_x(Center)
                            .spacing(TIGHT_SPACING),
                        )
                    } else {
                        fit_text(&inst.metadata.display_name)
                            .wrapping(text::Wrapping::WordOrGlyph)
                            .min_size(14)
                            .max_size(24)
                            .height(Fill)
                            .width(Fill)
                            .align_y(Center)
                            .align_x(Center)
                            .into()
                    })
                    .width(150)
                    .height(100)
                    .padding([5, 10])
                    .align_x(Center)
                    .align_y(Center)
                    .style(if hovered {
                        container::rounded_box
                    } else {
                        container::bordered_box
                    });

                    mouse_area(card)
                        .on_enter(InstanceMsg::HoveredInstance(Some(inst.clone())))
                        .on_exit(InstanceMsg::HoveredInstance(None))
                        .into()
                }))
                .on_drag(InstanceMsg::ReorderInstances)
                .spacing(FORM_SPACING)
                .style(|theme: &iced::Theme| sweeten::widget::row::Style {
                    scale: 1.1,
                    ..sweeten::widget::row::default(theme)
                })
                .wrap(),
            )
            .spacing(SCROLLABLE_SPACING)
            .width(Fill)
            .height(Fill)
            .into(),
        }
    }

    fn instance_base(&self) -> Element<'_, Message> {
        row![
            self.instance_sidebar(),
            self.instance_grid().map(Message::InstanceMsg)
        ]
        .padding(PAGE_PADDING)
        .spacing(PAGE_SPACING)
        .into()
    }

    fn forge_progress(&self) -> Element<'_, Message> {
        let progress = if self.forge_popup.total == 0 || self.forge_popup.step == 0 {
            0.0
        } else {
            self.forge_popup.step as f32 / self.forge_popup.total as f32
        };
        column![
            row![
                progress_bar(0.0..=1.0, progress)
                    .girth(8)
                    .style(progress_bar_style),
                text!("{} / {}", self.forge_popup.step, self.forge_popup.total)
            ]
            .spacing(TIGHT_SPACING)
            .align_y(Center),
            self.forge_popup
                .cancel
                .is_some()
                .then(|| iced_dialog::button(
                    fl!("cancel"),
                    Message::ForgeInstall(InstallEvent::Cancel)
                ))
        ]
        .spacing(FORM_SPACING)
        .into()
    }

    fn forge_errors(&self) -> Element<'_, Message> {
        column![
            scrollable(
                text(&self.forge_error_popup.error)
                    .font(self.monospace_font())
                    .size(16.0)
            )
            .spacing(SCROLLABLE_SPACING)
            .direction(scrollable::Direction::Both {
                horizontal: scrollable::Scrollbar::default(),
                vertical: scrollable::Scrollbar::default()
            })
            .height(100),
            row![
                iced_dialog::button(
                    fl!("close"),
                    Message::ForgeInstall(InstallEvent::ErrorClose)
                ),
                button(crate::icons::clipboard())
                    .on_press(Message::ClipboardCopy(self.forge_error_popup.error.clone()))
                    .height(32)
            ]
            .spacing(TIGHT_SPACING),
        ]
        .spacing(FORM_SPACING)
        .into()
    }

    pub(crate) fn view_instance_menu(&self) -> Element<'_, Message> {
        // Return... if there are errors on downloads
        if self.forge_popup.open {
            let forge_title = self.forge_popup.title.as_str();

            return responsive(|size| {
                dialog(true, self.instance_base(), self.forge_progress())
                    .title(fl!("forge-title", name = forge_title))
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.5)
                    .max_height(size.height * 0.4)
            })
            .into();
        }

        if self.forge_error_popup.open {
            let forge_title = self.forge_error_popup.title.as_str();

            return responsive(|size| {
                dialog(true, self.instance_base(), self.forge_errors())
                    .title(fl!("forge-errors", name = forge_title))
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.5)
                    .max_height(size.height * 0.5)
            })
            .into();
        }

        dialog(
            self.instance_popup.open,
            self.instance_base(),
            self.view_instance_creation().map(Message::InstancePopup),
        )
        .title(fl!("inst-creation-title"))
        .on_press(Message::InstancePopup(InstancePopupMessage::Cancel))
        .max_width(550)
        .max_height(500)
        .into()
    }
}
