use crate::icons::PLUS;
use crate::instances::{Loader, scan_instances};
use crate::moyang::VersionType;
use crate::utils::{page_title, sub_title, themed_button, themed_container};
use crate::{App, InstancePopupMessage, Message};
use iced::widget::{
    Button, Column, Row, button, center, column, container, mouse_area, radio, row, scrollable,
    stack, text, text_input, tooltip,
};
use iced::{Element, Fill};
use iced_aw::helpers::card;

impl App<'_> {
    pub(crate) fn view_instance_menu_sidebar(&self) -> Element<'_, Message> {
        // sidebar
        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    "Add profile",
                    PLUS,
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
            for chunk in scanned_instances.chunks(8) {
                let mut chunk_row: Row<'_, Message> = row![].spacing(8);

                for instance in chunk.iter() {
                    let Some(name) = instance.path.file_name() else {
                        continue;
                    };

                    let content = mouse_area(
                        container(center(text(name.to_string_lossy().into_owned())))
                            .style(themed_container(true, 8.0))
                            .width(100)
                            .height(100),
                    )
                    .on_press(Message::Dummy);

                    chunk_row = chunk_row.push(content);
                }

                instances = instances.push(chunk_row);
            }
        } else {
            instances = instances.push(
                page_title("Looks like you have no profiles yet! Click the add profile button on the sidebar to get started.")
            )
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
                version_column = version_column.push(
                    button(text(&version.id))
                        .width(Fill)
                        .on_press(Message::InstancePopup(InstancePopupMessage::VersionChange(
                            version.id.clone(),
                        )))
                        .style(themed_button(
                            version.id == self.instance_popup.meta.version,
                            4.0,
                        )),
                )
            }
        } else {
            version_column = version_column.push(page_title("Loading..."))
        }

        let mut refresh_button: Button<'_, Message> =
            button("Refresh").style(themed_button(false, 6.0));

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
                radio("Release", VersionType::Release, selected_ver_type, on_ver_type),
                container(text("The stable releases of Minecraft. Recommended.")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio("Snapshots", VersionType::Snapshot, selected_ver_type, on_ver_type),
                container(text("The latest and greatest Minecraft. These have the newest features, but they may be unstable.")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio("Beta", VersionType::OldBeta, selected_ver_type, on_ver_type),
                container(text("The versions of Minecraft before 1.0.")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor
            ),
            tooltip(
                radio("Alpha", VersionType::OldAlpha, selected_ver_type, on_ver_type),
                container(text("The oldest versions of Minecraft.")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor
            )
        ]
        .spacing(12);

        let loader_row = row![
            tooltip(
                radio("Vanilla", Loader::Vanilla, selected, on_loader),
                container(text("Pure minecraft with no modifications")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Fabric", Loader::Fabric, selected, on_loader),
                container(text("Lightweight mod loader. You can get many optimization and QOL mods with it, including Sodium. You can also get some small mods.")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Quilt", Loader::Quilt, selected, on_loader),
                container(text("An alternative to Fabric built on Fabric, with some extra features.")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("NeoForge", Loader::NeoForge, selected, on_loader),
                container(text("A modern continuation of Forge. Aims to be backwards-compatible with Forge but it's not guaranteed.")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
            tooltip(
                radio("Forge", Loader::Forge, selected, on_loader),
                container(text("The modloader with the largest amount of mods available. If your mods are compatible with NeoForge, check it out.")).max_width(250).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ),
        ]
        .spacing(12);

        card(
            text("Profile creation"),
            column![
                sub_title("Profile name"),
                text_input("Enter profile name here...", &self.instance_popup.name)
                    .on_input(|s| Message::InstancePopup(InstancePopupMessage::NameChange(s))),
                version_row,
                scrollable(version_column).height(300),
                loader_row,
                refresh_button,
                row![
                    button("Create")
                        .style(themed_button(false, 6.0))
                        .on_press(Message::InstancePopup(InstancePopupMessage::Create)),
                    button("Cancel")
                        .style(themed_button(false, 6.0))
                        .on_press(Message::InstancePopup(InstancePopupMessage::Cancel)),
                    text(&self.instance_popup.errors)
                ]
                .spacing(8)
            ]
            .spacing(8),
        )
        .width(550)
        .into()
    }
}
