use crate::types::InstanceMsg;
use crate::utils::{themed_container, tr, ui_utils};
use crate::{App, InstanceConfMsg, InstancePopupMessage, Message};
use iced::Alignment::Center;
use iced::widget::text::Wrapping;
use iced::widget::{
    button, center, column, container, grid, mouse_area, responsive, row, scrollable,
};
use iced::{Element, Fill};
use iced_aw::Spinner;
use iced_dialog::dialog;
use iced_palace::widget::ellipsized_text;

impl App {
    pub(crate) fn view_instance_menu_sidebar(&self) -> Element<'_, Message> {
        // sidebar
        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    t!("instances_menu.add_instance"),
                    crate::icons::plus(),
                    Message::InstancePopup(InstancePopupMessage::Open)
                ),
                self.create_sidebar_button(
                    t!("instances_menu.open_folder"),
                    crate::icons::folder(),
                    Message::OpenInstancesFolder
                ),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }

    // Move over the instance grid to a separate function, I don't like the view being so cluttered
    pub(crate) fn view_instance_grid(&self) -> Element<'_, Message> {
        // let mut instances = grid![]
        //     .spacing(8)
        //     .fluid(150)
        //     .height(grid::aspect_ratio(150, 100));
        let mut instances = sweeten::widget::row![]
            .spacing(8)
            .on_drag(|drag| Message::InstanceMsg(InstanceMsg::ReorderInstances(drag)));
        let no_instances = center(ui_utils::page_title(t!("instances_menu.no_profiles")))
            .width(Fill)
            .height(Fill);

        let Some(scanned_instances) = &self.cached_instances else {
            // Return early with a loading menu...
            return center(
                column![
                    Spinner::new().width(64).height(64).circle_radius(15.0),
                    tr("instances_menu.waiting_profiles").size(32)
                ]
                .align_x(Center)
                .spacing(5),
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
                let green_button_icon = match instance.metadata.is_downloaded {
                    true => crate::icons::play(),
                    false => crate::icons::download(),
                };

                let card = if is_hovered {
                    container(
                        column![
                            ellipsized_text(display_name).size(12).height(16),
                            row![
                                button(green_button_icon)
                                    .on_press(Message::InstanceMsg(InstanceMsg::Play))
                                    .style(button::success)
                                    .width(Fill),
                                button(crate::icons::settings())
                                    .on_press(Message::InstanceConf(InstanceConfMsg::Open(
                                        instance.clone()
                                    )))
                                    .width(Fill),
                                button(crate::icons::delete())
                                    .on_press(Message::InstanceConf(InstanceConfMsg::OpenDelete(
                                        instance.clone()
                                    )))
                                    .style(button::danger)
                                    .width(Fill)
                            ]
                            .spacing(2)
                        ]
                        .spacing(4)
                        .align_x(Center),
                    )
                    .padding(8)
                } else {
                    container(center(
                        ellipsized_text(display_name).wrapping(Wrapping::Glyph),
                    ))
                }
                .style(themed_container(is_hovered, 0.0)) // specific niche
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
            scrollable(container(self.view_instance_grid()).padding(10))
                .width(Fill)
                .height(Fill)
        ]
        .into()
    }

    pub(crate) fn view_instance_menu(&self) -> Element<'_, Message> {
        // Return VERY early with downloads if its open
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
                .title(t!("download_msg.error_title"))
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
                    .title(t!("download_prep.title"))
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.4)
                    .max_height(size.height * 0.4)
                    .into()
            })
            .into();
        }

        // Return early with instance popup if it's open
        if self.instance_popup.open {
            return responsive(|size| {
                dialog(
                    true,
                    self.view_instance_base(),
                    self.view_instance_creation(),
                )
                .title(t!("instance_creation_popup.profile_creation_title"))
                .on_press(Message::InstancePopup(InstancePopupMessage::Cancel))
                .max_width(size.width * 0.6)
                .max_height(size.height * 1.0)
                .into()
            })
            .into();
        }

        responsive(|size| {
            let (element, title) = self.view_instance_settings();
            dialog(
                self.instance_settings_popup.open,
                self.view_instance_base(),
                element,
            )
            .title(t!("instance_settings_menu.title", value = title))
            .on_press(Message::InstanceConf(InstanceConfMsg::Close))
            .max_width(size.width * 0.8)
            .max_height(size.height * 0.8)
            .into()
        })
        .into()
    }
}
