use crate::widgets::Circular;
use crate::{
    App, Message,
    instances::Loader,
    moyang::VersionType,
    types::InstancePopupMessage,
    utils::{tr, trs, ui_utils},
};
use iced::{
    Element,
    Length::{Fill, Shrink},
    widget::{
        Column, Row, button, column, container, radio, row, scrollable, text, text_input, tooltip,
    },
};

impl App {
    pub(crate) fn view_instance_creation(&self) -> Element<'_, Message> {
        let mut version_column: Column<'_, Message> = column![].spacing(6);

        if let Some(vm) = &self.cached_vm {
            for version in vm
                .versions
                .iter()
                .filter(|v| v.version_type == self.instance_popup.ver_type)
                .filter(|v| v.id.contains(&self.instance_popup.ver_search))
            {
                let id = version.id.clone();
                let selected = id == self.instance_popup.meta.version;
                let supported = match self.instance_popup.meta.loader {
                    Loader::Fabric => self
                        .cached_fabric_versions
                        .as_ref()
                        .map(|lv| lv.iter().any(|fv| fv.version == id))
                        .unwrap_or(true),
                    Loader::Quilt => self
                        .cached_quilt_versions
                        .as_ref()
                        .map(|lv| lv.iter().any(|fv| fv.version == id))
                        .unwrap_or(true),
                    Loader::Forge => self
                        .cached_forge_versions
                        .as_ref()
                        .map(|lv| lv.contains(&id))
                        .unwrap_or(true),
                    Loader::NeoForge => self
                        .cached_neoforge_versions
                        .as_ref()
                        .map(|lv| lv.contains(&id))
                        .unwrap_or(true),
                    _ => true,
                };
                let element: Element<'_, Message> = if supported {
                    text(id.clone()).into()
                } else {
                    text(t!(
                        "instance_creation_popup.modl_not_supported",
                        version = id.clone()
                    ))
                    .into()
                };

                version_column = version_column.push(
                    button(element)
                        .width(Fill)
                        .on_press_maybe(supported.then_some(Message::InstancePopup(
                            InstancePopupMessage::VersionChange(id),
                        )))
                        .style(if !supported {
                            button::subtle
                        } else if selected {
                            button::primary
                        } else {
                            button::secondary
                        }),
                )
            }
        } else {
            version_column = version_column.push(Circular::new().size(64.0).bar_height(4.0))
        }

        let refresh_button = button(tr("misc.refresh"))
            .on_press_maybe(
                self.cached_vm
                    .as_ref()
                    .map(|_| Message::InstancePopup(InstancePopupMessage::Refresh)),
            )
            .height(32)
            .width(Shrink);

        let selected = Some(self.instance_popup.meta.loader);
        let on_loader = |l| Message::InstancePopup(InstancePopupMessage::LoaderChange(l));

        let selected_ver_type = Some(self.instance_popup.ver_type);
        let on_ver_type = |v| Message::InstancePopup(InstancePopupMessage::VersionTypeChange(v));

        let version_type = [
            (
                VersionType::Release,
                "instance_creation_popup.release",
                "instance_creation_popup.release_description",
            ),
            (
                VersionType::Snapshot,
                "instance_creation_popup.snapshot",
                "instance_creation_popup.snapshot_description",
            ),
            (
                VersionType::OldBeta,
                "instance_creation_popup.beta",
                "instance_creation_popup.beta_description",
            ),
            (
                VersionType::OldAlpha,
                "instance_creation_popup.alpha",
                "instance_creation_popup.alpha_description",
            ),
        ];

        let version_row = version_type
            .iter()
            .fold(Row::new().spacing(6), |r, ver_type| {
                r.push(tooltip(
                    radio(t!(ver_type.1), ver_type.0, selected_ver_type, on_ver_type),
                    container(tr(ver_type.2))
                        .max_width(250)
                        .style(container::bordered_box),
                    tooltip::Position::FollowCursor,
                ))
            });

        let loader_type = [
            (
                Loader::Vanilla,
                "Vanilla",
                "instance_creation_popup.vanilla_description",
                self.cached_vm.is_some(),
            ),
            (
                Loader::Fabric,
                "Fabric",
                "instance_creation_popup.fabric_description",
                self.cached_fabric_versions.is_some(),
            ),
            (
                Loader::Quilt,
                "Quilt",
                "instance_creation_popup.quilt_description",
                self.cached_quilt_versions.is_some(),
            ),
            (
                Loader::NeoForge,
                "NeoForge",
                "instance_creation_popup.neoforge_description",
                self.cached_neoforge_versions.is_some(),
            ),
            (
                Loader::Forge,
                "Forge",
                "instance_creation_popup.forge_description",
                self.cached_forge_versions.is_some(),
            ),
        ];

        let loader_row = loader_type.iter().fold(Row::new().spacing(6), |r, l| {
            r.push(tooltip(
                if l.3 {
                    radio(l.1, l.0, selected, on_loader).into()
                } else {
                    Element::from(Circular::new().size(32.0).bar_height(2.0))
                },
                container(tr(l.2))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor,
            ))
        });

        column![
            ui_utils::sub_title(t!("instance_creation_popup.profile_name")),
            text_input(
                &trs("instance_creation_popup.profile_name_input"),
                &self.instance_popup.name
            )
            .on_input(|s| Message::InstancePopup(InstancePopupMessage::NameChange(s))),
            version_row,
            text_input(
                &trs("instance_creation_popup.search_input"),
                &self.instance_popup.ver_search
            )
            .on_input(|s| Message::InstancePopup(InstancePopupMessage::SearchChange(s))),
            scrollable(version_column).height(150),
            loader_row,
            // Sadly, in this row we have to use raw buttons, no way around it...
            row![
                button(tr("misc.create"))
                    .on_press(Message::InstancePopup(InstancePopupMessage::Create)),
                refresh_button,
                (!self.instance_popup.errors.is_empty()).then(|| {
                    let msg = self
                        .instance_popup
                        .errors
                        .iter()
                        .map(|k| trs(k))
                        .collect::<Vec<_>>()
                        .join("\n");
                    text(msg)
                })
            ]
            .spacing(8),
        ]
        .spacing(8)
        .into()
    }
}
