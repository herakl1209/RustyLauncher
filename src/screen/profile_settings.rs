use std::{collections::HashSet, path::PathBuf};

use crate::{
    action::Action,
    content_reader::{Content, ContentType},
    error::Error,
    fl, icons,
    instances::{ArgumentKind, Instance, MINECRAFT_DIR, UseElyPatch},
    modrinth::ModrinthProjectType,
    stylefns::{
        ITEM_PADDING, ITEM_SPACING, PAGE_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING,
        page_title, section_title, settings_row, settings_with_info, sidebar_button,
    },
    themes::{SillyIcon, display_silly_icon},
};
use iced::{
    Animation, Center, Fill, Font, Padding, Task, Widget, animation, keyboard, time,
    widget::{
        column, container, right, row, rule, scrollable, space, stack, sticky, text, text_input,
    },
};
use iced_palace::widget::labeled_slider;
use sweeten::{button, checkbox, widget::pick_list};
use tokio::fs;

#[derive(Debug, Clone)]
pub enum Page {
    General,
    Java,
    LaunchOptions,
    Content {
        content_type: ContentType,
        search: String,
        selected: HashSet<usize>,
    },
    Delete {
        animation: Animation<bool>,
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
    Delete,
    OpenMinecraftFolder,
    Close,
    // general
    ChangeProfileName,
    UseElyPatch(UseElyPatch),
    // java
    MemChange { size: u32, variant: MemVariant },
    ToggleOptimizedDefaults(bool),
    CustomJavaArgs(String),
    OpenJavaPicker,
    // launch options
    CustomGameArgs(String),
    CustomWrapperArgs(String),
    ToggleRealTimeLogging(bool),
    OpenArgumentPresets(ArgumentKind),
    // content
    Content(ContentMessage),
    DeletedContent(Result<(), Error>),
}

#[derive(Debug, Clone)]
pub enum SidebarPage {
    General,
    Java,
    LaunchOptions,
    Content(ContentType),
}

#[derive(Debug, Clone)]
pub enum ContentMessage {
    Search(String),
    SelectContent(usize),
    DeselectContent(usize),
    PointAtContent(PathBuf),
    CheckForUpdates,
    Delete,
    OpenModrinth,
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
    Delete,
    Modrinth(ModrinthProjectType),
    OpenJavaPicker,
    ChangeProfileName,
    OpenArgumentPresets(ArgumentKind),
    CheckForUpdates {
        project_type: ModrinthProjectType,
        paths: Vec<PathBuf>,
    },
    FailedToDelete(Error),
}

impl ProfileSettings {
    pub fn new(profile_id: usize) -> Self {
        Self {
            profile_id,
            ..ProfileSettings::default()
        }
    }

