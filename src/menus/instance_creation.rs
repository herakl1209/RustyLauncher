use crate::fl;
use crate::stylefns::{button_with_radius, weak_button};
use crate::utils::{
    FORM_SPACING, PAGE_SPACING, SCROLLABLE_SPACING, SPINNER_LG_BAR, SPINNER_LG_SIZE,
    SUB_TITLE_SIZE, TIGHT_SPACING,
};
use crate::widgets::{Circular, Linear};
use crate::{
    App,
    handlers::instance_creation::{InstancePopupMessage, ManifestLoadable},
    instances::Loader,
    moyang::VersionType,
    stylefns::text_input_with_radius,
};
use iced::widget::right;
use iced::{
    Center, Element, Fill,
    Length::Fit,
    widget::{
        Row, button, center, column, combo_box, container, row, scrollable, svg, text, text_input,
        tooltip,
    },
};
use iced::{border, time};
use sweeten::widget::{Column, checkbox, radio};

pub const VERSION_TYPES: [VersionType; 4] = [
    VersionType::Release,
    VersionType::Snapshot,
    VersionType::OldBeta,
    VersionType::OldAlpha,
];

impl App {
    pub(crate) fn view_instance_creation(&self) -> Element<'_, InstancePopupMessage> {
        let selected_loader = self.instance_popup.meta.install.loader();

        let game_versions: Element<'_, InstancePopupMessage> = match &self.cached_vm {
            ManifestLoadable::Loading | ManifestLoadable::NotAsked => center(
                column![
                    Circular::new()
                        .size(SPINNER_LG_SIZE)
                        .bar_height(SPINNER_LG_BAR),
                    text(fl!("loading")).size(SUB_TITLE_SIZE)
                ]
                .spacing(TIGHT_SPACING),
            )
            .height(150)
            .width(Fill)
            .into(),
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
                text(match kind {
                    VersionType::Release => fl!("version-type-release", "description"),
                    VersionType::Snapshot => fl!("version-type-snapshot", "description"),
                    VersionType::OldBeta => fl!("version-type-beta", "description"),
                    VersionType::OldAlpha => fl!("version-type-alpha", "description"),
                })
                .width(Fit.max(200)),
                tooltip::Position::Bottom,
            )
            .style(container::rounded_box)
            .padding(2)
            .gap(4)
            .delay(time::Duration::from_millis(200))
            .into()
        }))
        .spacing(PAGE_SPACING);

        let loader_row = Row::with_children(Loader::ALL.into_iter().map(|loader| {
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

            let radio_button = radio::single(loader, Some(selected_loader))
                .label(if error.is_none() {
                    if !loading {
                        loader.to_string()
                    } else {
                        fl!("loading")
                    }
                } else {
                    fl!("error")
                })
                .on_toggle_maybe(
                    (!loading && error.is_none()).then_some(InstancePopupMessage::LoaderChange),
                );

            if loading {
                return radio_button.into();
            }

            let tooltip_text = if let Some(error) = error {
                text(error).font(self.monospace_font()).width(Fit.max(300))
            } else {
                text(match loader {
                    Loader::Vanilla => fl!("modloader-desc-vanilla"),
                    Loader::Fabric => fl!("modloader-desc-fabric"),
                    Loader::Quilt => fl!("modloader-desc-quilt"),
                    Loader::NeoForge => fl!("modloader-desc-neoforge"),
                    Loader::Forge => fl!("modloader-desc-forge"),
                })
                .width(Fit.max(250))
            };

            tooltip(radio_button, tooltip_text, tooltip::Position::Top)
                .style(container::rounded_box)
                .padding(2)
                .gap(4)
                .delay(time::Duration::from_millis(250))
                .into()
        }))
        .spacing(PAGE_SPACING);

        column![
            text(fl!("inst-creation-name")).size(SUB_TITLE_SIZE),
            text_input(&self.instance_popup.meta.version, &self.instance_popup.name)
                .on_input(InstancePopupMessage::NameChange),
            version_row,
            row![
                text_input(&fl!("search"), &self.instance_popup.search)
                    .icon(crate::icons::search_input())
                    .style(text_input_with_radius(
                        text_input::default,
                        border::left(4.0)
                    ))
                    .on_input(InstancePopupMessage::SearchChange),
                button(crate::icons::refresh())
                    .style(button_with_radius(weak_button, border::right(4.0)))
                    .on_press_maybe(
                        (!self.cached_vm.is_loading()).then_some(InstancePopupMessage::Refresh)
                    )
            ]
            .spacing(1),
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
            right(
                row![
                    button(text(fl!("cancel")))
                        .on_press(InstancePopupMessage::Cancel)
                        .style(weak_button),
                    button(text(fl!("create")))
                        .on_press_maybe(
                            (!self.instance_popup.meta.version.is_empty())
                                .then_some(InstancePopupMessage::Create)
                        )
                        .style(button::success)
                ]
                .spacing(FORM_SPACING)
            ),
        ]
        .spacing(PAGE_SPACING)
        .into()
    }
}
