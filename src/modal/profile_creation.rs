use super::Instruction;
use crate::{
    action::Action,
    fl, icons,
    loadable::Loadable,
    loaders,
    mojang::{Version, VersionManifest, VersionType},
    profiles::{Loader, LoaderInstall, MAX_DISPLAY_NAME_CHARS},
    stylefns::{
        DIALOG_PADDING, ITEM_SPACING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING,
        SECONDARY_TEXT_SIZE, TOOLTIP_GAP, TOOLTIP_PADDING, dialog_title, weak_button,
    },
    widgets::Circular,
};
use iced::{
    Center, Fill, Font,
    Length::Fit,
    Widget, time,
    widget::{
        center, column, container, keyed_column, right, row, scrollable, sensor, space, text,
        text_input, tooltip, void,
    },
};
use rustc_hash::FxHashSet;
use strum::VariantArray;
use sweeten::widget::{button, checkbox, pick_list, radio};

pub struct ProfileCreation {
    pub name: String,
    pub search: String,
    pub version: Option<String>,
    pub install: LoaderInstall,
    pub visible_version_types: Vec<VersionType>,
    pub visible_versions: FxHashSet<usize>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Name(String),
    Search(String),
    VersionTypeToggle(bool, VersionType),
    VersionPoppedIn(usize),
    VersionPoppedOut(usize),
    SwitchVersion(String),
    SwitchLoader(Loader),
    SwitchLoaderVersion(String),
    RetryMinecraftVersions,
    Create,
    Cancel,
}

