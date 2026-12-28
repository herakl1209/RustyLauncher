use std::{
    collections::HashSet,
    io::{BufReader, Read},
    path::PathBuf,
};

use crate::{
    action::Action,
    content_reader::{Content, ContentType},
    error::Error,
    fl, icons,
    modrinth::ModrinthProjectType,
    profiles::{ArgumentKind, Loader, MINECRAFT_DIR, Profile, UseElyPatch},
    settings::SidebarPlacement,
    stylefns::{
        ITEM_PADDING, ITEM_SPACING, PAGE_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING,
        SECONDARY_TEXT_SIZE, TOOLTIP_GAP, TOOLTIP_PADDING, popover_btn, section_title,
        settings_row, settings_with_info, sidebar_button, weakest_button,
    },
    themes::{SillyIcon, display_silly_icon},
};
use fs_err::File;
use iced::{
    Center, ContentFit, Fill, Font,
    Length::Fit,
    Padding, Task, Widget,
    keyboard::{self, Key, key},
    widget::{
        self, Void, column, container, hover, image, image::FilterMethod, keyed_column, popover,
        right, right_center, row, rule, scrollable, sensor, space, stack, sticky, text, text_input,
        tooltip,
    },
};
use iced_palace::widget::labeled_slider;
use rfd::{AsyncFileDialog, FileHandle};
use rustc_hash::{FxHashMap, FxHashSet};
use strum::VariantArray;
use sweeten::{button, checkbox, radio};
use uuid::Uuid;
use zip::ZipArchive;

#[derive(Debug, Clone)]
pub enum Page {
    General,
    Java,
    Sandbox,
    LaunchOptions,
    Content {
        content_type: ContentType,
        search: String,
        selected: HashSet<Uuid>,
        search_input_id: widget::Id,
        is_popped: bool,
        icon_load_attempted: FxHashSet<Uuid>,
        icons: FxHashMap<Uuid, image::Allocation>,
        visible: FxHashSet<Uuid>,
    },
}

#[derive(Debug, Clone)]
pub enum MemVariant {
    Min,
    Max,
}

#[derive(Debug, Clone)]
pub enum Message {
    SidebarPage(SidebarPage),
    OpenMinecraftFolder,
    Close,
    // general
    ChangeProfileName,
    UseElyPatch(UseElyPatch),
    // java
    MemChange {
        size: u64,
        variant: MemVariant,
    },
    ToggleOptimizedDefaults(bool),
    CustomJavaArgs(String),
    OpenJavaPicker,
    // sandbox
    ToggleSandbox(bool),
    ToggleNetwork(bool),
    BrowsePaths(PathKind),
    PickedPaths {
        kind: PathKind,
        handles: Option<Vec<FileHandle>>,
    },
    RemovePath {
        idx: usize,
        kind: PathKind,
    },
    // launch options
    CustomGameArgs(String),
    CustomWrapperArgs(String),
    ToggleRealTimeLogging(bool),
    OpenArgumentPresets(ArgumentKind),
    // content
    Content(ContentMessage),
}

#[derive(Debug, Clone)]
pub enum SidebarPage {
    General,
    Java,
    Sandbox,
    LaunchOptions,
    Content(ContentType),
}

#[derive(Debug, Clone)]
pub enum ContentMessage {
    Search(String),
    FocusSearchInput,
    SelectContent(Uuid),
    SelectAllContent,
    DeselectAllContent,
    DeselectContent(Uuid),
    ContentPoppedIn(Uuid),
    ContentPoppedOut(Uuid),
    IconLoaded {
        uuid: Uuid,
        result: Result<Vec<u8>, Error>,
    },
    IconAllocated {
        uuid: Uuid,
        result: Result<image::Allocation, image::Error>,
    },
    PopSelectionMenu,
    CloseSelectionMenu,
    PointAtContent(PathBuf),
    CheckForUpdates,
    MoveToTrash,
    OpenModrinth,
}

