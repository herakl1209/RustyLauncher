use std::ops::RangeInclusive;

use crate::{
    handlers::instance_settings::{InstConfAddon, InstConfPage, InstanceSettingsMenu},
    instances::{InstanceSettings, LoaderInstall},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SECTION_HEADER_SIZE,
        SPINNER_LG_BAR, SPINNER_LG_SIZE, SUB_TITLE_SIZE, TIGHT_SPACING,
    },
    widgets::Circular,
};
use iced::{
    Alignment::Center,
    Font,
    Length::Fill,
    font, mouse, never,
    widget::{
        Row, Tooltip, button, column, container, rich_text, row, scrollable, span, text,
        text::Wrapping, text_input, tooltip,
    },
};

use crate::{
    App, Element, InstanceConfMsg, Message, fl,
    instances::Instance,
    jarva::JavaRam,
    jarva::{JavaInstall, JavaMsg, recommended_java},
};
use iced_palace::widget::labeled_slider;
use sweeten::widget::toggler;

impl App {
    // pub(crate) fn view_instance_settings(
    //     &self,
    //     page: &InstConfPage,
    //     inst: &Option<Instance>,
    // ) -> Element<'_, Message> {
    //     let Some(inst) = inst else {
    //         return Circular::new()
    //             .size(SPINNER_LG_SIZE)
    //             .bar_height(SPINNER_LG_BAR)
    //             .into();
    //     };

    //     let display_name = inst.metadata.display_name.clone();
    //     let is_modded = !matches!(inst.metadata.install, LoaderInstall::Vanilla);

    //     let element = match page {
    //         InstConfPage::Java => self.view_instance_settings_java(inst),
    //         InstConfPage::Addons(addon) => self.view_instance_settings_addon(addon, inst),
    //         InstConfPage::Delete { input, error } => {
    //             self.view_instance_settings_delete_menu(input, *error, inst)
    //         }
    //     };

    //     column![
    //         text(fl!(
    //             "inst-settings-title",
    //             value = format!("{}, {}", display_name, &inst.metadata.version)
    //         ))
    //         .size(PAGE_TITLE_SIZE),
    //         row![
    //             container(Element::<Message>::from(
    //                 column![
    //                     self.create_sidebar_button(
    //                         fl!("mc-terms", term = "mod", number = 2),
    //                         crate::icons::mods(),
    //                         is_modded.then_some(Message::InstanceConf(InstanceConfMsg::AddonPage(
    //                             InstConfAddon::Mods
    //                         )))
    //                     ),
    //                     self.create_sidebar_button(
    //                         fl!("mc-terms", term = "resource", number = 2),
    //                         crate::icons::resourcepacks(),
    //                         Message::InstanceConf(InstanceConfMsg::AddonPage(
    //                             InstConfAddon::Resourcepacks
    //                         ))
    //                     ),
    //                     self.create_sidebar_button(
    //                         fl!("mc-terms", term = "shader", number = 2),
    //                         crate::icons::shaderpacks(),
    //                         Message::InstanceConf(InstanceConfMsg::AddonPage(
    //                             InstConfAddon::Shaderpacks
    //                         ))
    //                     ),
    //                     self.create_sidebar_button(
    //                         fl!("java"),
    //                         crate::icons::coffee(),
    //                         Message::InstanceConf(InstanceConfMsg::Page(InstConfPage::Java))
    //                     ),
    //                     self.spacer(),
    //                     self.get_silly_icon()
    //                 ]
    //                 .spacing(FORM_SPACING)
    //                 .height(Fill)
    //             ))
    //             .style(container::bordered_box)
    //             .padding(PAGE_PADDING)
    //             .width(180)
    //             .height(Fill),
    //             scrollable(element)
    //         ],
    //     ]
    //     .padding(PAGE_PADDING)
    //     .into()
    // }

    pub(crate) fn view_instance_settings_java(&self, inst: &Instance) -> Element<'static, Message> {
        let (min, max) = (
            inst.settings.java_settings.min_mb,
            inst.settings.java_settings.max_mb,
        );
        let (limits, step) = (512..=16384, 512u32);

        // wrap later...
        let mut java_wrap = row![].spacing(TIGHT_SPACING);

