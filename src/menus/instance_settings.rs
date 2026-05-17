use std::ops::RangeInclusive;

use crate::{
    handlers::instance_settings::{
        InstConfAddon, InstConfPage, InstanceDeleteMsg, InstanceSettingsMenu, LaunchOptions,
    },
    jarva::JavaAdvancedMsg,
    stylefns::{quick_tooltip, sidebar, sidebar_button},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING,
        SECTION_HEADER_SIZE, SUB_TITLE_SIZE, TIGHT_SPACING,
    },
};
use iced::{
    Alignment::Center,
    Length::Fill,
    mouse, time,
    widget::{
        Row, button, column, row, rule, scrollable, space::vertical, text, text_editor, text_input,
        tooltip,
    },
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
        gamemode: bool,
        mangohud: bool,
    ) -> Element<'a, InstanceConfMsg> {
        scrollable(match &self.page {
            InstConfPage::Java => self.java(inst, cached_javas).map(InstanceConfMsg::Java),
            InstConfPage::Addons(kind) => self.addons(kind),
            InstConfPage::LaunchOptions => self
                .launch_options(inst, gamemode, mangohud)
                .map(InstanceConfMsg::LaunchOptions),
            InstConfPage::Delete { .. } => self.delete_view(),
        })
        .spacing(SCROLLABLE_SPACING)
        .height(Fill)
        .into()
    }

    fn java_btn<'a>(&'a self, install: &JavaInstall, selected: bool) -> Element<'a, JavaMsg> {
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
            .on_press(JavaMsg::JavaChange(install.clone())),
            quick_tooltip(fl!(
                "inst-settings-jvm-tooltip",
                vendor = install.vendor.as_str(),
                path = install.home.to_string_lossy(),
                version = install.version.as_str()
            )),
            tooltip::Position::FollowCursor,
        )
        .into()
    }

    pub fn java<'a>(
        &'a self,
        inst: &'a Instance,
        cached_javas: Option<&'a [JavaInstall]>,
    ) -> Element<'a, JavaMsg> {
        let (min, max) = (
            inst.settings.java_settings.min_mb,
            inst.settings.java_settings.max_mb,
        );

        let java_row: Element<'a, JavaMsg> = match cached_javas {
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
            text(fl!("inst-settings-jvm-title")).size(SECTION_HEADER_SIZE),
            java_row,
            text(fl!("or")),
            tooltip(
                row![
                    text_input(
                        &fl!("inst-settings-jvm-custom-path"),
                        &self.java_state.entered
                    )
                    .on_input(|s| JavaMsg::Checker(JavaAdvancedMsg::EnterPath(s))),
                    button(text(fl!("check")))
                        .on_press(JavaMsg::Checker(JavaAdvancedMsg::CheckPath))
                ]
                .spacing(TIGHT_SPACING),
                quick_tooltip(fl!("inst-settings-jvm-custom-note")),
                tooltip::Position::Right
            ),
            self.java_state
                .check
                .map(|results| text(fl!("inst-settings-jvm-check", kind = results))),
            tooltip(
                toggler(inst.settings.java_settings.optimized_defaults)
                    .on_toggle(|t| JavaMsg::OptimizedDefaults(t))
                    .interaction(mouse::Interaction::Pointer)
                    .label(fl!("inst-settings-jvm-defaults"))
                    .size(18.0),
                quick_tooltip(fl!("inst-settings-jvm-defaults-tooltip")),
                tooltip::Position::Right
            ),
            toggler(inst.settings.java_settings.spawn_term)
                .on_toggle(|t| JavaMsg::Term(t))
                .interaction(mouse::Interaction::Pointer)
                .label(fl!("inst-settings-jvm-term"))
                .size(18.0),
            inst.settings.java_settings.spawn_term.then(|| row![
                text(fl!("inst-settings-jvm-term-line")),
                text_input("0", &inst.settings.java_settings.term_limit.to_string())
                    .on_input(JavaMsg::TermSize),
            ]
            .padding([5, 10])
            .align_y(Center)
            .spacing(TIGHT_SPACING)),
            text(fl!("inst-settings-jvm-arg-title")).size(SECTION_HEADER_SIZE),
            text_editor(&self.custom_java_args).on_action(JavaMsg::JavaArgEditor)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    pub fn addons<'a>(&'a self, addon: &InstConfAddon) -> Element<'a, InstanceConfMsg> {
        button("Open Modrinth")
            .on_press(InstanceConfMsg::OpenModrinth(*addon))
            .into()
    }

    pub fn launch_options<'a>(
        &'a self,
        inst: &'a Instance,
        gamemode: bool,
        mangohud: bool,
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
                text_input("0", &inst.settings.window_settings.width.to_string())
                    .on_input(LaunchOptions::Width),
                text(fl!("height")),
                text_input("0", &inst.settings.window_settings.height.to_string())
                    .on_input(LaunchOptions::Height)
            ]
            .padding([5, 10])
            .align_y(Center)
            .spacing(FORM_SPACING)),
            text(fl!("inst-settings-launch-options-arg-title")).size(SECTION_HEADER_SIZE),
            text_editor(&self.custom_game_args).on_action(LaunchOptions::GameArgAction)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING);

        #[cfg(target_os = "linux")]
        {
            view = view.push(text(fl!("performance")).size(SECTION_HEADER_SIZE));
            view = view.push(tooltip(
                toggler(inst.settings.linux_settings.mangohud)
                    .label(fl!("inst-settings-launch-options-mangohud"))
                    .on_toggle_maybe(mangohud.then(|| LaunchOptions::MangoHud))
                    .interaction(mouse::Interaction::Pointer),
                quick_tooltip(fl!("inst-settings-launch-options-mangohud-tooltip")),
                tooltip::Position::Right,
            ));
            view = view.push(tooltip(
                toggler(inst.settings.linux_settings.gamemode)
                    .label(fl!("inst-settings-launch-options-gamemode"))
                    .on_toggle_maybe(gamemode.then(|| LaunchOptions::Gamemode))
                    .interaction(mouse::Interaction::Pointer),
                quick_tooltip(fl!("inst-settings-launch-options-gamemode-tooltip")),
                tooltip::Position::Right,
            ));
        }

        view.into()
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
                let active = &menu.page;
                row![
                    sidebar(
                        column![
                            sidebar_button(
                                crate::icons::mods(),
                                fl!("mc-terms", term = "mod", number = 2),
                                InstConfPage::Addons(InstConfAddon::Mods) == *active
                            )
                            .on_press(Message::InstanceConf(
                                InstanceConfMsg::Page(InstConfPage::Addons(InstConfAddon::Mods))
                            )),
                            sidebar_button(
                                crate::icons::resourcepacks(),
                                fl!("mc-terms", term = "resource", number = 2),
                                InstConfPage::Addons(InstConfAddon::Resourcepacks) == *active
                            )
                            .on_press(Message::InstanceConf(
                                InstanceConfMsg::Page(InstConfPage::Addons(
                                    InstConfAddon::Resourcepacks
                                ))
                            )),
                            sidebar_button(
                                crate::icons::shaderpacks(),
                                fl!("mc-terms", term = "shader", number = 2),
                                InstConfPage::Addons(InstConfAddon::Shaderpacks) == *active
                            )
                            .on_press(Message::InstanceConf(
                                InstanceConfMsg::Page(InstConfPage::Addons(
                                    InstConfAddon::Shaderpacks
                                ))
                            )),
                            sidebar_button(
                                crate::icons::coffee(),
                                fl!("java"),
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
                            rule::horizontal(2),
                            sidebar_button(
                                crate::icons::folder(),
                                fl!("inst-settings-open-mc-folder"),
                                false
                            )
                            .on_press(Message::InstanceConf(InstanceConfMsg::OpenMinecraftFolder)),
                            vertical(),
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
                        scrollable(
                            menu.view(
                                inst,
                                self.cached_javas.as_deref(),
                                self.gamemode_available,
                                self.mangohud_available
                            )
                            .map(Message::InstanceConf)
                        )
                    ]
                    .spacing(TIGHT_SPACING)
                ]
                .spacing(PAGE_SPACING)
                .padding(PAGE_PADDING)
                .into()
            }
            None => self.view_instance_menu(),
        }
    }
}