#[derive(Debug, Clone, Copy)]
pub enum PathKind {
    ReadOnly,
    ReadWrite,
}

pub struct ProfileSettings {
    pub profile_id: usize,
    pub page: Page,
}

impl Default for ProfileSettings {
    fn default() -> Self {
        Self {
            profile_id: 0,
            page: Page::General,
        }
    }
}

pub enum Instruction {
    Close,
    Modrinth(ModrinthProjectType),
    OpenJavaPicker,
    ChangeProfileName,
    OpenArgumentPresets(ArgumentKind),
    CheckForUpdates {
        project_type: ModrinthProjectType,
        paths: Vec<PathBuf>,
    },
    MoveContentToTrash(Vec<PathBuf>),
}

impl ProfileSettings {
    pub fn new(profile_id: usize) -> Self {
        Self {
            profile_id,
            ..ProfileSettings::default()
        }
    }

    pub fn update(&mut self, msg: Message, profile: &mut Profile) -> Action<Instruction, Message> {
        match msg {
            Message::SidebarPage(sidebar_page) => {
                self.page = match sidebar_page {
                    SidebarPage::General => Page::General,
                    SidebarPage::Java => Page::Java,
                    SidebarPage::Sandbox => Page::Sandbox,
                    SidebarPage::LaunchOptions => Page::LaunchOptions,
                    SidebarPage::Content(content_type) => {
                        let (icon_load_attempted, icons, visible) = if let Page::Content {
                            icon_load_attempted,
                            icons,
                            visible,
                            ..
                        } = &mut self.page
                        {
                            (
                                std::mem::take(icon_load_attempted),
                                std::mem::take(icons),
                                std::mem::take(visible),
                            )
                        } else {
                            Default::default()
                        };

                        Page::Content {
                            content_type,
                            search: String::new(),
                            selected: HashSet::new(),
                            search_input_id: widget::Id::unique(),
                            is_popped: false,
                            icon_load_attempted,
                            icons,
                            visible,
                        }
                    }
                }
            }
            Message::ChangeProfileName => {
                return Action::instruction(Instruction::ChangeProfileName);
            }
            Message::UseElyPatch(use_ely_patch) => profile.settings.use_ely_patch = use_ely_patch,
            Message::OpenMinecraftFolder => {
                let _ = opener::open(profile.path.join(MINECRAFT_DIR));
            }
            Message::Close => return Action::instruction(Instruction::Close),
            Message::MemChange { size, variant } => match variant {
                MemVariant::Min => {
                    profile.settings.java.min_mib = size;
                    profile.settings.java.max_mib = profile.settings.java.min_mib.max(size);
                }
                MemVariant::Max => {
                    profile.settings.java.max_mib = size;
                    profile.settings.java.min_mib = profile.settings.java.min_mib.min(size);
                }
            },
            Message::ToggleOptimizedDefaults(t) => profile.settings.java.optimized_defaults = t,
            Message::CustomJavaArgs(args) => profile.settings.java.custom_args = args,
            Message::OpenJavaPicker => {
                return Action::instruction(Instruction::OpenJavaPicker);
            }
            Message::ToggleSandbox(t) => profile.settings.sandbox.enabled = t,
            Message::ToggleNetwork(t) => profile.settings.sandbox.allow_network = t,
            Message::BrowsePaths(path_kind) => {
                return Action::task(Task::perform(
                    async {
                        AsyncFileDialog::new()
                            .set_show_hidden_files(true)
                            .pick_folders()
                            .await
                    },
                    move |handles| Message::PickedPaths {
                        kind: path_kind,
                        handles,
                    },
                ));
            }
            Message::PickedPaths { kind, handles } => {
                let Some(handles) = handles else {
                    return Action::none();
                };

                let paths: Vec<PathBuf> = handles
                    .into_iter()
                    .map(|handle| handle.path().to_path_buf())
                    .collect();

                match kind {
                    PathKind::ReadOnly => profile.settings.sandbox.read_only_paths.extend(paths),
                    PathKind::ReadWrite => profile.settings.sandbox.read_write_paths.extend(paths),
                }
            }
            Message::RemovePath { idx, kind } => {
                match kind {
                    PathKind::ReadOnly => profile.settings.sandbox.read_only_paths.remove(idx),
                    PathKind::ReadWrite => profile.settings.sandbox.read_write_paths.remove(idx),
                };
            }
            Message::CustomGameArgs(args) => profile.settings.custom_game_args = args,
            Message::CustomWrapperArgs(args) => profile.settings.custom_wrapper_args = args,
            Message::ToggleRealTimeLogging(t) => profile.settings.logging_enabled = t,
            Message::OpenArgumentPresets(argument_kind) => {
                return Action::instruction(Instruction::OpenArgumentPresets(argument_kind));
            }
            Message::Content(msg) => {
                let Page::Content {
                    content_type,
                    search,
                    selected,
                    search_input_id,
                    is_popped,
                    icon_load_attempted,
                    icons,
                    visible,
                } = &mut self.page
                else {
                    return Action::none();
                };

                match msg {
                    ContentMessage::Search(s) => *search = s,
                    ContentMessage::FocusSearchInput => {
                        return Action::task(widget::operation::focus(search_input_id.clone()));
                    }
                    ContentMessage::SelectContent(uuid) => {
                        selected.insert(uuid);
                    }
                    ContentMessage::SelectAllContent => {
                        *is_popped = false;

                        for uuid in profile.content_cache.list(*content_type).keys() {
                            selected.insert(*uuid);
                        }
                    }
                    ContentMessage::DeselectAllContent => {
                        *is_popped = false;

                        selected.clear();
                    }
                    ContentMessage::DeselectContent(uuid) => {
                        selected.remove(&uuid);
                    }
                    ContentMessage::ContentPoppedIn(uuid) => {
                        visible.insert(uuid);

                        if icon_load_attempted.contains(&uuid) {
                            return Action::none();
                        };

                        let Some(Content {
                            path,
                            icon_path: Some(icon_path),
                            ..
                        }) = profile
                            .content_cache
                            .list(*content_type)
                            .get(&uuid)
                            .cloned()
                        else {
                            return Action::none();
                        };

                        icon_load_attempted.insert(uuid);

                        if icon_path.is_empty() {
                            return Action::none();
                        }

                        if path
                            .extension()
                            .is_none_or(|ext| ext != "jar" && ext != "zip")
                        {
                            return Action::task(
                                image::allocate(image::Handle::from_path(icon_path)).map(
                                    move |result| {
                                        Message::Content(ContentMessage::IconAllocated {
                                            uuid,
                                            result,
                                        })
                                    },
                                ),
                            );
                        } else {
                            return Action::task(Task::perform(
                                async move {
                                    tokio::task::spawn_blocking(move || {
                                        let file = BufReader::new(File::open(path)?);
                                        let mut archive = ZipArchive::new(file)?;

                                        let mut icon_file = archive.by_name(&icon_path)?;
                                        let mut buf = Vec::new();
                                        icon_file.read_to_end(&mut buf)?;

                                        Ok(buf)
                                    })
                                    .await?
                                },
                                move |result| {
                                    Message::Content(ContentMessage::IconLoaded { uuid, result })
                                },
                            ));
                        }
                    }
                    ContentMessage::ContentPoppedOut(uuid) => {
                        visible.remove(&uuid);
                    }
                    ContentMessage::IconLoaded { uuid, result } => match result {
                        Ok(bytes) => {
                            return Action::task(
                                image::allocate(image::Handle::from_bytes(bytes)).map(
                                    move |result| {
                                        Message::Content(ContentMessage::IconAllocated {
                                            uuid,
                                            result,
                                        })
                                    },
                                ),
                            );
                        }
                        Err(error) => {
                            log::error!("failed to load icon from zip archive: {:?}", error);
                        }
                    },
                    ContentMessage::IconAllocated { uuid, result } => match result {
                        Ok(allocation) => {
                            icons.insert(uuid, allocation);
                        }
                        Err(error) => {
                            log::error!("failed to allocate icon: {:?}", error);
                        }
                    },
                    ContentMessage::PopSelectionMenu => *is_popped = true,
                    ContentMessage::CloseSelectionMenu => *is_popped = false,
                    ContentMessage::PointAtContent(path) => {
                        let _ = opener::reveal(path);
                    }
                    ContentMessage::CheckForUpdates => {
                        if selected.is_empty() {
                            return Action::none();
                        };

                        let update_paths: Vec<PathBuf> = selected
                            .drain()
                            .flat_map(|uuid| {
                                profile
                                    .content_cache
                                    .list(*content_type)
                                    .get(&uuid)
                                    .map(|content| content.path.clone())
                            })
                            .collect();

                        return Action::instruction(Instruction::CheckForUpdates {
                            project_type: content_type.to_modrinth(),
                            paths: update_paths,
                        });
                    }
                    ContentMessage::MoveToTrash => {
                        if selected.is_empty() {
                            return Action::none();
                        };

                        let paths: Vec<PathBuf> = selected
                            .drain()
                            .flat_map(|uuid| {
                                profile
                                    .content_cache
                                    .list(*content_type)
                                    .get(&uuid)
                                    .map(|content| content.path.clone())
                            })
                            .collect();

                        return Action::instruction(Instruction::MoveContentToTrash(paths));
                    }
                    ContentMessage::OpenModrinth => {
                        return Action::instruction(Instruction::Modrinth(
                            content_type.to_modrinth(),
                        ));
                    }
                }
            }
        }
        Action::none()
    }