    pub fn update(&mut self, msg: Message, profile: &mut Instance) -> Action<Instruction, Message> {
        match msg {
            Message::SidebarPage(sidebar_page) => {
                self.page = match sidebar_page {
                    SidebarPage::General => Page::General,
                    SidebarPage::Java => Page::Java,
                    SidebarPage::LaunchOptions => Page::LaunchOptions,
                    SidebarPage::Content(content_type) => Page::Content {
                        content_type,
                        search: String::new(),
                        selected: HashSet::new(),
                    },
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
                    profile.settings.java.min_mb = size;
                    profile.settings.java.max_mb = profile.settings.java.max_mb.max(size);
                }
                MemVariant::Max => {
                    profile.settings.java.max_mb = size;
                    profile.settings.java.min_mb = profile.settings.java.min_mb.min(size);
                }
            },
            Message::ToggleOptimizedDefaults(t) => profile.settings.java.optimized_defaults = t,
            Message::CustomJavaArgs(args) => profile.settings.java.custom_args = args,
            Message::OpenJavaPicker => {
                return Action::instruction(Instruction::OpenJavaPicker);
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
                } = &mut self.page
                else {
                    return Action::none();
                };

                match msg {
                    ContentMessage::Search(s) => *search = s,
                    ContentMessage::SelectContent(idx) => {
                        selected.insert(idx);
                    }
                    ContentMessage::DeselectContent(idx) => {
                        selected.remove(&idx);
                    }
                    ContentMessage::PointAtContent(path) => {
                        let _ = opener::reveal(path);
                    }
                    ContentMessage::CheckForUpdates => {
                        if selected.is_empty() {
                            return Action::none();
                        };

                        let update_paths: Vec<PathBuf> = selected
                            .drain()
                            .flat_map(|idx| {
                                profile
                                    .content_cache
                                    .list(*content_type)
                                    .get(idx)
                                    .map(|content| content.path.clone())
                            })
                            .collect();

                        return Action::instruction(Instruction::CheckForUpdates {
                            project_type: content_type.to_modrinth(),
                            paths: update_paths,
                        });
                    }
                    ContentMessage::Delete => {
                        if selected.is_empty() {
                            return Action::none();
                        };

                        let deletion_paths: Vec<PathBuf> = selected
                            .drain()
                            .flat_map(|idx| {
                                profile
                                    .content_cache
                                    .list(*content_type)
                                    .get(idx)
                                    .map(|content| content.path.clone())
                            })
                            .collect();

                        return Action::task(Task::perform(
                            async move {
                                for path in deletion_paths.into_iter() {
                                    fs::remove_file(path).await?
                                }
                                Ok(())
                            },
                            Message::DeletedContent,
                        ));
                    }
                    ContentMessage::OpenModrinth => {
                        return Action::instruction(Instruction::Modrinth(
                            content_type.to_modrinth(),
                        ));
                    }
                }
            }
            Message::DeletedContent(result) => {
                if let Err(error) = result {
                    log::error!("failed to delete some content: {:?}", error);
                    return Action::instruction(Instruction::FailedToDelete(error));
                }
            }
            Message::Delete => {
                let Page::Delete { animation } = &mut self.page else {
                    return Action::none();
                };

                let now = time::Instant::now();

                if !animation.is_animating(now) && !animation.value() {
                    animation.go_mut(true, now);
                    return Action::none();
                };

                return Action::instruction(Instruction::Delete);
            }
        }
        Action::none()
    }

    pub fn title(&self) -> String {
        fl!("title-instance-settings")
    }

    pub fn keybinds(key: keyboard::Key) -> Option<Message> {
        if key == keyboard::Key::Named(keyboard::key::Named::Escape) {
            return Some(Message::Close);
        };

        None
    }