        if let Some(javas) = self.cached_javas.as_ref() {
            if javas.is_empty() {
                java_wrap = java_wrap.push(text(fl!("inst-settings-jvm-zero")))
            } else {
                let show_all = true;
                let recommended_java = recommended_java(&inst.metadata.version);
                let selected = inst.settings.java_install.as_ref().map(|j| &j.java_bin);
                let is_selected = |j: &JavaInstall| selected == Some(&j.java_bin);

                for install in javas
                    .iter()
                    .filter(|j| show_all || j.major == recommended_java || is_selected(j))
                {
                    let selected = selected == Some(&install.java_bin);

                    let btn: Tooltip<'static, Message> = tooltip(
                        button(text(fl!(
                            "inst-settings-jvm-btn-title",
                            major = install.major
                        )))
                        .style(if selected {
                            button::primary
                        } else {
                            button::secondary
                        })
                        .on_press(Message::InstanceConf(
                            InstanceConfMsg::Java(JavaMsg::JavaChange(install.clone())),
                        )),
                        container(text(fl!(
                            "inst-settings-jvm-tooltip",
                            version = install.version.as_str(),
                            vendor = install.vendor.as_str(),
                            path = install.home.to_string_lossy().to_string()
                        )))
                        .max_width(250)
                        .style(container::bordered_box),
                        tooltip::Position::FollowCursor,
                    );
                    java_wrap = java_wrap.push(btn);
                }
            }
        } else {
            java_wrap = java_wrap.push(text(fl!("inst-settings-jvm-loading")))
        }

        column![
            text(fl!("java")).size(PAGE_TITLE_SIZE),
            text(fl!("inst-settings-mem-title")).size(SECTION_HEADER_SIZE),
            labeled_slider(
                fl!("inst-settings-mem-min"),
                (limits.clone(), step),
                min,
                |v| Message::InstanceConf(InstanceConfMsg::Java(JavaMsg::MemChange(
                    v,
                    JavaRam::Min
                ))),
                |v| format!("{v} MB")
            ),
            labeled_slider(
                fl!("inst-settings-mem-max"),
                (limits.clone(), step),
                max,
                |v| Message::InstanceConf(InstanceConfMsg::Java(JavaMsg::MemChange(
                    v,
                    JavaRam::Max
                ))),
                |v| format!("{v} MB")
            ),
            text(fl!("inst-settings-jvm-title")).size(SECTION_HEADER_SIZE),
            java_wrap.wrap(),
            tooltip(
                row![
                    text(fl!("inst-settings-jvm-defaults")),
                    toggler(inst.settings.java_settings.optimized_defaults)
                        .on_toggle(|t| {
                            Message::InstanceConf(InstanceConfMsg::Java(
                                JavaMsg::OptimizedDefaults(t),
                            ))
                        })
                        .interaction(mouse::Interaction::Pointer)
                ]
                .spacing(TIGHT_SPACING)
                .align_y(Center),
                container(text(fl!("inst-settings-jvm-defaults-tooltip")))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            row![
                text(fl!("inst-settings-jvm-term")),
                toggler(inst.settings.java_settings.spawn_term)
                    .on_toggle(|t| {
                        Message::InstanceConf(InstanceConfMsg::Java(JavaMsg::Term(t)))
                    })
                    .interaction(mouse::Interaction::Pointer)
            ]
            .align_y(Center)
            .spacing(TIGHT_SPACING)
        ]
        .padding(PAGE_PADDING)
        .spacing(PAGE_SPACING)
        .into()
    }

    pub(crate) fn view_instance_settings_addon(
        &self,
        addon_type: &InstConfAddon,
        _inst: &Instance,
    ) -> Element<'_, Message> {
        let label = match addon_type {
            InstConfAddon::Mods => {
                text(fl!("mc-terms", term = "mods", number = 2)).size(PAGE_TITLE_SIZE)
            }
            InstConfAddon::Resourcepacks => {
                text(fl!("mc-terms", term = "resource", number = 2)).size(PAGE_TITLE_SIZE)
            }
            InstConfAddon::Shaderpacks => {
                text(fl!("mc-terms", term = "shader", number = 2)).size(PAGE_TITLE_SIZE)
            }
        };

        column![label,].padding(PAGE_PADDING).into()
    }

    pub(crate) fn view_instance_settings_delete_menu(
        &self,
        input: &str,
        error: bool,
        inst: &Instance,
    ) -> Element<'_, Message> {
        // The Gate
        let name = inst.metadata.display_name.clone();

        column![
            text(fl!("inst-delete-title")).size(PAGE_TITLE_SIZE),
            container(
                rich_text![
                    span(fl!("inst-delete-msg1")),
                    span(name).font(Font {
                        weight: font::Weight::Bold,
                        ..Font::default()
                    }),
                    span(fl!("inst-delete-msg2"))
                ]
                .wrapping(Wrapping::Word)
                .on_link_click(never)
            )
            .max_height(150)
            .max_width(350),
            text_input(&fl!("inst-delete-input"), input)
                .on_input(|s| Message::InstanceConf(InstanceConfMsg::DeleteInput(s))),
            row![
                button(text(fl!("cancel"))).on_press(Message::InstanceConf(InstanceConfMsg::Close)),
                button(text(fl!("delete")))
                    .on_press(Message::InstanceConf(InstanceConfMsg::DeleteConfirm))
                    .style(button::danger),
                error.then(|| text(fl!("inst-delete-invalid")))
            ]
            .spacing(TIGHT_SPACING)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    pub(crate) fn view_instance_settings<'a>(
        &'a self,
        menu: &'a InstanceSettingsMenu,
    ) -> Element<'a, Message> {
        match self
            .cached_instances
            .as_ref()
            .and_then(|cache| cache.iter().find(|i| i.path == menu.target))
        {
            Some(inst) => {
                // construct a sidebar and title

                column![
                    text(fl!(
                        "inst-settings-title",
                        value = format!(
                            "{}, {}",
                            &inst.metadata.display_name, &inst.metadata.version
                        )
                    ))
                    .size(PAGE_TITLE_SIZE),
                    row![
                        container(
                            column![
                                self.create_sidebar_button(
                                    fl!("mc-terms", term = "mod", number = 2),
                                    crate::icons::mods(),
                                    Message::InstanceConf(InstanceConfMsg::AddonPage(
                                        InstConfAddon::Mods
                                    ))
                                ),
                                self.create_sidebar_button(
                                    fl!("mc-terms", term = "resource", number = 2),
                                    crate::icons::resourcepacks(),
                                    Message::InstanceConf(InstanceConfMsg::AddonPage(
                                        InstConfAddon::Resourcepacks
                                    ))
                                ),
                                self.create_sidebar_button(
                                    fl!("mc-terms", term = "shader", number = 2),
                                    crate::icons::shaderpacks(),
                                    Message::InstanceConf(InstanceConfMsg::AddonPage(
                                        InstConfAddon::Shaderpacks
                                    ))
                                ),
                                self.create_sidebar_button(
                                    fl!("java"),
                                    crate::icons::coffee(),
                                    Message::InstanceConf(InstanceConfMsg::Page(
                                        InstConfPage::Java
                                    ))
                                ),
                                self.spacer(),
                                self.get_silly_icon()
                            ]
                            .spacing(PAGE_SPACING)
                        )
                        .padding(PAGE_PADDING)
                        .style(container::bordered_box)
                        .width(180)
                        .height(Fill),
                        scrollable(
                            menu.view(inst, self.cached_javas.as_deref())
                                .map(Message::InstanceConf)
                        )
                    ]
                    .spacing(PAGE_SPACING)
                ]
                .spacing(FORM_SPACING)
                .padding(PAGE_PADDING)
                .into()
            }
            None => self.view_instance_menu(),
        }
    }
}