    pub fn title(&self) -> String {
        fl!("title-instance-settings")
    }

    pub fn keybinds(
        key: Key,
        physical_key: key::Physical,
        modifiers: keyboard::Modifiers,
    ) -> Option<Message> {
        if key == keyboard::Key::Named(keyboard::key::Named::Escape) {
            return Some(Message::Close);
        };

        if modifiers.command() {
            match (key.to_latin(physical_key), modifiers.shift()) {
                (Some('a'), false) => {
                    return Some(Message::Content(ContentMessage::SelectAllContent));
                }
                (Some('a'), true) => {
                    return Some(Message::Content(ContentMessage::DeselectAllContent));
                }
                (Some('f'), false) => {
                    return Some(Message::Content(ContentMessage::FocusSearchInput));
                }
                _ => {}
            }
        }

        None
    }

    pub fn view<'a>(
        &'a self,
        profile: &'a Profile,
        mono_font: Font,
        memory_available: Option<u64>,
    ) -> impl Widget<Message> {
        scrollable(match &self.page {
            Page::General => self.view_general_page(profile).boxed(),
            Page::Java => self
                .view_java_page(profile, memory_available, mono_font)
                .boxed(),
            Page::Sandbox => self.view_sandbox_page(profile).boxed(),
            Page::LaunchOptions => self.view_launch_options_page(profile, mono_font).boxed(),
            Page::Content {
                content_type,
                search,
                selected,
                search_input_id,
                is_popped,
                icons,
                visible,
                ..
            } => self
                .view_content(
                    profile,
                    content_type,
                    search,
                    search_input_id.clone(),
                    selected,
                    *is_popped,
                    icons,
                    visible,
                )
                .map(Message::Content)
                .boxed(),
        })
        .spacing(SCROLLABLE_SPACING)
        .width(Fill)
    }

    fn view_general_page<'a>(&'a self, profile: &'a Profile) -> impl Widget<Message> {
        column![
            text(fl!(
                "inst-settings-minecraft-version",
                version = profile.metadata.version.as_str()
            ))
            .style(text::secondary),
            settings_row(
                fl!("inst-settings-change-profile-name"),
                button(text(fl!("change"))).on_press(Message::ChangeProfileName)
            ),
            settings_with_info(
                column![
                    text(fl!("inst-settings-use-ely-patch")),
                    radio(
                        Some(profile.settings.use_ely_patch),
                        UseElyPatch::VARIANTS.iter().copied(),
                        |use_ely_patch| match use_ely_patch {
                            UseElyPatch::Always => fl!("always"),
                            UseElyPatch::WithElyAccount =>
                                fl!("inst-settings-use-ely-patch-with-ely-account"),
                            UseElyPatch::Never => fl!("never"),
                        }
                    )
                    .on_select(Message::UseElyPatch)
                ]
                .spacing(PAIR_SPACING),
                fl!("inst-settings-use-ely-patch", "info")
            ),
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    fn view_java_page<'a>(
        &'a self,
        profile: &'a Profile,
        system_memory: Option<u64>,
        mono_font: Font,
    ) -> impl Widget<Message> {
        let system_memory = system_memory.unwrap_or(MEMORY_SLIDER_MAX_PRESET);

        column![
            section_title(fl!("inst-settings-mem-title")),
            labeled_slider(
                fl!("inst-settings-mem-min"),
                (MEMORY_SLIDER_MIN..=system_memory, MEMORY_SLIDER_STEP),
                profile.settings.java.min_mib,
                |size| Message::MemChange {
                    size,
                    variant: MemVariant::Min
                },
                |size| format!("{size} MiB")
            ),
            labeled_slider(
                fl!("inst-settings-mem-max"),
                (MEMORY_SLIDER_MIN..=system_memory, MEMORY_SLIDER_STEP),
                profile.settings.java.max_mib,
                |size| Message::MemChange {
                    size,
                    variant: MemVariant::Max
                },
                |size| format!("{size} MiB")
            ),
            settings_row(
                fl!("inst-settings-jvm-title"),
                button(text(fl!("inst-settings-jvm-dialog-btn"))).on_press(Message::OpenJavaPicker)
            ),
            settings_with_info(
                checkbox(profile.settings.java.optimized_defaults)
                    .on_toggle(Message::ToggleOptimizedDefaults)
                    .label(fl!("inst-settings-jvm-defaults")),
                fl!("inst-settings-jvm-defaults", "tooltip")
            ),
            section_title(fl!("inst-settings-jvm-args-title")),
            text_input("", &profile.settings.java.custom_args)
                .on_input(Message::CustomJavaArgs)
                .font(mono_font)
                .multiline(Some(text::Wrapping::WordOrGlyph)),
            button(text(fl!("inst-settings-jvm-args-presets")))
                .on_press(Message::OpenArgumentPresets(ArgumentKind::Java))
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    fn view_content<'a>(
        &'a self,
        profile: &'a Profile,
        content_type: &'a ContentType,
        search: &'a str,
        search_input_id: widget::Id,
        selected: &HashSet<Uuid>,
        is_popped: bool,
        icons: &FxHashMap<Uuid, image::Allocation>,
        visible: &FxHashSet<Uuid>,
    ) -> impl Widget<ContentMessage> {
        let search_lowercase = search.to_lowercase();

        let content_list: Vec<(&Uuid, &Content)> = profile
            .content_cache
            .list(*content_type)
            .iter()
            .filter(|(_, content)| content.name.to_lowercase().contains(&search_lowercase))
            .collect();

        column![
            button(text(match content_type {
                ContentType::Mod => fl!("inst-settings-add-mods"),
                ContentType::Resourcepack => fl!("inst-settings-add-resourcepacks"),
                ContentType::Shaderpack => fl!("inst-settings-add-shaderpacks"),
            }))
            .on_press(ContentMessage::OpenModrinth),
            stack![
                text_input(fl!("search"), search)
                    .on_input(ContentMessage::Search)
                    .id(search_input_id)
                    .padding(Padding {
                        right: 28.0,
                        ..text_input::DEFAULT_PADDING
                    }),
                right(
                    button(icons::clear().view())
                        .on_press_with(|| ContentMessage::Search(String::new()))
                        .style(button::text)
                )
            ],
            if !content_list.is_empty() {
                column![
                    sticky(
                        container(
                            row![
                                icons::image().size(32.0).view(),
                                text(fl!("name")).width(Fill),
                                (!selected.is_empty()).then(|| {
                                    row![
                                        button(text(fl!("inst-settings-check-for-updates")))
                                            .on_press(ContentMessage::CheckForUpdates),
                                        button(icons::delete().view())
                                            .on_press(ContentMessage::MoveToTrash)
                                            .style(button::danger),
                                        popover(
                                            button(icons::dots_vertical().view())
                                                .on_press(ContentMessage::PopSelectionMenu)
                                                .style(button::text),
                                            is_popped.then(|| container(
                                                column![
                                                    popover_btn(None::<Void>, fl!("select-all"))
                                                        .on_press(ContentMessage::SelectAllContent),
                                                    popover_btn(None::<Void>, fl!("deselect-all"))
                                                        .on_press(
                                                            ContentMessage::DeselectAllContent
                                                        )
                                                ]
                                                .spacing(ITEM_SPACING)
                                            )
                                            .padding(TOOLTIP_PADDING)
                                            .style(container::bordered_box)
                                            .width(150)
                                            .height(Fit.max(100)))
                                        )
                                        .on_close(ContentMessage::CloseSelectionMenu)
                                        .gap(TOOLTIP_GAP)
                                        .position(popover::Position::Bottom)
                                    ]
                                    .spacing(ITEM_SPACING)
                                    .align_y(Center)
                                })
                            ]
                            .spacing(ITEM_SPACING)
                            .align_y(Center)
                        )
                        .padding(ITEM_PADDING)
                        .style(container::bordered_box)
                    ),
                    keyed_column(content_list.into_iter().map(|(uuid, content)| {
                        let is_selected = selected.contains(&uuid);

                        let content_view = if visible.contains(&uuid) {
                            column![
                                button(
                                    row![
                                        if content
                                            .icon_path
                                            .as_ref()
                                            .is_none_or(|icon_path| icon_path.is_empty())
                                        {
                                            icons::image().size(32.0).view().boxed()
                                        } else {
                                            if let Some(allocation) = icons.get(&uuid) {
                                                image(allocation.handle())
                                                    .height(32)
                                                    .width(32)
                                                    .filter_method(FilterMethod::Nearest)
                                                    .content_fit(ContentFit::Cover)
                                                    .border_radius(6.0)
                                                    .boxed()
                                            } else {
                                                icons::image().size(32.0).view_secondary().boxed()
                                            }
                                        },
                                        text(&content.name).width(Fill),
                                        button(icons::folder().view())
                                            .on_press_with(|| ContentMessage::PointAtContent(
                                                content.path.clone()
                                            ))
                                            .style(button::text),
                                        if !is_selected {
                                            space()
                                                .width(icons::DEFAULT_SIZE)
                                                .height(icons::DEFAULT_SIZE)
                                                .boxed()
                                        } else {
                                            icons::check().view().boxed()
                                        }
                                    ]
                                    .spacing(ITEM_SPACING)
                                    .align_y(Center)
                                    .height(36),
                                )
                                .on_press(if !is_selected {
                                    ContentMessage::SelectContent(*uuid)
                                } else {
                                    ContentMessage::DeselectContent(*uuid)
                                })
                                .style(if !is_selected {
                                    button::text
                                } else {
                                    button::subtle
                                })
                                .padding(ITEM_PADDING),
                                rule::horizontal(1)
                            ]
                            .boxed()
                        } else {
                            space().width(Fill).height(36).boxed()
                        };
                        (
                            *uuid,
                            sensor(content_view)
                                .on_show(move |_| ContentMessage::ContentPoppedIn(*uuid))
                                .on_hide(ContentMessage::ContentPoppedOut(*uuid))
                                .key(*uuid)
                                .anticipate(32),
                        )
                    }))
                ]
                .spacing(ITEM_SPACING)
                .boxed()
            } else {
                text("...")
                    .style(text::secondary)
                    .width(Fill)
                    .height(Fill)
                    .center()
                    .boxed()
            }
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    fn view_sandbox_page(&self, profile: &Profile) -> impl Widget<Message> {
        fn path_view(kind: PathKind, paths: &[PathBuf]) -> impl Widget<Message> {
            row(paths.iter().enumerate().map(|(idx, path)| {
                hover(
                    button(
                        row![
                            path.to_str().map(|path| text(path)),
                            space()
                                .height(icons::DEFAULT_SIZE)
                                .width(icons::DEFAULT_SIZE)
                        ]
                        .spacing(PAIR_SPACING)
                        .align_y(Center),
                    )
                    .on_press(Message::RemovePath { idx, kind })
                    .style(weakest_button),
                    right_center(icons::x().view()),
                )
            }))
            .spacing(ITEM_SPACING)
            .wrap()
        }

        column![
            settings_with_info(
                checkbox(profile.settings.sandbox.enabled)
                    .on_toggle(Message::ToggleSandbox)
                    .label(fl!("inst-settings-sandbox-enable")),
                fl!("inst-settings-sandbox-enable", "info")
            ),
            checkbox(profile.settings.sandbox.allow_network)
                .on_toggle_maybe(
                    profile
                        .settings
                        .sandbox
                        .enabled
                        .then_some(Message::ToggleNetwork)
                )
                .label(fl!("inst-settings-sandbox-allow-network")),
            row![
                section_title(fl!("inst-settings-sandbox-read-only-paths")),
                button(icons::browse().view())
                    .on_press_maybe(
                        profile
                            .settings
                            .sandbox
                            .enabled
                            .then_some(Message::BrowsePaths(PathKind::ReadOnly))
                    )
                    .style(button::text)
            ]
            .spacing(PAIR_SPACING),
            text(fl!("inst-settings-sandbox-read-only-paths", "info"))
                .size(SECONDARY_TEXT_SIZE)
                .style(text::secondary),
            if !profile.settings.sandbox.read_only_paths.is_empty() {
                path_view(
                    PathKind::ReadOnly,
                    &profile.settings.sandbox.read_only_paths,
                )
                .boxed()
            } else {
                text("...").style(text::secondary).boxed()
            },
            row![
                section_title(fl!("inst-settings-sandbox-read-write-paths")),
                button(icons::browse().view())
                    .on_press_maybe(
                        profile
                            .settings
                            .sandbox
                            .enabled
                            .then_some(Message::BrowsePaths(PathKind::ReadWrite))
                    )
                    .style(button::text)
            ]
            .spacing(PAIR_SPACING),
            text(fl!("inst-settings-sandbox-read-write-paths", "info"))
                .size(SECONDARY_TEXT_SIZE)
                .style(text::secondary),
            if !profile.settings.sandbox.read_write_paths.is_empty() {
                path_view(
                    PathKind::ReadWrite,
                    &profile.settings.sandbox.read_write_paths,
                )
                .boxed()
            } else {
                text("...").style(text::secondary).boxed()
            }
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    fn view_launch_options_page<'a>(
        &'a self,
        profile: &'a Profile,
        mono_font: Font,
    ) -> impl Widget<Message> {
        column![
            checkbox(profile.settings.logging_enabled)
                .on_toggle(Message::ToggleRealTimeLogging)
                .label(fl!("inst-settings-launch-options-real-time-logging")),
            section_title(fl!("inst-settings-launch-options-game-args-title")),
            text_input("", &profile.settings.custom_game_args)
                .on_input(Message::CustomGameArgs)
                .font(mono_font)
                .multiline(Some(text::Wrapping::WordOrGlyph)),
            button(text(fl!("inst-settings-launch-options-game-args-presets")))
                .on_press(Message::OpenArgumentPresets(ArgumentKind::Game)),
            section_title(fl!("inst-settings-launch-options-wrapper-args-title")),
            text_input("", &profile.settings.custom_wrapper_args)
                .on_input(Message::CustomWrapperArgs)
                .font(mono_font)
                .multiline(Some(text::Wrapping::WordOrGlyph)),
            button(text(fl!(
                "inst-settings-launch-options-wrapper-args-presets"
            )))
            .on_press(Message::OpenArgumentPresets(ArgumentKind::Wrapper))
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    pub fn sidebar(
        &self,
        profile: &Profile,
        sidebar_placement: SidebarPlacement,
        icon: &Option<SillyIcon>,
    ) -> impl Widget<Message> {
        let mods_available = profile.metadata.install.loader() != Loader::Vanilla;

        column![
            sidebar_button(
                icons::settings(),
                fl!("settings-general"),
                matches!(self.page, Page::General)
            )
            .on_press(Message::SidebarPage(SidebarPage::General)),
            sidebar_button(icons::coffee(), "Java", matches!(self.page, Page::Java))
                .on_press(Message::SidebarPage(SidebarPage::Java)),
            sidebar_button(
                icons::cube(),
                fl!("inst-settings-sandbox"),
                matches!(self.page, Page::Sandbox)
            )
            .on_press(Message::SidebarPage(SidebarPage::Sandbox)),
            sidebar_button(
                icons::play(),
                fl!("inst-settings-launch-options-title"),
                matches!(self.page, Page::LaunchOptions)
            )
            .on_press(Message::SidebarPage(SidebarPage::LaunchOptions)),
            tooltip(
                sidebar_button(
                    icons::mods(),
                    fl!("mc-mod", number = 2),
                    matches!(
                        self.page,
                        Page::Content {
                            content_type: ContentType::Mod,
                            ..
                        }
                    )
                )
                .on_press_maybe(mods_available.then_some(Message::SidebarPage(
                    SidebarPage::Content(ContentType::Mod,)
                ))),
                (!mods_available).then(|| container(text(fl!("inst-settings-mods-unavailable")))
                    .width(Fit.max(200))
                    .padding(TOOLTIP_PADDING)
                    .style(container::rounded_box))
            )
            .position(match sidebar_placement {
                SidebarPlacement::Left => tooltip::Position::Right,
                SidebarPlacement::Right => tooltip::Position::Left,
            })
            .gap(TOOLTIP_GAP),
            sidebar_button(
                icons::resourcepacks(),
                fl!("mc-resourcepack", number = 2),
                matches!(
                    self.page,
                    Page::Content {
                        content_type: ContentType::Resourcepack,
                        ..
                    }
                )
            )
            .on_press(Message::SidebarPage(SidebarPage::Content(
                ContentType::Resourcepack
            ))),
            sidebar_button(
                icons::shaderpacks(),
                fl!("mc-shader", number = 2),
                matches!(
                    self.page,
                    Page::Content {
                        content_type: ContentType::Shaderpack,
                        ..
                    }
                )
            )
            .on_press(Message::SidebarPage(SidebarPage::Content(
                ContentType::Shaderpack,
            ))),
            rule::horizontal(1),
            sidebar_button(icons::folder(), fl!("inst-settings-open-mc-folder"), false)
                .on_press(Message::OpenMinecraftFolder),
            space::vertical(),
            display_silly_icon(icon)
        ]
        .spacing(ITEM_SPACING)
        .align_x(Center)
    }
}

pub const MEMORY_SLIDER_MIN: u64 = 1024;
pub const MEMORY_SLIDER_STEP: u64 = 512;
pub const MEMORY_SLIDER_MAX_PRESET: u64 = 32768;
