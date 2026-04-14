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
    App, Element, InstanceConfMsg, Message,
    instances::Instance,
    jarva::JavaRam,
    jarva::{JavaInstall, JavaMsg, recommended_java},
    utils::{tr, trs, ui_utils},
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
            return column![
                Circular::new().size(64.0).bar_height(4.0),
                tr("instance_settings_menu.waiting_instance")
            ]
            .into();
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
            ui_utils::page_title(format!("{}, {}", display_name, version_name)),
            row![
                container(Element::<Message>::from(
                    column![
                        self.create_sidebar_button(
                            trs("minecraft_terms.mods"),
                            crate::icons::mods(),
                            is_modded.then_some(Message::InstanceConf(InstanceConfMsg::AddonPage(
                                InstConfAddon::Mods
                            )))
                        ),
                        self.create_sidebar_button(
                            trs("minecraft_terms.resourcepacks"),
                            crate::icons::resourcepacks(),
                            Message::InstanceConf(InstanceConfMsg::AddonPage(
                                InstConfAddon::Resourcepacks
                            ))
                        ),
                        self.create_sidebar_button(
                            trs("minecraft_terms.shaderpacks"),
                            crate::icons::shaderpacks(),
                            Message::InstanceConf(InstanceConfMsg::AddonPage(
                                InstConfAddon::Shaderpacks
                            ))
                        ),
                        self.create_sidebar_button(
                            trs("instance_settings_menu.java"),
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
                java_wrap = java_wrap.push(tr("instance_settings_menu.no_java"))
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
                        button(text(t!("java_manager.java", major = install.major)))
                            .style(if selected {
                                button::primary
                            } else {
                                button::secondary
                            })
                            .on_press(Message::InstanceConf(InstanceConfMsg::Java(
                                JavaMsg::JavaChange(install.clone()),
                            ))),
                        container(text(t!(
                            "java_manager.java_tooltip",
                            version = &install.version,
                            vendor = &install.vendor,
                            path = &install.home.to_string_lossy()
                        )))
                        .max_width(250)
                        .style(container::bordered_box),
                        tooltip::Position::FollowCursor,
                    );
                    java_wrap = java_wrap.push(btn);
                }
            }
        } else {
            java_wrap = java_wrap.push(tr("instance_settings_menu.waiting_java"))
        }

        column![
            ui_utils::page_title(t!("instance_settings_menu.java")),
            ui_utils::sub_title_sized(t!("instance_settings_menu.ram_limits"), 18.0),
            labeled_slider(
                t!("instance_settings_menu.min_ram"),
                (limits.clone(), step),
                min,
                |v| Message::InstanceConf(InstanceConfMsg::Java(JavaMsg::MemChange(
                    v,
                    JavaRam::Min
                ))),
                |v| format!("{v} MB")
            ),
            labeled_slider(
                t!("instance_settings_menu.max_ram"),
                (limits.clone(), step),
                max,
                |v| Message::InstanceConf(InstanceConfMsg::Java(JavaMsg::MemChange(
                    v,
                    JavaRam::Max
                ))),
                |v| format!("{v} MB")
            ),
            ui_utils::sub_title_sized(t!("java_manager.title"), 18.0),
            java_wrap.wrap(),
            tooltip(
                row![
                    tr("instance_settings_menu.optimized_defaults"),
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
                container(tr("instance_settings_menu.optimized_default_tooltip"))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            row![
                tr("instance_settings_menu.spawn_term"),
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
            InstConfAddon::Mods => ui_utils::page_title(t!("minecraft_terms.mods")),
            InstConfAddon::Resourcepacks => {
                ui_utils::page_title(t!("minecraft_terms.resourcepacks"))
            }
            InstConfAddon::Shaderpacks => ui_utils::page_title(t!("minecraft_terms.shaderpacks")),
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

        let err_element: Element<'_, Message> = match error {
            true => tr("instance_settings_menu.invalid_profile_name").into(),
            false => Space::new().into(),
        };

        column![
            ui_utils::page_title(t!("instance_settings_menu.delete_title")),
            container(
                rich_text![
                    span(t!("instance_settings_menu.delete_subtitle")),
                    span(name).font(Font {
                        weight: font::Weight::Bold,
                        ..Font::default()
                    }),
                    span(t!("instance_settings_menu.delete_subtitle_2"))
                ]
                .wrapping(Wrapping::Word)
                .on_link_click(never)
            )
            .max_height(150)
            .max_width(350),
            text_input(&trs("instance_settings_menu.delete_text_input"), input)
                .on_input(|s| Message::InstanceConf(InstanceConfMsg::DeleteInput(s))),
            row![
                button(tr("misc.cancel")).on_press(Message::InstanceConf(InstanceConfMsg::Close)),
                button(tr("misc.delete"))
                    .on_press(Message::InstanceConf(InstanceConfMsg::DeleteConfirm))
                    .style(button::danger),
                err_element
            ]
            .spacing(4)
        ]
        .spacing(8)
        .padding(10)
        .into()
    }
}
