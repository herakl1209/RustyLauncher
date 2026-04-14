use crate::widgets::Circular;
use crate::{
    App, Message,
    handlers::instance_creation::InstancePopupMessage,
    instances::Loader,
    moyang::VersionType,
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
                let selected = version.id == self.instance_popup.meta.version;
                let supported = match self.instance_popup.meta.install.loader() {
                    Loader::Vanilla => true,
                    Loader::Fabric => self.cached_fabric_versions.contains(&version.id),
                    Loader::Quilt => self.cached_quilt_versions.contains(&version.id),
                    Loader::Forge => self.cached_forge_versions.contains_key(&version.id),
                    Loader::NeoForge => self.cached_neoforge_versions.contains_key(&version.id),
                };

                version_column = version_column.push(
                    button(if supported {
                        text(&version.id)
                    } else {
                        text(t!(
                            "instance_creation_popup.modl_not_supported",
                            version = version.id
                        ))
                    })
                    .on_press_maybe(supported.then(|| {
                        Message::InstancePopup(InstancePopupMessage::VersionChange(
                            version.id.clone(),
                        ))
                    }))
                    .width(Fill)
                    .style(if !supported {
                        button::subtle
                    } else if selected {
                        button::primary
                    } else {
                        button::secondary
                    }),
                );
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

        let loader = self.instance_popup.meta.install.loader();

        let version_row =
            version_type
                .iter()
                .fold(Row::new().spacing(6), |r, (kind, name, desc)| {
                    r.push(tooltip(
                        radio(t!(*name), *kind, selected_ver_type, on_ver_type),
                        container(tr(desc))
                            .max_width(250)
                            .style(container::bordered_box),
                        tooltip::Position::FollowCursor,
                    ))
                });

        let selected_loader = Some(loader);
        let on_loader = |l| {
            Message::InstancePopup(InstancePopupMessage::LoaderChange {
                loader: l,
                version: None,
            })
        };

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
                !self.cached_fabric_loaders.is_empty() && !self.cached_fabric_versions.is_empty(),
            ),
            (
                Loader::Quilt,
                "Quilt",
                "instance_creation_popup.quilt_description",
                !self.cached_quilt_loaders.is_empty() && !self.cached_quilt_versions.is_empty(),
            ),
            (
                Loader::NeoForge,
                "NeoForge",
                "instance_creation_popup.neoforge_description",
                !self.cached_neoforge_versions.is_empty(),
            ),
            (
                Loader::Forge,
                "Forge",
                "instance_creation_popup.forge_description",
                !self.cached_forge_versions.is_empty(),
            ),
        ];

        let loader_row =
            loader_type
                .iter()
                .fold(Row::new().spacing(6), |r, (loader, name, desc, loaded)| {
                    r.push(tooltip(
                        if *loaded {
                            radio(*name, *loader, selected_loader, on_loader).into()
                        } else {
                            Element::from(Circular::new().size(32.0).bar_height(2.0))
                        },
                        container(tr(desc))
                            .max_width(250)
                            .style(container::bordered_box),
                        tooltip::Position::FollowCursor,
                    ))
                });

        let is_modded = !matches!(loader, Loader::Vanilla);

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
            is_modded.then(|| {
                let loader_list: Vec<&str> = match loader {
                    Loader::Fabric => self
                        .cached_fabric_loaders
                        .iter()
                        .map(|s| s.as_str())
                        .collect(),
                    Loader::Quilt => self
                        .cached_quilt_loaders
                        .iter()
                        .map(|s| s.as_str())
                        .collect(),
                    Loader::NeoForge => self
                        .cached_neoforge_versions
                        .get(&self.instance_popup.meta.version)
                        .map(|v| v.iter().rev().map(|s| s.as_str()).collect())
                        .unwrap_or_default(),
                    Loader::Forge => self
                        .cached_forge_versions
                        .get(&self.instance_popup.meta.version)
                        .map(|v| v.iter().map(|s| s.as_str()).collect())
                        .unwrap_or_default(),
                    Loader::Vanilla => unreachable!(),
                };
                // It is never going to be empty. We know this because of the fallback versions, etc
                scrollable(
                    loader_list
                        .iter()
                        .fold(Column::new().spacing(4), |col, version| {
                            col.push(
                                button(*version)
                                    .on_press(Message::InstancePopup(
                                        InstancePopupMessage::LoaderChange {
                                            loader: loader,
                                            version: Some(version.to_string()),
                                        },
                                    ))
                                    .style(
                                        if Some(*version)
                                            == self.instance_popup.meta.install.loader_version()
                                        {
                                            button::primary
                                        } else {
                                            button::secondary
                                        },
                                    )
                                    .width(Fill),
                            )
                        }),
                )
                .height(100)
            }),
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
