use crate::{
    handlers::instance_settings::{InstConfAddon, InstConfPage},
    instances::LoaderInstall,
    widgets::Circular,
};
use iced::{
    Alignment::Center,
    Font,
    Length::Fill,
    font, mouse, never,
    widget::{
        Space, Tooltip, button, column, container, rich_text, row, scrollable, span, text,
        text::Wrapping, text_input, tooltip,
    },
};

use crate::{
    App, Element, InstanceConfMsg, Message, fl,
    instances::Instance,
    jarva::JavaRam,
    jarva::{JavaInstall, JavaMsg, recommended_java},
    utils::ui_utils,
};
use iced_palace::widget::labeled_slider;
use sweeten::widget::toggler;

impl App {
    pub(crate) fn view_instance_settings(
        &self,
        page: &InstConfPage,
        inst: &Option<Instance>,
    ) -> Element<'_, Message> {
        let Some(inst) = inst else {
            return Circular::new().size(64.0).bar_height(4.0).into();
        };

        let display_name = inst.metadata.display_name.clone();
        let version_name = inst.metadata.version.clone();
        let is_modded = !matches!(inst.metadata.install, LoaderInstall::Vanilla);

        let element = match page {
            InstConfPage::Java => self.view_instance_settings_java(inst),
            InstConfPage::Addons(addon) => self.view_instance_settings_addon(addon, inst),
            InstConfPage::Delete { input, error } => {
                self.view_instance_settings_delete_menu(input, *error, inst)
            }
        };

        column![
            ui_utils::page_title(fl!(
                "inst-settings-title",
                value = format!("{}, {}", display_name, &inst.metadata.version)
            )),
            row![
                container(Element::<Message>::from(
                    column![
                        self.create_sidebar_button(
                            fl!("mc-terms", term = "mod", number = 2),
                            crate::icons::mods(),
                            is_modded.then_some(Message::InstanceConf(InstanceConfMsg::AddonPage(
                                InstConfAddon::Mods
                            )))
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
                            Message::InstanceConf(InstanceConfMsg::Page(InstConfPage::Java))
                        ),
                        self.spacer(),
                        self.get_silly_icon()
                    ]
                    .spacing(8)
                    .height(Fill)
                ))
                .style(container::bordered_box)
                .padding(10)
                .width(180)
                .height(Fill),
                scrollable(element)
            ],
        ]
        .padding(10)
        .into()
    }

    pub(crate) fn view_instance_settings_java(&self, inst: &Instance) -> Element<'static, Message> {
        let (min, max) = (
            inst.settings.java_settings.min_mb,
            inst.settings.java_settings.max_mb,
        );
        let (limits, step) = (512..=16384, 512u32);

        // wrap later...
        let mut java_wrap = row![].spacing(4.0);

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
            ui_utils::page_title(fl!("java")),
            ui_utils::sub_title_sized(fl!("inst-settings-mem-title"), 18.0),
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
            ui_utils::sub_title_sized(fl!("inst-settings-jvm-title"), 18.0),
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
                .spacing(4)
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
            .spacing(4)
        ]
        .padding(10)
        .spacing(10)
        .into()
    }

    pub(crate) fn view_instance_settings_addon(
        &self,
        addon_type: &InstConfAddon,
        _inst: &Instance,
    ) -> Element<'_, Message> {
        let label = match addon_type {
            InstConfAddon::Mods => ui_utils::page_title(fl!("mc-terms", term = "mods", number = 2)),
            InstConfAddon::Resourcepacks => {
                ui_utils::page_title(fl!("mc-terms", term = "resource", number = 2))
            }
            InstConfAddon::Shaderpacks => {
                ui_utils::page_title(fl!("mc-terms", term = "shader", number = 2))
            }
        };

        column![label,].padding(10).into()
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
            ui_utils::page_title(fl!("inst-delete-title")),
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
            .spacing(4)
        ]
        .spacing(8)
        .padding(10)
        .into()
    }
}
