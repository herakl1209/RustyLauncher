use crate::handlers::instance_settings::InstanceDeleteMsg;
use crate::instances::LoaderInstall;
use crate::types::OpenThis;
use crate::utils::{
    FORM_SPACING, PAGE_PADDING, PAGE_TITLE_SIZE, SPINNER_LG_BAR, SPINNER_LG_SIZE, SUB_TITLE_SIZE,
    TIGHT_SPACING,
};
use crate::widgets::Circular;
use crate::{
    App, InstanceConfMsg, InstancePopupMessage, Message, fl, handlers::instances::InstanceMsg,
    loaders::forge::InstallEvent,
};
use iced::Alignment::Center;
use iced::widget::text::Wrapping;
use iced::widget::{
    button, center, column, container, mouse_area, progress_bar, responsive, row, scrollable, text,
    text::Ellipsis,
};
use iced::{Element, Fill, Font};
use iced_dialog::dialog;

impl App {
    pub(crate) fn view_instance_menu_sidebar(&self) -> Element<'_, Message> {
        // sidebar
        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    fl!("inst-add"),
                    crate::icons::plus(),
                    Message::InstancePopup(InstancePopupMessage::Open)
                ),
                self.create_sidebar_button(
                    fl!("inst-folder"),
                    crate::icons::folder(),
                    Message::OpenThat(OpenThis::Path(self.data_path.join("instances")))
                ),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(FORM_SPACING)
            .into(),
        )
    }

    // Move over the instance grid to a separate function, I don't like the view being so cluttered
    pub(crate) fn view_instance_grid(&self) -> Element<'_, Message> {
        let mut instances = sweeten::widget::row![]
            .spacing(FORM_SPACING)
            .on_drag(|drag| Message::InstanceMsg(InstanceMsg::ReorderInstances(drag)));
        let no_instances = center(text(fl!("inst-zero")).size(PAGE_TITLE_SIZE))
            .width(Fill)
            .height(Fill);

        let Some(scanned_instances) = &self.cached_instances else {
            // Return early with a loading menu...
            return center(
                column![
                    Circular::new()
                        .size(SPINNER_LG_SIZE)
                        .bar_height(SPINNER_LG_BAR),
                    text(fl!("inst-loading")).size(PAGE_TITLE_SIZE)
                ]
                .align_x(Center)
                .spacing(TIGHT_SPACING),
            )
            .into();
        };

        if !scanned_instances.is_empty() {
            for instance in scanned_instances.iter() {
                let path = instance.path.clone();
                let is_hovered = self
                    .hovered_instance
                    .as_ref()
                    .is_some_and(|h| h.path == path);
                let display_name = instance.metadata.display_name.clone();

                let is_running = self.running_instances.contains_key(&instance.path);

                let card = if is_hovered {
                    container(
                        column![
                            text(display_name)
                                .size(12)
                                .height(16)
                                .ellipsis(Ellipsis::End),
                            row![
                                button(
                                    if !matches!(
                                        instance.metadata.install,
                                        LoaderInstall::Pending { .. }
                                    ) {
                                        crate::icons::play()
                                    } else {
                                        crate::icons::download()
                                    }
                                )
                                .on_press(Message::InstanceMsg(InstanceMsg::Play))
                                .style(button::success)
                                .width(Fill),
                                button(crate::icons::settings())
                                    .on_press(Message::InstanceConf(InstanceConfMsg::Open(
                                        instance.path.clone()
                                    )))
                                    .width(Fill),
                                button(if is_running {
                                    crate::icons::pause()
                                } else {
                                    crate::icons::delete()
                                })
                                .on_press(if is_running {
                                    Message::InstanceMsg(InstanceMsg::KillRequest)
                                } else {
                                    Message::InstanceConf(InstanceConfMsg::Delete(
                                        InstanceDeleteMsg::Open(instance.path.clone()),
                                    ))
                                })
                                .style(button::danger)
                                .width(Fill)
                            ]
                            .spacing(TIGHT_SPACING)
                        ]
                        .spacing(TIGHT_SPACING)
                        .align_x(Center),
                    )
                    .padding(FORM_SPACING)
                } else {
                    container(
                        text(display_name)
                            .wrapping(Wrapping::WordOrGlyph)
                            .size(SUB_TITLE_SIZE),
                    )
                    .center(Fill)
                }
                .style(if is_hovered {
                    container::rounded_box
                } else {
                    container::bordered_box
                })
                .width(150)
                .height(100);

                let wrapped = mouse_area(card)
                    .on_enter(Message::InstanceMsg(InstanceMsg::HoveredInstance(Some(
                        instance.clone(),
                    ))))
                    .on_exit(Message::InstanceMsg(InstanceMsg::HoveredInstance(None)));

                instances = instances.push(wrapped);
            }
        };

        match scanned_instances.is_empty() {
            true => no_instances.into(),
            false => instances.wrap().into(),
        }
    }

    pub(crate) fn view_instance_base(&self) -> Element<'_, Message> {
        row![
            self.view_instance_menu_sidebar(),
            scrollable(container(self.view_instance_grid()).padding(PAGE_PADDING))
                .width(Fill)
                .height(Fill)
        ]
        .into()
    }

    pub(crate) fn view_forge_progress(&self) -> Element<'_, Message> {
        column![
            row![
                progress_bar(
                    0.0..=1.0,
                    self.forge_popup.step as f32 / self.forge_popup.total as f32
                )
                .girth(8)
                .style(|theme: &iced::Theme| {
                    let mut style = progress_bar::primary(theme);
                    style.border = iced::Border {
                        color: iced::Color::TRANSPARENT,
                        width: 0.0,
                        radius: 6.0.into(),
                    };
                    style
                }),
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

    pub(crate) fn view_forge_errors(&self) -> Element<'_, Message> {
        column![
            scrollable(
                text(&self.forge_error_popup.error)
                    .font(match self.settings.logging_family() {
                        Some(f) => Font::with_family(*f),
                        None => Font::MONOSPACE,
                    })
                    .size(16.0)
            )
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
        if self.download_progress.is_some() {
            return responsive(|size| {
                let (element, label) = self.view_downloads_popup();
                dialog(true, self.view_instance_base(), element)
                    .title(label)
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.7)
                    .max_height(size.height * 0.8)
                    .into()
            })
            .into();
        }

        // Return... if there are errors on downloads
        if self.download_error_popup.open {
            return responsive(|size| {
                dialog(
                    true,
                    self.view_instance_base(),
                    self.view_download_errors_popup(),
                )
                .title(fl!("download-errors-title"))
                .on_press(Message::Dummy)
                .max_width(size.width * 0.7)
                .max_height(size.height * 0.7)
                .into()
            })
            .into();
        }

        // Return SLIGHTLY early if there's download prep
        if self.download_prep.is_some() {
            return responsive(|size| {
                dialog(true, self.view_instance_base(), self.view_download_prep())
                    .title(fl!("download-prep-title"))
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.4)
                    .max_height(size.height * 0.4)
                    .into()
            })
            .into();
        }

        if self.forge_popup.open {
            let forge_title = self.forge_popup.title.as_str();

            return responsive(|size| {
                dialog(true, self.view_instance_base(), self.view_forge_progress())
                    .title(fl!("forge-title", name = forge_title))
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.5)
                    .max_height(size.height * 0.4)
                    .into()
            })
            .into();
        }

        if self.forge_error_popup.open {
            let forge_title = self.forge_error_popup.title.as_str();

            return responsive(|size| {
                dialog(true, self.view_instance_base(), self.view_forge_errors())
                    .title(fl!("forge-errors", name = forge_title))
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.5)
                    .max_height(size.height * 0.5)
                    .into()
            })
            .into();
        }

        responsive(|size| {
            dialog(
                self.instance_popup.open,
                self.view_instance_base(),
                self.view_instance_creation().map(Message::InstancePopup),
            )
            .title(fl!("inst-creation-title"))
            .on_press(Message::InstancePopup(InstancePopupMessage::Cancel))
            .max_width(size.width * 0.6)
            .max_height(size.height * 1.0)
            .into()
        })
        .into()
    }
}
