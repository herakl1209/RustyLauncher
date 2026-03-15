use crate::instances::Loader;
use crate::moyang::VersionType;
use crate::utils::{page_title, sub_title, themed_container, tr, trs};
use crate::{App, InstanceConfMsg, InstancePopupMessage, Message};
use iced::Alignment::Center;
use iced::widget::text::Wrapping;
use iced::widget::{
    Button, Column, Row, button, center, column, container, mouse_area, radio, row, scrollable,
    stack, text, text_input, tooltip,
};
use iced::{Element, Fill};
use iced_aw::Spinner;
use iced_aw::Wrap;
use iced_aw::helpers::card;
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
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }

    pub(crate) fn view_instance_menu(&self) -> Element<'_, Message> {
        let mut instances: Column<'_, Message> = column![].spacing(8).padding(10);

        let Some(scanned_instances) = &self.cached_instances else {
            return center(
                column![
                    Spinner::new().width(100).height(100).circle_radius(10.0),
                    tr("instances_menu.waiting_profiles").size(32)
                ]
                .align_x(Center)
                .spacing(5),
            )
            .into();
        };

        if !scanned_instances.is_empty() {
            let mut wrap = Wrap::with_elements(vec![]).spacing(8.0).line_spacing(8.0);

            for instance in scanned_instances.iter() {
                let Some(name) = instance.path.file_name() else {
                    continue;
                };

                let path = instance.path.clone();
                let is_hovered = self.hovered_instance.as_ref() == Some(&path);
                let display_name = name.to_string_lossy().into_owned();

                let card = if is_hovered {
                    container(
                        column![
                            ellipsized_text(display_name).size(12).height(16),
                            row![
                                button(crate::icons::play())
                                    .on_press(Message::Dummy)
                                    .style(button::success),
                                button(crate::icons::settings()).on_press(Message::InstanceConf(
                                    InstanceConfMsg::Open(instance.clone())
                                )),
                                button(crate::icons::delete())
                                    .on_press(Message::Dummy)
                                    .style(button::danger)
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
                    .on_enter(Message::HoveredInstance(Some(path.clone())))
                    .on_exit(Message::HoveredInstance(None));

                wrap = wrap.push(wrapped);
            }

            instances = instances.push(wrap);
        } else {
            instances = instances.push(page_title(t!("instances_menu.no_profiles")))
        };

        let base = row![
            // sidebar
            self.view_instance_menu_sidebar(),
            // content
            scrollable(instances).width(Fill).height(Fill)
        ]
        .height(Fill);

        if self.instance_popup.open {
            stack![base, center(self.view_instance_creation())].into()
        } else if self.instance_settings_popup.open {
            stack![base, center(self.view_instance_settings())].into()
        } else {
            base.into()
        }
    }

    pub(crate) fn view_instance_creation(&self) -> Element<'_, Message> {
        let mut version_column: Column<'_, Message> = column![].spacing(6);

        if let Some(vm) = &self.cached_vm {
            for version in vm
                .versions
                .iter()
                .filter(|v| v.version_type == self.instance_popup.ver_type)
            {
                let id = version.id.clone();
                let selected = id == self.instance_popup.meta.version;
                version_column = version_column.push(
                    button(text(id.clone()))
                        .width(Fill)
                        .on_press(Message::InstancePopup(InstancePopupMessage::VersionChange(
                            id,
                        )))
                        .style(if selected {
                            button::primary
                        } else {
                            button::secondary
                        }),
                )
            }
        } else {
            version_column =
                version_column.push(Spinner::new().width(32).height(32).circle_radius(5.0))
        }

        let mut refresh_button: Button<'_, Message> = button(tr("misc.refresh"));

        if self.cached_vm.is_some() {
            refresh_button =
                refresh_button.on_press(Message::InstancePopup(InstancePopupMessage::Refresh));
        }

        let selected = Some(self.instance_popup.meta.loader);
        let on_loader = |l| Message::InstancePopup(InstancePopupMessage::LoaderChange(l));

        let selected_ver_type = Some(self.instance_popup.ver_type);
        let on_ver_type = |v| Message::InstancePopup(InstancePopupMessage::VersionTypeChange(v));

        let version_row: Row<'_, Message> = row![
            tooltip(
                radio(
                    t!("instance_creation_popup.release"),
                    VersionType::Release,
                    selected_ver_type,
                    on_ver_type
                ),
                container(tr("instance_creation_popup.release_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio(
                    t!("instance_creation_popup.snapshot"),
                    VersionType::Snapshot,
                    selected_ver_type,
                    on_ver_type
                ),
                container(tr("instance_creation_popup.snapshot_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio(
                    t!("instance_creation_popup.beta"),
                    VersionType::OldBeta,
                    selected_ver_type,
                    on_ver_type
                ),
                container(tr("instance_creation_popup.beta_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio(
                    t!("instance_creation_popup.alpha"),
                    VersionType::OldAlpha,
                    selected_ver_type,
                    on_ver_type
                ),
                container(tr("instance_creation_popup.alpha_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            )
        ]
        .spacing(12);

        let loader_row = row![
            tooltip(
                radio("Vanilla", Loader::Vanilla, selected, on_loader),
                container(tr("instance_creation_popup.vanilla_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Fabric", Loader::Fabric, selected, on_loader),
                container(tr("instance_creation_popup.fabric_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Quilt", Loader::Quilt, selected, on_loader),
                container(tr("instance_creation_popup.quilt_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("NeoForge", Loader::NeoForge, selected, on_loader),
                container(tr("instance_creation_popup.neoforge_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Forge", Loader::Forge, selected, on_loader),
                container(tr("instance_creation_popup.forge_description"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ),
        ]
        .spacing(12);

        let placeholder = trs("instance_creation_popup.profile_name_input");
        let name = self.instance_popup.name.clone(); // required to.. fix borrowed data escaping
        let errors = self.instance_popup.errors.clone(); // also required

        card(
            tr("instance_creation_popup.profile_creation_title"),
            column![
                sub_title(t!("instance_creation_popup.profile_name")),
                text_input(&placeholder, &name)
                    .on_input(|s| Message::InstancePopup(InstancePopupMessage::NameChange(s))),
                version_row,
                scrollable(version_column).height(300),
                loader_row,
                row![
                    button(tr("misc.create"))
                        .on_press(Message::InstancePopup(InstancePopupMessage::Create)),
                    refresh_button,
                    text(errors)
                ]
                .spacing(8)
            ]
            .spacing(8),
        )
        .on_close(Message::InstancePopup(InstancePopupMessage::Cancel))
        .width(550)
        .into()
    }
}
