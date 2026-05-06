use crate::fl;
use crate::utils::{FORM_SPACING, PAGE_SPACING, SUB_TITLE_SIZE, TIGHT_SPACING};
use crate::widgets::Linear;
use crate::{
    App, handlers::instance_creation::InstancePopupMessage, instances::Loader, moyang::VersionType,
};

use iced::Alignment::Center;
use iced::{
    Element,
    Length::Fill,
    widget::{Row, button, column, container, radio, row, scrollable, text, text_input, tooltip},
};
use sweeten::widget::Column;

pub const VERSION_TYPES: [VersionType; 4] = [
    VersionType::Release,
    VersionType::Snapshot,
    VersionType::OldBeta,
    VersionType::OldAlpha,
];

pub const LOADER_LIST: [Loader; 5] = [
    Loader::Vanilla,
    Loader::Fabric,
    Loader::Quilt,
    Loader::NeoForge,
    Loader::Forge,
];

impl App {
    pub(crate) fn view_instance_creation(&self) -> Element<'_, InstancePopupMessage> {
        let game_versions: Element<'_, InstancePopupMessage> = match &self.cached_vm {
            Some(vm) => scrollable(
                vm.versions
                    .iter()
                    .filter(|v| v.version_type == self.instance_popup.ver_type)
                    .filter(|v| v.id.contains(&self.instance_popup.ver_search))
                    .fold(
                        Column::new()
                            .spacing(FORM_SPACING)
                            .id(self.instance_popup.column_id.clone()),
                        |col, version| {
                            let selected = version.id == self.instance_popup.meta.version;
                            let supported = match self.instance_popup.meta.install.loader() {
                                Loader::Vanilla => true,
                                Loader::Fabric => self.cached_fabric_versions.contains(&version.id),
                                Loader::Quilt => self.cached_quilt_versions.contains(&version.id),
                                Loader::Forge => {
                                    self.cached_forge_versions.contains_key(&version.id)
                                }
                                Loader::NeoForge => {
                                    self.cached_neoforge_versions.contains_key(&version.id)
                                }
                            };

                            col.push(
                                button(if supported {
                                    text(&version.id)
                                } else {
                                    text(fl!(
                                        "inst-creation-modlnotsupported",
                                        version = version.id.as_str()
                                    ))
                                })
                                .on_press_maybe(supported.then(|| {
                                    InstancePopupMessage::VersionChange(version.id.clone())
                                }))
                                .width(Fill)
                                .style(if !supported {
                                    button::subtle
                                } else if selected {
                                    button::primary
                                } else {
                                    button::secondary
                                }),
                            )
                        },
                    ),
            )
            .id(self.instance_popup.scrollable_id.clone())
            .height(150)
            .into(),
            None => container(Linear::new()).center_x(Fill).into(),
        };

        let refresh_button = button(text(fl!("refresh"))).on_press_maybe(
            self.cached_vm
                .is_some()
                .then(|| InstancePopupMessage::Refresh),
        );

        let selected_ver_type = Some(self.instance_popup.ver_type);
        let on_ver_type = |v| InstancePopupMessage::VersionTypeChange(v);

        let type_str = |t: &VersionType| match t {
            VersionType::Release => "release",
            VersionType::Snapshot => "snapshot",
            VersionType::OldBeta => "beta",
            VersionType::OldAlpha => "alpha",
        };

        let loader = self.instance_popup.meta.install.loader();

        let version_row = VERSION_TYPES
            .iter()
            .fold(Row::new().spacing(FORM_SPACING), |r, kind| {
                let t = type_str(kind);
                r.push(tooltip(
                    radio(
                        fl!("version-type", kind = t),
                        *kind,
                        selected_ver_type,
                        on_ver_type,
                    ),
                    container(text(fl!("version-type-desc", kind = t)))
                        .max_width(250)
                        .style(container::bordered_box),
                    tooltip::Position::FollowCursor,
                ))
            });

        let selected_loader = Some(loader);
        let on_loader = |l| InstancePopupMessage::LoaderChange {
            loader: l,
            version: None,
        };

        let loader_info = |t: &Loader| match t {
            Loader::Vanilla => ("vanilla", self.cached_vm.is_some()),
            Loader::Fabric => (
                "fabric",
                !self.cached_fabric_loaders.is_empty() && !self.cached_fabric_versions.is_empty(),
            ),
            Loader::Quilt => (
                "quilt",
                !self.cached_quilt_loaders.is_empty() && !self.cached_quilt_versions.is_empty(),
            ),
            Loader::NeoForge => ("neoforge", !self.cached_neoforge_versions.is_empty()),
            Loader::Forge => ("forge", !self.cached_forge_versions.is_empty()),
        };

        let loader_row = LOADER_LIST.iter().fold(
            Row::new().spacing(FORM_SPACING).align_y(Center),
            |r, kind| {
                let t = loader_info(kind);
                let mut c = t.0.chars();
                r.push(tooltip(
                    if t.1 {
                        radio(
                            c.next()
                                .map(|f| f.to_uppercase().to_string() + c.as_str())
                                .unwrap_or_default(),
                            *kind,
                            selected_loader,
                            on_loader,
                        )
                        .into()
                    } else {
                        Element::from(Linear::new())
                    },
                    container(text(fl!("modloader-desc", loader = t.0)))
                        .max_width(250)
                        .style(container::bordered_box),
                    tooltip::Position::FollowCursor,
                ))
            },
        );

        let is_modded = !matches!(loader, Loader::Vanilla);

        column![
            text(fl!("inst-creation-name")).size(SUB_TITLE_SIZE),
            text_input(&fl!("inst-creation-name-input"), &self.instance_popup.name)
                .on_input(|s| InstancePopupMessage::NameChange(s)),
            (!self.instance_popup.slugified_name.is_empty()).then(|| text(
                &self.instance_popup.slugified_name
            )
            .style(text::secondary)
            .wrapping(text::Wrapping::None)
            .ellipsis(text::Ellipsis::End)
            .size(12.0)),
            version_row,
            text_input(&fl!("search"), &self.instance_popup.ver_search)
                .on_input(|s| InstancePopupMessage::SearchChange(s)),
            game_versions,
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
                scrollable(loader_list.iter().fold(
                    Column::new().spacing(TIGHT_SPACING),
                    |col, version| {
                        col.push(
                            button(*version)
                                .on_press(InstancePopupMessage::LoaderChange {
                                    loader: loader,
                                    version: Some(version.to_string()),
                                })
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
                    },
                ))
                .height(100)
            }),
            // Sadly, in this row we have to use raw buttons, no way around it...
            row![
                button(text(fl!("create"))).on_press(InstancePopupMessage::Create),
                refresh_button,
                (!self.instance_popup.errors.is_empty()).then(|| {
                    let msg = self
                        .instance_popup
                        .errors
                        .iter()
                        .map(|k| fl!("inst-creation-err", kind = k.to_string()))
                        .collect::<Vec<_>>()
                        .join("\n");
                    text(msg)
                })
            ]
            .spacing(TIGHT_SPACING),
        ]
        .spacing(PAGE_SPACING)
        .into()
    }
}
