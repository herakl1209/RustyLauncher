use std::ops::RangeInclusive;

use crate::{
    handlers::instance_settings::{
        InstConfAddon, InstConfPage, InstanceDeleteMsg, InstanceSettingsMenu,
    },
    jarva::JavaAdvancedMsg,
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SECTION_HEADER_SIZE,
        SUB_TITLE_SIZE, TIGHT_SPACING,
    },
};
use iced::{
    Length::Fill,
    mouse, time,
    widget::{Row, button, column, container, row, scrollable, space, text, text_input, tooltip},
};

use crate::{
    App, Element, InstanceConfMsg, Message, fl,
    instances::Instance,
    jarva::JavaRam,
    jarva::{JavaInstall, JavaMsg},
};
use iced_palace::widget::labeled_slider;
use sweeten::{fit_text, widget::toggler};

pub const MEMORY_SLIDER_LIMITS: (RangeInclusive<u32>, u32) = (512..=16384, 512u32);

impl InstanceSettingsMenu {
    pub fn view<'a>(
        &'a self,
        inst: &'a Instance,
        cached_javas: Option<&'a [JavaInstall]>,
    ) -> Element<'a, InstanceConfMsg> {
        scrollable(match &self.page {
            InstConfPage::Java => self.java(inst, cached_javas),
            InstConfPage::Addons(_) => self.addons(),
            InstConfPage::Delete { .. } => self.delete_view(),
        })
        .height(Fill)
        .into()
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
                |v| InstanceConfMsg::Java(JavaMsg::MemChange(JavaRam::Min(v))),
                |v| format!("{v} MB")
            ),
            labeled_slider(
                fl!("inst-settings-mem-max"),
                MEMORY_SLIDER_LIMITS,
                max,
                |v| InstanceConfMsg::Java(JavaMsg::MemChange(JavaRam::Max(v))),
                |v| format!("{v} MB")
            ),
            text(fl!("inst-settings-jvm-title")).size(SECTION_HEADER_SIZE),
            java_row,
            text(fl!("or")),
            tooltip(
                row![
                    text_input(
                        &fl!("inst-settings-jvm-custom-path"),
                        &self.java_state.entered
                    )
                    .on_input(|s| InstanceConfMsg::Java(JavaMsg::Checker(
                        JavaAdvancedMsg::EnterPath(s)
                    ))),
                    button(text(fl!("check"))).on_press(InstanceConfMsg::Java(JavaMsg::Checker(
                        JavaAdvancedMsg::CheckPath
                    )))
                ]
                .spacing(TIGHT_SPACING),
                container(text(fl!("inst-settings-jvm-custom-note")))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            self.java_state
                .check
                .map(|results| text(fl!("inst-settings-jvm-check", kind = results))),
            tooltip(
                toggler(inst.settings.java_settings.optimized_defaults)
                    .on_toggle(|t| InstanceConfMsg::Java(JavaMsg::OptimizedDefaults(t)))
                    .interaction(mouse::Interaction::Pointer)
                    .label(fl!("inst-settings-jvm-defaults"))
                    .size(18.0),
                container(text(fl!("inst-settings-jvm-defaults-tooltip")))
                    .max_width(250)
                    .style(container::bordered_box),
                tooltip::Position::FollowCursor
            ),
            toggler(inst.settings.java_settings.spawn_term)
                .on_toggle(|t| InstanceConfMsg::Java(JavaMsg::Term(t)))
                .interaction(mouse::Interaction::Pointer)
                .label(fl!("inst-settings-jvm-term"))
                .size(18.0),
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    pub fn addons<'a>(&'a self) -> Element<'a, InstanceConfMsg> {
        todo!()
    }

    pub fn delete_view<'a>(&'a self) -> Element<'a, InstanceConfMsg> {
        let now = time::Instant::now();
        let animating = self.delete.is_animating(now);
        let armed = self.delete.value();
        let progress = self.delete.remaining(time::Instant::now()).as_secs();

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
                    (!animating).then(|| InstanceConfMsg::Delete(InstanceDeleteMsg::Confirm))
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
            .as_ref()
            .and_then(|cache| cache.iter().find(|i| i.path == menu.target))
        {
            Some(inst) => {
                // construct a sidebar and title

                column![
                    fit_text(fl!(
                        "inst-settings-title",
                        value = format!(
                            "{}, {}",
                            &inst.metadata.display_name, &inst.metadata.version
                        )
                    ))
                    .width(Fill),
                    row![
                        container(
                            column![
                                self.create_sidebar_button(
                                    fl!("mc-terms", term = "mod", number = 2),
                                    crate::icons::mods(),
                                    Message::InstanceConf(InstanceConfMsg::Page(
                                        InstConfPage::Addons(InstConfAddon::Mods)
                                    ))
                                ),
                                self.create_sidebar_button(
                                    fl!("mc-terms", term = "resource", number = 2),
                                    crate::icons::resourcepacks(),
                                    Message::InstanceConf(InstanceConfMsg::Page(
                                        InstConfPage::Addons(InstConfAddon::Resourcepacks)
                                    ))
                                ),
                                self.create_sidebar_button(
                                    fl!("mc-terms", term = "shader", number = 2),
                                    crate::icons::shaderpacks(),
                                    Message::InstanceConf(InstanceConfMsg::Page(
                                        InstConfPage::Addons(InstConfAddon::Shaderpacks)
                                    ))
                                ),
                                self.create_sidebar_button(
                                    fl!("java"),
                                    crate::icons::coffee(),
                                    Message::InstanceConf(InstanceConfMsg::Page(
                                        InstConfPage::Java
                                    ))
                                ),
                                space().height(Fill),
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
