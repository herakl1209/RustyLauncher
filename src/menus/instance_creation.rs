use crate::fl;
use crate::stylefns::{button_with_radius, quick_tooltip, text_input_with_radius};
use crate::utils::{FORM_SPACING, PAGE_SPACING, SCROLLABLE_SPACING, SUB_TITLE_SIZE, TIGHT_SPACING};
use crate::{
    App,
    handlers::instance_creation::{InstancePopupMessage, ManifestLoadable},
    instances::Loader,
    moyang::VersionType,
};
use iced::{
    Center, Element, Fill,
    Length::Fit,
    border,
    widget::{
        Row, button, center, column, combo_box, container, row, scrollable, svg, text, text_input,
        tooltip,
    },
};
use sweeten::widget::{Column, checkbox};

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
        let selected_loader = self.instance_popup.meta.install.loader();

        let game_versions: Element<'_, InstancePopupMessage> = match &self.cached_vm {
            ManifestLoadable::Loading | ManifestLoadable::NotAsked => {
                center(text(fl!("loading")).size(SUB_TITLE_SIZE))
                    .height(150)
                    .width(Fill)
                    .into()
            }
            ManifestLoadable::Failed(e) => {
                center(text(e).size(SUB_TITLE_SIZE).font(self.monospace_font()))
                    .height(150)
                    .width(Fill)
                    .into()
            }
            ManifestLoadable::Loaded(manifest) => scrollable(
                Column::with_children(
                    manifest
                        .versions
                        .iter()
                        .filter(|v| self.instance_popup.version_type.contains(&v.version_type))
                        .filter(|v| v.id.contains(&self.instance_popup.search))
                        .map(|version| {
                            let selected = version.id == self.instance_popup.meta.version;
                            let supported = match selected_loader {
                                Loader::Fabric => self
                                    .cached_fabric_versions
                                    .maybe_get()
                                    .is_some_and(|v| v.game_versions.contains(&version.id)),
                                Loader::Quilt => self
                                    .cached_quilt_versions
                                    .maybe_get()
                                    .is_some_and(|v| v.game_versions.contains(&version.id)),
                                Loader::NeoForge => {
                                    self.cached_neoforge_versions.maybe_get().is_some_and(|v| {
                                        v.keys().any(|neo_version| neo_version == &version.id)
                                    })
                                }
                                Loader::Forge => {
                                    self.cached_forge_versions.maybe_get().is_some_and(|v| {
                                        v.keys().any(|forge_version| forge_version == &version.id)
                                    })
                                }
                                Loader::Vanilla => true,
                            };

                            button(if supported {
                                text(&version.id)
                            } else {
                                text(fl!(
                                    "inst-creation-modlnotsupported",
                                    version = version.id.as_str()
                                ))
                            })
                            .on_press_maybe(
                                supported.then(|| {
                                    InstancePopupMessage::VersionChange(version.id.clone())
                                }),
                            )
                            .width(Fill)
                            .style(if !supported {
                                button::subtle
                            } else if selected {
                                button::primary
                            } else {
                                button::secondary
                            })
                            .into()
                        }),
                )
                .spacing(FORM_SPACING)
                .width(Fill)
                .id(self.instance_popup.column_id.clone()),
            )
            .height(150)
            .width(Fill)
            .id(self.instance_popup.scrollable_id.clone())
            .spacing(SCROLLABLE_SPACING)
            .into(),
        };

        let refresh_button = button(text(fl!("refresh"))).on_press_maybe(
            (!self.cached_vm.is_loading()).then_some(InstancePopupMessage::Refresh),
        );

        let version_row = Row::with_children(VERSION_TYPES.iter().map(|kind| {
            tooltip(
                checkbox(self.instance_popup.version_type.contains(kind))
                    .label(match kind {
                        VersionType::Release => fl!("version-type-release"),
                        VersionType::Snapshot => fl!("version-type-snapshot"),
                        VersionType::OldBeta => fl!("version-type-beta"),
                        VersionType::OldAlpha => fl!("version-type-alpha"),
                    })
                    .on_toggle(|toggle| InstancePopupMessage::VersionTypeChange { kind, toggle }),
                quick_tooltip(match kind {
                    VersionType::Release => fl!("version-type-release", "description"),
                    VersionType::Snapshot => fl!("version-type-snapshot", "description"),
                    VersionType::OldBeta => fl!("version-type-beta", "description"),
                    VersionType::OldAlpha => fl!("version-type-alpha", "description"),
                }),
                tooltip::Position::Bottom,
            )
            .into()
        }))
        .spacing(FORM_SPACING);

        let loader_row =
            Row::with_children(LOADER_LIST.iter().enumerate().map(|(index, loader)| {
                let (loading, error) = match loader {
                    Loader::Vanilla => (false, None),
                    Loader::Fabric => (
                        self.cached_fabric_versions.is_loading(),
                        self.cached_fabric_versions.error(),
                    ),
                    Loader::Quilt => (
                        self.cached_quilt_versions.is_loading(),
                        self.cached_quilt_versions.error(),
                    ),
                    Loader::NeoForge => (
                        self.cached_neoforge_versions.is_loading(),
                        self.cached_neoforge_versions.error(),
                    ),
                    Loader::Forge => (
                        self.cached_forge_versions.is_loading(),
                        self.cached_forge_versions.error(),
                    ),
                };

                let radius = if index == (LOADER_LIST.len() - 1) {
                    border::right(4.0)
                } else if index == 0 {
                    border::left(4.0)
                } else {
                    border::radius(0.0)
                };

                let loader_button: iced::widget::Button<'_, InstancePopupMessage> =
                    button(if error.is_none() {
                        Element::from(text(if !loading {
                            loader.to_string()
                        } else {
                            fl!("loading")
                        }))
                    } else {
                        row![crate::icons::x(), text(loader.to_string())]
                            .spacing(TIGHT_SPACING)
                            .align_y(Center)
                            .into()
                    })
                    .on_press_maybe(
                        (!loading & error.is_none())
                            .then_some(InstancePopupMessage::LoaderChange(*loader)),
                    )
                    .style(button_with_radius(
                        if loading || error.is_some() {
                            button::subtle
                        } else if *loader == selected_loader {
                            button::primary
                        } else {
                            button::secondary
                        },
                        radius,
                    ));

                if loading {
                    return loader_button.into();
                };

                let tooltip_content: Element<'_, InstancePopupMessage> = if let Some(err) = error {
                    container(text(err).font(self.monospace_font()))
                        .width(Fit.max(300))
                        .padding(2)
                        .style(container::rounded_box)
                        .into()
                } else {
                    quick_tooltip(match loader {
                        Loader::Vanilla => fl!("modloader-desc-vanilla"),
                        Loader::Fabric => fl!("modloader-desc-fabric"),
                        Loader::Quilt => fl!("modloader-desc-quilt"),
                        Loader::NeoForge => fl!("modloader-desc-neoforge"),
                        Loader::Forge => fl!("modloader-desc-forge"),
                    })
                    .into()
                };

                tooltip(loader_button, tooltip_content, tooltip::Position::Top).into()
            }))
            .spacing(1)
            .align_y(Center);

        column![
            text(fl!("inst-creation-name")).size(SUB_TITLE_SIZE),
            row![
                text_input(&fl!("inst-creation-name-input"), &self.instance_popup.name)
                    .on_input(InstancePopupMessage::NameChange)
                    .style(text_input_with_radius(
                        text_input::default,
                        border::left(2.0)
                    )),
                button(crate::icons::revert())
                    .on_press_maybe(
                        (self.instance_popup.name_changed && !self.cached_vm.is_loading())
                            .then_some(InstancePopupMessage::RevertName)
                    )
                    .style(button_with_radius(button::primary, border::right(2.0)))
            ]
            .align_y(Center),
            (!self.instance_popup.slugified_name.is_empty()).then(|| text!(
                "@{}",
                &self.instance_popup.slugified_name
            )
            .style(text::secondary)
            .wrapping(text::Wrapping::None)
            .ellipsis(text::Ellipsis::End)
            .size(12.0)),
            version_row,
            text_input("", &self.instance_popup.search)
                .icon(crate::icons::search_input())
                .on_input(InstancePopupMessage::SearchChange),
            game_versions,
            loader_row,
            self.instance_popup
                .modloader_state
                .as_ref()
                .map(move |state| {
                    // Combobox is arguably better here, because it allows the users to search and most people just want the stable version.
                    let loader_version = self
                        .instance_popup
                        .meta
                        .install
                        .loader_version()
                        .map(String::from);
                    row![
                        svg(match selected_loader {
                            Loader::Fabric => crate::icons::FABRIC_SVG.clone(),
                            Loader::Quilt => crate::icons::QUILT_SVG.clone(),
                            Loader::NeoForge => crate::icons::NEOFORGE_SVG.clone(),
                            Loader::Forge => crate::icons::FORGE_SVG.clone(),
                            Loader::Vanilla =>
                                unreachable!("in vanilla, modloader_state should be None"),
                        })
                        .style(|theme: &iced::Theme, _status: svg::Status| {
                            svg::Style {
                                color: Some(theme.seed().text),
                            }
                        })
                        .height(32)
                        .width(32),
                        combo_box(
                            state,
                            &fl!("inst-creation-pick-modloader-version"),
                            loader_version.as_ref(),
                            InstancePopupMessage::LoaderVersionChange
                        )
                    ]
                    .align_y(Center)
                    .spacing(TIGHT_SPACING)
                }),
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
