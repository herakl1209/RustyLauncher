use crate::instances::{Loader, scan_instances};
use crate::moyang::VersionType;
use crate::utils::{page_title, sub_title, themed_button, themed_container, tr, trs};
use crate::{App, InstancePopupMessage, Message};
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

        let scanned_instances = scan_instances(&self.data_path.join("instances"));

        if !scanned_instances.is_empty() {
            let mut wrap = Wrap::with_elements(vec![]).spacing(8.0).line_spacing(8.0);

            for instance in &scanned_instances {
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
                                    .style(themed_button(false, 4.0)),
                                button(crate::icons::settings())
                                    .on_press(Message::Dummy)
                                    .style(themed_button(false, 4.0)),
                                button(crate::icons::delete())
                                    .on_press(Message::Dummy)
                                    .style(themed_button(false, 4.0))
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
                .style(themed_container(is_hovered, 0.0))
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
                        .style(themed_button(selected, 4.0)),
                )
            }
        } else {
            version_column =
                version_column.push(Spinner::new().width(32).height(32).circle_radius(5.0))
        }

        let mut refresh_button: Button<'_, Message> =
            button(tr("misc.refresh")).style(themed_button(false, 6.0));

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
                    .style(themed_container(true, 4.0)),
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
                    .style(themed_container(true, 4.0)),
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
                    .style(themed_container(true, 4.0)),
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
                    .style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor
            )
        ]
        .spacing(12);

        let loader_row = row![
            tooltip(
                radio("Vanilla", Loader::Vanilla, selected, on_loader),
                container(tr("instance_creation_popup.vanilla_description"))
                    .max_width(250)
                    .style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Fabric", Loader::Fabric, selected, on_loader),
                container(tr("instance_creation_popup.fabric_description"))
                    .max_width(250)
                    .style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Quilt", Loader::Quilt, selected, on_loader),
                container(tr("instance_creation_popup.quilt_description"))
                    .max_width(250)
                    .style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("NeoForge", Loader::NeoForge, selected, on_loader),
                container(tr("instance_creation_popup.neoforge_description"))
                    .max_width(250)
                    .style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Forge", Loader::Forge, selected, on_loader),
                container(tr("instance_creation_popup.forge_description"))
                    .max_width(250)
                    .style(themed_container(true, 4.0)),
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
                refresh_button,
                row![
                    button(tr("misc.create"))
                        .style(themed_button(false, 6.0))
                        .on_press(Message::InstancePopup(InstancePopupMessage::Create)),
                    button(tr("misc.cancel"))
                        .style(themed_button(false, 6.0))
                        .on_press(Message::InstancePopup(InstancePopupMessage::Cancel)),
                    text(errors)
                ]
                .spacing(8)
            ]
            .spacing(8),
        )
        .width(550)
        .into()
    }
}
