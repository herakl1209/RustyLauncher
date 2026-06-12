use crate::fl;
use crate::stylefns::{button_with_radius, inverted_radio, quick_tooltip, text_input_with_radius};
use crate::utils::{FORM_SPACING, PAGE_SPACING, SCROLLABLE_SPACING, SUB_TITLE_SIZE, TIGHT_SPACING};
use crate::widgets::Linear;
use crate::{
    App, handlers::instance_creation::InstancePopupMessage, instances::Loader, moyang::VersionType,
};
use iced::border;
use iced::{
    Alignment::Center,
    Element,
    Length::Fill,
    widget::{
        Row, button, column, combo_box, container, radio, row, scrollable, svg, text, text_input,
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
        let game_versions: Element<'_, InstancePopupMessage> = match &self.cached_vm {
            Some(vm) => scrollable(
                vm.versions
                    .iter()
                    .filter(|v| self.instance_popup.ver_type.contains(&v.version_type))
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
                                .on_press_maybe(supported.then_some({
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
            .spacing(SCROLLABLE_SPACING)
            .into(),
            None => container(Linear::new()).center_x(Fill).into(),
        };

        let refresh_button = button(text(fl!("refresh"))).on_press_maybe(
            self.cached_vm
                .is_some()
                .then_some(InstancePopupMessage::Refresh),
        );

        let type_str = |t: &VersionType| match t {
            VersionType::Release => "release",
            VersionType::Snapshot => "snapshot",
            VersionType::OldBeta => "beta",
            VersionType::OldAlpha => "alpha",
        };

        let loader = self.instance_popup.meta.install.loader();

        let version_row = Row::with_children(VERSION_TYPES.iter().map(|kind| {
            let t = type_str(kind);
            tooltip(
                checkbox(self.instance_popup.ver_type.contains(kind))
                    .label(fl!("version-type", kind = t))
                    .on_toggle(|toggle| InstancePopupMessage::VersionTypeChange { kind, toggle }),
                quick_tooltip(fl!("version-type-desc", kind = t)),
                tooltip::Position::Bottom,
            )
            .into()
        }))
        .spacing(FORM_SPACING);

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
                        .style(inverted_radio)
                        .into()
                    } else {
                        Element::from(Linear::new())
                    },
                    quick_tooltip(fl!("modloader-desc", loader = t.0)),
                    tooltip::Position::Bottom,
                ))
            },
        );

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
                        (self.instance_popup.name_changed && self.cached_vm.is_some())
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
            text_input("", &self.instance_popup.ver_search)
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
                        svg(match loader {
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
                            move |version| InstancePopupMessage::LoaderChange {
                                loader,
                                version: Some(version),
                            },
                        )
                    ]
                    .align_y(Center)
                    .spacing(TIGHT_SPACING)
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