pub const MEMORY_SLIDER_LIMITS: (RangeInclusive<u32>, u32) = (512..=16384, 512u32);

impl InstanceSettingsMenu {
    pub fn view<'a>(
        &'a self,
        inst: &'a Instance,
        cached_javas: Option<&'a [JavaInstall]>,
    ) -> Element<'a, InstanceConfMsg> {
        match &self.page {
            InstConfPage::Java => self.java(inst, cached_javas),
            InstConfPage::Addons(a) => todo!(),
            InstConfPage::Delete { .. } => self.delete_view(inst),
        }
    }

    fn java_btn<'a>(
        &'a self,
        install: &JavaInstall,
        selected: bool,
    ) -> Element<'a, InstanceConfMsg> {
        tooltip(
            button(text(fl!(
                "inst-settings-jvm-btn-title",
                major = install.major
            )))
            .style(if selected {
                button::primary
            } else {
                button::secondary
            })
            .on_press(InstanceConfMsg::Java(JavaMsg::JavaChange(install.clone()))),
            container(text(fl!(
                "inst-settings-jvm-tooltip",
                vendor = install.vendor.as_str(),
                path = install.home.to_string_lossy(),
                version = install.version.as_str()
            )))
            .max_width(250)
            .style(container::bordered_box),
            tooltip::Position::FollowCursor,
        )
        .into()
    }

    pub fn java<'a>(
        &'a self,
        inst: &'a Instance,
        cached_javas: Option<&'a [JavaInstall]>,
    ) -> Element<'a, InstanceConfMsg> {
        let (min, max) = (
            inst.settings.java_settings.min_mb,
            inst.settings.java_settings.max_mb,
        );

        let java_row: Element<'a, InstanceConfMsg> = match cached_javas {
            None => text(fl!("inst-settings-jvm-loading"))
                .size(SUB_TITLE_SIZE)
                .into(),
            Some([]) => text(fl!("inst-settings-jvm-zero"))
                .size(SUB_TITLE_SIZE)
                .into(),
            Some(javas) => {
                let selected_bin = inst.settings.java_install.as_ref().map(|j| &j.java_bin);
                Row::with_children(
                    javas
                        .iter()
                        .map(|j| self.java_btn(j, selected_bin == Some(&j.java_bin))),
                )
                .spacing(FORM_SPACING)
                .wrap()
                .into()
            }
        };

        column![
            text(fl!("java")).size(PAGE_TITLE_SIZE),
            text(fl!("inst-settings-mem-title")).size(SECTION_HEADER_SIZE),
            labeled_slider(
                fl!("inst-settings-mem-min"),
                MEMORY_SLIDER_LIMITS,
                min,
                |v| InstanceConfMsg::Java(JavaMsg::MemChange(v, JavaRam::Min)),
                |v| format!("{v} MB")
            ),
            labeled_slider(
                fl!("inst-settings-mem-max"),
                MEMORY_SLIDER_LIMITS,
                max,
                |v| InstanceConfMsg::Java(JavaMsg::MemChange(v, JavaRam::Max)),
                |v| format!("{v} MB")
            ),
            text(fl!("inst-settings-jvm-title")).size(SECTION_HEADER_SIZE),
            java_row,
            tooltip(
                row![
                    text(fl!("inst-settings-jvm-defaults")),
                    toggler(inst.settings.java_settings.optimized_defaults)
                        .on_toggle(|t| InstanceConfMsg::Java(JavaMsg::OptimizedDefaults(t)))
                        .interaction(mouse::Interaction::Pointer)
                ]
                .spacing(TIGHT_SPACING)
                .align_y(Center),
                container(text(fl!("inst-settings-jvm-defaults-tooltip")))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            row![
                text(fl!("inst-settings-jvm-term")),
                toggler(inst.settings.java_settings.spawn_term)
                    .on_toggle(|t| InstanceConfMsg::Java(JavaMsg::Term(t)))
                    .interaction(mouse::Interaction::Pointer)
            ]
            .spacing(TIGHT_SPACING)
            .align_y(Center)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    pub fn addons<'a>(&'a self) -> Element<'a, InstanceConfMsg> {
        todo!()
    }

    pub fn delete_view<'a>(&'a self, inst: &'a Instance) -> Element<'a, InstanceConfMsg> {
        column![
            text(fl!("inst-delete-title")).size(PAGE_TITLE_SIZE),
            rich_text![
                span(fl!("inst-delete-msg1")),
                span(&inst.metadata.display_name).font(Font {
                    weight: font::Weight::Bold,
                    ..Default::default()
                }),
                span(fl!("inst-delete-msg2"))
            ]
            .on_link_click(never)
            .wrapping(Wrapping::WordOrGlyph),
            text_input(&fl!("inst-delete-input"), &self.delete.input)
                .on_input(|s| InstanceConfMsg::DeleteInput(s)),
            row![
                button(text(fl!("cancel"))),
                button(text(fl!("delete")))
                    .on_press(InstanceConfMsg::DeleteConfirm)
                    .style(button::danger),
                self.delete.error.then(|| text(fl!("inst-delete-invalid")))
            ]
            .spacing(FORM_SPACING)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }
}