impl ProfileCreation {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            search: String::new(),
            version: None,
            install: LoaderInstall::pending_default(),
            visible_version_types: vec![VersionType::default()],
            visible_versions: FxHashSet::default(),
        }
    }

    pub fn update(
        &mut self,
        msg: Message,
        loader_cache: &loaders::Cache,
    ) -> Action<Instruction, Message> {
        match msg {
            Message::Name(s) => self.name = s.chars().take(MAX_DISPLAY_NAME_CHARS).collect(),
            Message::Search(s) => self.search = s.to_lowercase(),
            Message::VersionTypeToggle(toggle, version_type) => {
                if toggle {
                    self.visible_version_types.push(version_type);
                } else {
                    self.visible_version_types.retain(|v| *v != version_type);
                }
            }
            Message::VersionPoppedIn(idx) => {
                self.visible_versions.insert(idx);
            }
            Message::VersionPoppedOut(idx) => {
                self.visible_versions.remove(&idx);
            }
            Message::SwitchVersion(version) => {
                let loader = self.install.loader();

                if let LoaderInstall::Pending { loader_version, .. } = &mut self.install {
                    if let Some(recommended_loader_version) =
                        loader_cache.recommended_loader_version(&loader, &version)
                    {
                        *loader_version = Some(recommended_loader_version);
                    } else {
                        *loader_version = None;
                    }
                }

                self.version = Some(version);
            }
            Message::SwitchLoader(loader) => {
                let Some(version) = self.version.as_ref() else {
                    self.install = LoaderInstall::Pending {
                        loader,
                        loader_version: None,
                    };

                    return Action::none();
                };

                // start loading if we haven't already
                if loader_cache.not_asked(&loader) {
                    self.install = LoaderInstall::Pending {
                        loader,
                        loader_version: None,
                    };

                    return Action::instruction(Instruction::LoadVersionCache(loader));
                }

                if !loader_cache.supports_game_version(&loader, &version) {
                    self.install = LoaderInstall::Pending {
                        loader,
                        loader_version: None,
                    };

                    return Action::none();
                };

                let recommended_loader_version =
                    loader_cache.recommended_loader_version(&loader, version);

                self.install = LoaderInstall::Pending {
                    loader,
                    loader_version: recommended_loader_version,
                };
            }
            Message::SwitchLoaderVersion(new_loader_version) => {
                if let LoaderInstall::Pending { loader_version, .. } = &mut self.install {
                    *loader_version = Some(new_loader_version);
                }
            }
            Message::RetryMinecraftVersions => {
                return Action::instruction(Instruction::RetryMinecraftVersions);
            }
            Message::Create => {
                let Some(version) = self.version.clone() else {
                    return Action::none();
                };

                let name = if self.name.trim().is_empty() {
                    version.clone()
                } else {
                    self.name.clone()
                };

                let install = self.install.clone();

                return Action::instruction(Instruction::CreateProfile {
                    name,
                    install,
                    version,
                });
            }
            Message::Cancel => return Action::instruction(Instruction::Close),
        }
        Action::none()
    }

    pub fn game_version_view<'a>(
        &'a self,
        game_versions: &'a Loadable<VersionManifest>,
        mono_font: Font,
    ) -> impl Widget<Message> {
        container(match game_versions {
            Loadable::Loading | Loadable::NotAsked => center(
                column![Circular::new(), text(fl!("loading"))]
                    .align_x(Center)
                    .spacing(PAIR_SPACING),
            )
            .width(Fill)
            .height(Fill)
            .boxed(),
            Loadable::Failed(e) => center(
                column![
                    text(e.to_string()).font(mono_font),
                    button(icons::refresh().view())
                        .on_press(Message::RetryMinecraftVersions)
                        .style(button::text)
                ]
                .align_x(Center)
                .spacing(PAIR_SPACING),
            )
            .height(150)
            .width(Fill)
            .boxed(),
            Loadable::Loaded(manifest) => {
                let versions: Vec<(usize, &Version)> = manifest
                    .versions
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| {
                        self.visible_version_types.contains(&v.version_type)
                            && v.id.contains(&self.search)
                    })
                    .collect();

                if !versions.is_empty() {
                    scrollable(
                        keyed_column(versions.into_iter().map(|(idx, version)| {
                            let visible = self.visible_versions.contains(&idx);

                            (
                                idx,
                                sensor(if visible {
                                    let selected =
                                        self.version.as_ref().is_some_and(|v| *v == version.id);

                                    button(version.id.as_str())
                                        .on_press_with(|| {
                                            Message::SwitchVersion(version.id.clone())
                                        })
                                        .width(Fill)
                                        .height(32)
                                        .style(if selected {
                                            button::primary
                                        } else {
                                            button::secondary
                                        })
                                        .boxed()
                                } else {
                                    space::horizontal().height(32).boxed()
                                })
                                .on_show(move |_| Message::VersionPoppedIn(idx))
                                .on_hide(Message::VersionPoppedOut(idx))
                                .anticipate(32),
                            )
                        }))
                        .spacing(ITEM_SPACING),
                    )
                    .spacing(SCROLLABLE_SPACING)
                    .width(Fill)
                    .height(Fill)
                    .boxed()
                } else {
                    text("...")
                        .style(text::secondary)
                        .center()
                        .width(Fill)
                        .height(Fill)
                        .boxed()
                }
            }
        })
        .height(150)
    }

    pub fn modloader_version_view(
        &self,
        loader_cache: &loaders::Cache,
        mono_font: Font,
    ) -> impl Widget<Message> {
        let loader = self.install.loader();

        if loader == Loader::Vanilla {
            return void().boxed();
        };

        if let Some(error) = loader_cache.error(&loader) {
            return text(error.to_string())
                .font(mono_font)
                .height(Fit.max(150))
                .ellipsis(text::Ellipsis::Middle)
                .boxed();
        };

        if loader_cache.is_unloaded(&loader) {
            return row![text(fl!("loading")).width(Fill), Circular::new()]
                .align_y(Center)
                .boxed();
        }

        let Some(version) = self.version.as_ref() else {
            return void().boxed();
        };

        if !loader_cache.supports_game_version(&loader, &version) {
            return text(fl!(
                "inst-creation-modloader-unsupported",
                modloader = loader.to_string(),
                version = version.as_str()
            ))
            .boxed();
        };

        let Some(versions) = loader_cache.loader_versions(&loader, &version) else {
            return void().boxed();
        };

        column![
            text(fl!("inst-creation-modloader-version")).size(SECONDARY_TEXT_SIZE),
            pick_list(
                self.install.loader_version().map(String::from),
                versions,
                String::to_string
            )
            .on_select(Message::SwitchLoaderVersion)
            .menu_height(96)
            .width(Fill),
            row![
                icons::info().view_secondary(),
                text(match loader {
                    Loader::Fabric => fl!("modloader-desc-fabric"),
                    Loader::Quilt => fl!("modloader-desc-quilt"),
                    Loader::NeoForge => fl!("modloader-desc-neoforge"),
                    Loader::Forge => fl!("modloader-desc-forge"),
                    Loader::Ornithe => fl!("modloader-desc-ornithe"),
                    Loader::Vanilla => unreachable!(),
                })
                .size(SECONDARY_TEXT_SIZE)
                .style(text::secondary)
            ]
            .align_y(Center)
            .spacing(PAIR_SPACING)
        ]
        .spacing(ITEM_SPACING)
        .boxed()
    }

    pub fn view<'a>(
        &'a self,
        game_versions: &'a Loadable<VersionManifest>,
        loader_cache: &'a loaders::Cache,
        mono_font: Font,
    ) -> impl Widget<Message> {
        let version_type_selectors = row(VersionType::VARIANTS.iter().map(|version_type| {
            tooltip(
                checkbox(self.visible_version_types.contains(version_type))
                    .on_toggle(|toggle| Message::VersionTypeToggle(toggle, *version_type))
                    .label(match version_type {
                        VersionType::Release => fl!("version-type-release"),
                        VersionType::Snapshot => fl!("version-type-snapshot"),
                        VersionType::OldBeta => fl!("version-type-beta"),
                        VersionType::OldAlpha => fl!("version-type-alpha"),
                    }),
                container(
                    text(match version_type {
                        VersionType::Release => fl!("version-type-release", "description"),
                        VersionType::Snapshot => fl!("version-type-snapshot", "description"),
                        VersionType::OldBeta => fl!("version-type-beta", "description"),
                        VersionType::OldAlpha => fl!("version-type-alpha", "description"),
                    })
                    .width(Fit.max(200)),
                )
                .padding(TOOLTIP_PADDING)
                .style(container::rounded_box),
            )
            .gap(TOOLTIP_GAP)
            .delay(time::milliseconds(200))
            .position(tooltip::Position::Bottom)
        }))
        .spacing(PAGE_SPACING);

        let selected_loader = self.install.loader();

        let loader_selector = if game_versions.maybe_get().is_some() {
            radio(
                Some(selected_loader),
                Loader::VARIANTS.iter().copied(),
                Loader::to_string,
            )
            .on_select(Message::SwitchLoader)
            .boxed()
        } else {
            void().boxed()
        };

        let version_selected = self.version.is_some();
        let modloader_version_selected =
            selected_loader == Loader::Vanilla || self.install.loader_version().is_some();

        column![
            dialog_title(fl!("inst-creation-title")),
            text_input(
                self.version
                    .as_ref()
                    .map(|v| fl!("inst-creation-name-input", version = v.as_str()))
                    .unwrap_or_else(|| fl!("inst-creation-name-input-fallback")),
                &self.name
            )
            .on_input(Message::Name),
            version_type_selectors,
            text_input(fl!("search"), &self.search).on_input(Message::Search),
            row![
                self.game_version_view(game_versions, mono_font),
                loader_selector,
            ]
            .height(180)
            .align_y(Center)
            .spacing(ITEM_SPACING),
            self.modloader_version_view(loader_cache, mono_font),
            right(
                row![
                    button(text(fl!("cancel")))
                        .on_press(Message::Cancel)
                        .style(weak_button),
                    tooltip(
                        button(text(fl!("create")))
                            .on_press_maybe(
                                (version_selected && modloader_version_selected)
                                    .then_some(Message::Create)
                            )
                            .style(button::success),
                        if !version_selected {
                            Some(fl!("inst-creation-version-not-selected"))
                        } else if !modloader_version_selected {
                            Some(fl!("inst-creation-modloader-version-not-selected"))
                        } else {
                            None
                        }
                        .map(|tooltip_text| container(
                            text(tooltip_text)
                                .width(Fit.max(200))
                                .wrapping(text::Wrapping::Word)
                        )
                        .padding(TOOLTIP_PADDING)
                        .style(container::rounded_box))
                    )
                    .gap(TOOLTIP_GAP)
                    .position(tooltip::Position::Bottom)
                ]
                .spacing(PAIR_SPACING)
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(DIALOG_PADDING)
        .height(Fit.max(600))
        .width(500)
    }
}