    pub fn view<'a>(
        &'a self,
        profile: &'a Instance,
        mono_font: Font,
        memory_available: Option<u32>,
    ) -> impl Widget<Message> {
        scrollable(match &self.page {
            Page::General => self.view_general_page(profile).boxed(),
            Page::Java => self
                .view_java_page(profile, memory_available, mono_font)
                .boxed(),
            Page::LaunchOptions => self.view_launch_options_page(profile, mono_font).boxed(),
            Page::Content {
                content_type,
                search,
                selected,
            } => self
                .view_content(profile, content_type, search, selected)
                .map(Message::Content)
                .boxed(),
            Page::Delete { animation } => self.view_delete_page(animation).boxed(),
        })
        .spacing(SCROLLABLE_SPACING)
        .width(Fill)
    }

    fn view_general_page<'a>(&'a self, profile: &'a Instance) -> impl Widget<Message> {
        column![
            settings_row(
                fl!("inst-settings-change-profile-name"),
                button(text(fl!("change"))).on_press(Message::ChangeProfileName)
            ),
            settings_with_info(
                settings_row(
                    fl!("inst-settings-use-ely-patch"),
                    pick_list(
                        Some(profile.settings.use_ely_patch),
                        UseElyPatch::ALL,
                        |option| match option {
                            UseElyPatch::Always => fl!("always"),
                            UseElyPatch::WithElyAccount =>
                                fl!("inst-settings-use-ely-patch-with-ely-account"),
                            UseElyPatch::Never => fl!("never"),
                        }
                    )
                    .on_select(Message::UseElyPatch)
                ),
                fl!("inst-settings-use-ely-patch", "info")
            ),
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    fn view_java_page<'a>(
        &'a self,
        profile: &'a Instance,
        memory_available: Option<u32>,
        mono_font: Font,
    ) -> impl Widget<Message> {
        let memory_fixed = memory_available.unwrap_or(MEMORY_SLIDER_MAX_PRESET);

        column![
            section_title(fl!("inst-settings-mem-title")),
            labeled_slider(
                fl!("inst-settings-mem-min"),
                (MEMORY_SLIDER_MIN..=memory_fixed, MEMORY_SLIDER_STEP),
                profile.settings.java.min_mb,
                |size| Message::MemChange {
                    size,
                    variant: MemVariant::Min
                },
                |size| format!("{size} MB")
            ),
            labeled_slider(
                fl!("inst-settings-mem-max"),
                (MEMORY_SLIDER_MIN..=memory_fixed, MEMORY_SLIDER_STEP),
                profile.settings.java.max_mb,
                |size| Message::MemChange {
                    size,
                    variant: MemVariant::Max
                },
                |size| format!("{size} MB")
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
        profile: &'a Instance,
        content_type: &'a ContentType,
        search: &'a str,
        selected: &HashSet<usize>,
    ) -> impl Widget<ContentMessage> {
        let search_lowercase = search.to_lowercase();

        let content_list: Vec<(usize, &Content)> = profile
            .content_cache
            .list(*content_type)
            .iter()
            .enumerate()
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
                                text(fl!("name")).width(Fill),
                                (!selected.is_empty()).then(|| {
                                    row![
                                        button(text(fl!("inst-settings-check-for-updates")))
                                            .on_press(ContentMessage::CheckForUpdates),
                                        button(icons::delete().view())
                                            .on_press(ContentMessage::Delete)
                                            .style(button::danger)
                                    ]
                                    .spacing(PAIR_SPACING)
                                    .align_y(Center)
                                })
                            ]
                            .align_y(Center)
                        )
                        .padding(ITEM_PADDING)
                    ),
                    column(content_list.into_iter().flat_map(|(idx, content)| {
                        let is_selected = selected.contains(&idx);

                        let content_view = button(
                            row![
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
                            ContentMessage::SelectContent(idx)
                        } else {
                            ContentMessage::DeselectContent(idx)
                        })
                        .style(if !is_selected {
                            button::text
                        } else {
                            button::subtle
                        })
                        .padding(ITEM_PADDING);

                        [content_view.boxed(), rule::horizontal(1).boxed()]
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

    fn view_launch_options_page<'a>(
        &'a self,
        profile: &'a Instance,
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

    fn view_delete_page(&self, animation: &Animation<bool>) -> impl Widget<Message> {
        let now = time::Instant::now();

        let animating = animation.is_animating(now);
        let progress = animation.remaining(now).as_secs();

        column![
            page_title(fl!("inst-delete-title")),
            text(fl!("inst-delete-msg")).wrapping(text::Wrapping::WordOrGlyph),
            row![
                button(text(fl!("cancel"))).on_press(Message::Close),
                button(text(if animating {
                    fl!("inst-delete-btn", seconds = progress)
                } else {
                    fl!("delete")
                }))
                .on_press_maybe((!animating).then_some(Message::Delete))
                .style(button::danger),
            ]
            .spacing(PAIR_SPACING)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    pub fn sidebar(&self, icon: &Option<SillyIcon>) -> impl Widget<Message> {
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
                icons::play(),
                fl!("inst-settings-launch-options-title"),
                matches!(self.page, Page::LaunchOptions)
            )
            .on_press(Message::SidebarPage(SidebarPage::LaunchOptions)),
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
            .on_press(Message::SidebarPage(
                SidebarPage::Content(ContentType::Mod,)
            )),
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

pub fn delete_animation() -> Animation<bool> {
    Animation::new(false)
        .easing(animation::Easing::Linear)
        .duration(time::seconds(3))
}

pub const MEMORY_SLIDER_MIN: u32 = 1024;
pub const MEMORY_SLIDER_STEP: u32 = 512;
pub const MEMORY_SLIDER_MAX_PRESET: u32 = 32768;
