use std::ops::RangeInclusive;

use crate::{
    handlers::instance_settings::{
        InstConfPage, InstanceDeleteMsg, InstanceSettingsMenu, LaunchOptions,
    },
    instances::InstanceAddon,
    jarva::JavaPickerMsg,
    modrinth::ModrinthProjectType,
    stylefns::{dialog, settings_row, settings_with_info, sidebar, sidebar_button},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING,
        SECTION_HEADER_SIZE, SUB_TITLE_SIZE, TIGHT_SPACING,
    },
};
use iced::{
    Background, Center, Color, Fill, Font, border, mouse, time,
    widget::{
        Column, button, column, container, mouse_area, row, rule, scrollable, space, text,
        text_editor, text_input,
    },
};
use iced_palace::widget::labeled_slider;

use crate::{
    App, Element, InstanceConfMsg, Message, fl,
    instances::Instance,
    jarva::JavaRam,
    jarva::{JavaInstall, JavaMsg},
};
use sweeten::{fit_text, toggler};

pub const MEMORY_SLIDER_LIMITS: (RangeInclusive<u32>, u32) = (512..=32768, 512);

impl InstanceSettingsMenu {
    pub fn view<'a>(
        &'a self,
        inst: &'a Instance,
        mono_font: Font,
        gamemode: bool,
        mangohud: bool,
    ) -> Element<'a, InstanceConfMsg> {
        scrollable(match &self.page {
            InstConfPage::Java => self.java(inst, mono_font).map(InstanceConfMsg::Java),
            InstConfPage::LaunchOptions => self
                .launch_options(inst, mono_font, gamemode, mangohud)
                .map(InstanceConfMsg::LaunchOptions),
            InstConfPage::Mods => self.mod_view(inst),
            InstConfPage::Resourcepacks => self.resourcepack_view(inst),
            InstConfPage::Shaderpacks => self.shader_view(inst),
            InstConfPage::Delete { .. } => self.delete_view(),
        })
        .spacing(SCROLLABLE_SPACING)
        .width(Fill)
        .into()
    }

    fn java_dialog<'a>(
        &'a self,
        inst: &'a Instance,
        cached_javas: Option<&'a [JavaInstall]>,
    ) -> Element<'a, JavaMsg> {
        let selected_bin = inst.settings.java_install.as_ref().map(|j| &j.java_bin);
        column![
            text_input(
                &fl!("inst-settings-jvm-dialog-input-placeholder"),
                &self.java_picker.search
            )
            .on_input(|s| JavaMsg::JavaPicker(JavaPickerMsg::Input(s))),
            row![
                text(fl!("inst-settings-jvm-dialog-major")).width(64.0),
                space::horizontal(),
                space::horizontal(),
                text(fl!("inst-settings-jvm-dialog-vendor")).width(64.0),
                space::horizontal(),
                space::horizontal(),
                text(fl!("inst-settings-jvm-dialog-version")).width(64.0)
            ]
            .padding([0, 10]),
            match cached_javas {
                None => Element::from(text(fl!("inst-settings-jvm-loading")).size(SUB_TITLE_SIZE)),
                Some(j) if j.is_empty() => text(fl!("inst-settings-jvm-zero"))
                    .size(SUB_TITLE_SIZE)
                    .into(),
                Some(javas) => {
                    scrollable(Column::with_children(
                        javas
                            .iter()
                            .filter(|i| i.version.contains(&self.java_picker.search))
                            .enumerate()
                            .map(|(index, install)| {
                                let is_selected = selected_bin == Some(&install.java_bin);
                                mouse_area(
                                    container(row![
                                        text(&install.major).width(64.0),
                                        space::horizontal(),
                                        space::horizontal(),
                                        text(&install.vendor)
                                            .width(64.0)
                                            .ellipsis(text::Ellipsis::End),
                                        space::horizontal(),
                                        space::horizontal(),
                                        text(&install.version)
                                            .width(64.0)
                                            .ellipsis(text::Ellipsis::End)
                                    ])
                                    .padding([5, 10])
                                    .style(
                                        move |theme: &iced::Theme| {
                                            let palette = theme.palette();
                                            let mut style = if !is_selected {
                                                container::background(Background::Color(
                                                    if index % 2 == 0 {
                                                        palette.background.weaker.color
                                                    } else {
                                                        palette.background.weakest.color
                                                    },
                                                ))
                                            } else {
                                                container::primary(theme)
                                            };
                                            style.border = border::color(Color::TRANSPARENT);
                                            style
                                        },
                                    ),
                                )
                                .on_press(JavaMsg::JavaChange(install.clone()))
                                .interaction(mouse::Interaction::Pointer)
                                .into()
                            }),
                    ))
                    .spacing(SCROLLABLE_SPACING)
                    .height(250)
                    .into()
                }
            },
            iced_dialog::button(
                fl!("close"),
                JavaMsg::JavaPicker(JavaPickerMsg::Visible(false))
            )
        ]
        .spacing(FORM_SPACING)
        .into()
    }

    fn java<'a>(&'a self, inst: &'a Instance, mono_font: Font) -> Element<'a, JavaMsg> {
        let (min, max) = (
            inst.settings.java_settings.min_mb,
            inst.settings.java_settings.max_mb,
        );

        column![
            text("Java").size(PAGE_TITLE_SIZE),
            text(fl!("inst-settings-mem-title")).size(SECTION_HEADER_SIZE),
            labeled_slider(
                fl!("inst-settings-mem-min"),
                MEMORY_SLIDER_LIMITS,
                min,
                |v| JavaMsg::MemChange(JavaRam::Min(v)),
                |v| format!("{v} MB")
            ),
            labeled_slider(
                fl!("inst-settings-mem-max"),
                MEMORY_SLIDER_LIMITS,
                max,
                |v| JavaMsg::MemChange(JavaRam::Max(v)),
                |v| format!("{v} MB")
            ),
            settings_row(
                fl!("inst-settings-jvm-title"),
                button(text(fl!("inst-settings-jvm-dialog-btn")))
                    .on_press(JavaMsg::JavaPicker(JavaPickerMsg::Visible(true)))
            ),
            settings_with_info(
                toggler(inst.settings.java_settings.optimized_defaults)
                    .on_toggle(JavaMsg::OptimizedDefaults)
                    .interaction(mouse::Interaction::Pointer)
                    .label(fl!("inst-settings-jvm-defaults")),
                fl!("inst-settings-jvm-defaults", "tooltip")
            ),
            toggler(inst.settings.java_settings.spawn_term)
                .on_toggle(JavaMsg::Term)
                .interaction(mouse::Interaction::Pointer)
                .label(fl!("inst-settings-jvm-term")),
            text(fl!("inst-settings-jvm-arg-title")).size(SECTION_HEADER_SIZE),
            text_editor(&self.custom_java_args)
                .font(mono_font)
                .on_action(JavaMsg::JavaArgEditor)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    fn instance_addon_view<'a>(
        &'a self,
        idx: usize,
        addon: &'a InstanceAddon,
    ) -> Element<'a, InstanceConfMsg> {
        container(
            row![text(&addon.name).ellipsis(text::Ellipsis::End)]
                .spacing(FORM_SPACING)
                .align_y(Center),
        )
        .style(move |theme: &iced::Theme| {
            let palette = theme.palette();
            container::background(Background::Color(if idx % 2 == 0 {
                palette.background.weaker.color
            } else {
                palette.background.weakest.color
            }))
        })
        .height(32)
        .width(Fill)
        .center_y(Fill)
        .into()
    }

    fn mod_view<'a>(&'a self, inst: &'a Instance) -> Element<'a, InstanceConfMsg> {
        column![
            text(fl!("mc-mod", number = 2)).size(PAGE_TITLE_SIZE),
            button("browse modrinth")
                .on_press(InstanceConfMsg::OpenModrinth(ModrinthProjectType::Mod)),
            Column::with_children(
                inst.addon_cache
                    .mods
                    .iter()
                    .enumerate()
                    .map(|(idx, addon)| self.instance_addon_view(idx, addon))
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    fn resourcepack_view<'a>(&'a self, inst: &'a Instance) -> Element<'a, InstanceConfMsg> {
        column![
            text(fl!("mc-resourcepack", number = 2)).size(PAGE_TITLE_SIZE),
            button("browse modrinth").on_press(InstanceConfMsg::OpenModrinth(
                ModrinthProjectType::Resourcepack
            )),
            Column::with_children(
                inst.addon_cache
                    .resourcepacks
                    .iter()
                    .enumerate()
                    .map(|(idx, addon)| self.instance_addon_view(idx, addon))
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    fn shader_view<'a>(&'a self, inst: &'a Instance) -> Element<'a, InstanceConfMsg> {
        column![
            text(fl!("mc-shader", number = 2)).size(PAGE_TITLE_SIZE),
            button("browse modrinth")
                .on_press(InstanceConfMsg::OpenModrinth(ModrinthProjectType::Shader)),
            Column::with_children(
                inst.addon_cache
                    .shaderpacks
                    .iter()
                    .enumerate()
                    .map(|(idx, addon)| self.instance_addon_view(idx, addon))
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    fn launch_options<'a>(
        &'a self,
        inst: &'a Instance,
        mono_font: Font,
        gamemode_installed: bool,
        mangohud_installed: bool,
    ) -> Element<'a, LaunchOptions> {
        let mut view = column![
            text(fl!("inst-settings-launch-options-title")).size(PAGE_TITLE_SIZE),
            text(fl!("inst-settings-launch-options-window-size")).size(SECTION_HEADER_SIZE),
            toggler(inst.settings.window_settings.enabled)
                .label(fl!("enabled"))
                .on_toggle(LaunchOptions::WindowSizeEnabled)
                .interaction(mouse::Interaction::Pointer),
            inst.settings.window_settings.enabled.then(|| row![
                text(fl!("width")),
                text_input("x", &self.window_width).on_input(LaunchOptions::Width),
                text(fl!("height")),
                text_input("y", &self.window_height).on_input(LaunchOptions::Height)
            ]
            .padding([5, 10])
            .align_y(Center)
            .spacing(FORM_SPACING)),
            text(fl!("inst-settings-launch-options-arg-title")).size(SECTION_HEADER_SIZE),
            text_editor(&self.custom_game_args)
                .font(mono_font)
                .on_action(LaunchOptions::GameArgAction),
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING);

        #[cfg(target_os = "linux")]
        {
            let performance_view: Vec<Element<'_, LaunchOptions>> = vec![
                text(fl!("performance")).size(SECTION_HEADER_SIZE).into(),
                settings_with_info(
                    toggler(inst.settings.linux_settings.mangohud)
                        .on_toggle_maybe(mangohud_installed.then_some(LaunchOptions::MangoHud))
                        .label(fl!("inst-settings-launch-options-mangohud"))
                        .interaction(mouse::Interaction::Pointer),
                    fl!("inst-settings-launch-options-mangohud", "tooltip"),
                ),
                settings_with_info(
                    toggler(inst.settings.linux_settings.gamemode)
                        .on_toggle_maybe(gamemode_installed.then_some(LaunchOptions::Gamemode))
                        .label(fl!("inst-settings-launch-options-gamemode"))
                        .interaction(mouse::Interaction::Pointer),
                    fl!("inst-settings-launch-options-gamemode", "tooltip"),
                ),
            ];

            view = view.extend(performance_view);
        }

        view.into()
    }

    fn delete_view<'a>(&'a self) -> Element<'a, InstanceConfMsg> {
        let now = time::Instant::now();
        let animating = self.delete.is_animating(now);
        let armed = self.delete.value();
        let progress = self.delete.remaining(now).as_secs();

        column![
            text(fl!("inst-delete-title")).size(PAGE_TITLE_SIZE),
            text(fl!("inst-delete-msg")).wrapping(text::Wrapping::WordOrGlyph),
            row![
                button(text(fl!("cancel"))).on_press(InstanceConfMsg::Close),
                button(if animating {
                    text(fl!("inst-delete-btn", seconds = progress))
                } else if armed {
                    text(fl!("delete"))
                } else {
                    text(fl!("delete"))
                })
                .on_press_maybe(
                    (!animating).then_some(InstanceConfMsg::Delete(InstanceDeleteMsg::Confirm))
                )
                .style(button::danger),
            ]
            .spacing(FORM_SPACING)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }
}

impl App {
    pub(crate) fn view_instance_settings<'a>(
        &'a self,
        menu: &'a InstanceSettingsMenu,
    ) -> Element<'a, Message> {
        match self
            .cached_instances
            .maybe_get()
            .and_then(|cache| cache.iter().find(|i| i.path == menu.target))
        {
            Some(inst) => {
                // construct a sidebar and title
                let active = &menu.page;
                let full_content = row![
                    sidebar(
                        column![
                            sidebar_button(
                                crate::icons::coffee(),
                                "Java",
                                InstConfPage::Java == *active
                            )
                            .on_press(Message::InstanceConf(
                                InstanceConfMsg::Page(InstConfPage::Java)
                            )),
                            sidebar_button(
                                crate::icons::settings(),
                                fl!("inst-settings-launch-options-title"),
                                InstConfPage::LaunchOptions == *active
                            )
                            .on_press(Message::InstanceConf(
                                InstanceConfMsg::Page(InstConfPage::LaunchOptions)
                            )),
                            sidebar_button(
                                crate::icons::mods(),
                                fl!("mc-mod", number = 2),
                                InstConfPage::Mods == *active
                            )
                            .on_press(Message::InstanceConf(
                                InstanceConfMsg::Page(InstConfPage::Mods)
                            )),
                            sidebar_button(
                                crate::icons::resourcepacks(),
                                fl!("mc-resourcepack", number = 2),
                                InstConfPage::Resourcepacks == *active
                            )
                            .on_press(Message::InstanceConf(
                                InstanceConfMsg::Page(InstConfPage::Resourcepacks)
                            )),
                            sidebar_button(
                                crate::icons::shaderpacks(),
                                fl!("mc-shader", number = 2),
                                InstConfPage::Shaderpacks == *active
                            )
                            .on_press(Message::InstanceConf(
                                InstanceConfMsg::Page(InstConfPage::Shaderpacks)
                            )),
                            rule::horizontal(1),
                            sidebar_button(
                                crate::icons::folder(),
                                fl!("inst-settings-open-mc-folder"),
                                false
                            )
                            .on_press(Message::InstanceConf(InstanceConfMsg::OpenMinecraftFolder)),
                            space::vertical(),
                            self.get_silly_icon()
                        ]
                        .spacing(PAGE_SPACING)
                    ),
                    column![
                        fit_text(fl!(
                            "inst-settings-title",
                            value = format!(
                                "{} - {}",
                                &inst.metadata.display_name, &inst.metadata.version
                            )
                        ))
                        .width(Fill),
                        menu.view(
                            inst,
                            self.monospace_font(),
                            self.gamemode_available,
                            self.mangohud_available,
                        )
                        .map(Message::InstanceConf)
                    ]
                    .spacing(TIGHT_SPACING)
                ]
                .spacing(PAGE_SPACING)
                .padding(PAGE_PADDING);

                dialog(
                    menu.java_picker.open,
                    full_content,
                    menu.java_dialog(inst, self.cached_javas.as_deref())
                        .map(|msg| Message::InstanceConf(InstanceConfMsg::Java(msg))),
                )
                .title(fl!("inst-settings-jvm-dialog-title"))
                .on_press(Message::InstanceConf(InstanceConfMsg::Java(
                    JavaMsg::JavaPicker(JavaPickerMsg::Visible(false)),
                )))
                .max_width(500)
                .max_height(500)
                .into()
            }
            None => self.view_instance_menu(),
        }
    }
}
