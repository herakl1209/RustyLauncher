use const_format::formatcp;
use iced::{
    Background, Center, Fill, Font, Theme, Widget, border, font,
    widget::{
        center_y, column, combo_box, container, iced, row, scrollable, slider, space, text, void,
    },
};
use strum::VariantArray;
use sweeten::{button, checkbox, pick_list, radio};

use crate::{
    LOGS_DIR, THEMES_DIR,
    action::Action,
    fl, icons, localize,
    settings::{self, DownloadJava, SidebarPlacement},
    stylefns::{
        ITEM_SPACING, PAGE_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING, SMOL_PADDING,
        link_button, page_title, section_title, settings_row, settings_with_info, sidebar_button,
    },
    themes::{SillyIcon, display_silly_icon},
    widgets::Linear,
};

const WEBSITE: &'static str = match option_env!("WEBSITE") {
    Some(website) => website,
    None => "https://rustylauncher.codeberg.page",
};

const DISCORD_LINK: &'static str = match option_env!("DISCORD") {
    Some(discord) => discord,
    None => formatcp!("{WEBSITE}/discord"),
};

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    General,
    Appearance, // adding scale_factor here causes a lot of complications
    About,
}

pub struct Settings {
    pub page: Page,
    pub scale_factor: f32,
    pub themes: Vec<Theme>,
    pub custom_themes: Vec<Theme>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Page(Page),
    SwitchTheme(Theme),
    SwitchSidebarPlacement(SidebarPlacement),
    ScaleFactor(f32),
    ScaleFactorReleased,
    SwitchIcon(SillyIcon),
    ClearIcon,
    SwitchLanguage(String),
    ToggleHardwareAcceleration(bool),
    SwitchJavaDownload(settings::DownloadJava),
    LinkDialogToggle(bool),
    ToggleUnstableUpdateReleases(bool),
    ChangeMonospaceFont(font::Family),
    OpenDiscord,
    OpenWebsite,
    OpenLogFolder,
    OpenThemesFolder,
    ClearHttpCache,
}

pub enum Instruction {
    SwitchLocale,
    SwitchAppTheme,
    SwitchMonospaceFont,
    ClearHttpCache,
}

fn locale_name(locale: &str) -> String {
    if let Some((_, name)) = localize::LOCALE_NAMES.iter().find(|(l, _)| *l == locale) {
        name.to_string()
    } else {
        locale.into()
    }
}

pub fn sort_by_luminance(theme: &Theme) -> u32 {
    (theme.seed().background.relative_luminance() * 1_000.0) as u32
}

impl Settings {
    pub fn new(scale_factor: f32, custom_themes: Vec<Theme>) -> Self {
        use itertools::Itertools;

        let mut custom_themes = custom_themes;
        custom_themes.sort_by_key(sort_by_luminance);

        Self {
            page: Page::General,
            scale_factor,
            themes: Theme::ALL
                .iter()
                .chain(custom_themes.iter())
                .sorted_by_key(|t| sort_by_luminance(t))
                .rev()
                .cloned()
                .collect(),
            custom_themes,
        }
    }

    pub fn update(
        &mut self,
        msg: Message,
        settings: &mut crate::Settings,
    ) -> Action<Instruction, Message> {
        match msg {
            Message::Page(page) => self.page = page,
            Message::SwitchTheme(theme) => {
                settings.appearance.theme = settings::Theme::from_iced_theme(&theme);

                return Action::instruction(Instruction::SwitchAppTheme);
            }
            Message::SwitchSidebarPlacement(sidebar_placement) => {
                settings.appearance.sidebar_placement = sidebar_placement
            }
            Message::ScaleFactor(factor) => {
                self.scale_factor = factor;
            }
            Message::ScaleFactorReleased => {
                settings.appearance.scale_factor = self.scale_factor;
            }
            Message::SwitchIcon(icon) => settings.appearance.icon = Some(icon),
            Message::ClearIcon => settings.appearance.icon = None,
            Message::SwitchLanguage(locale) => {
                settings.locale = Some(locale);

                return Action::instruction(Instruction::SwitchLocale);
            }
            Message::ToggleHardwareAcceleration(t) => {
                settings.use_hardware_acceleration = t;
            }
            Message::LinkDialogToggle(t) => settings.modrinth.no_link_dialog = t,
            Message::ToggleUnstableUpdateReleases(t) => {
                settings.modrinth.unstable_update_releases = t
            }
            Message::SwitchJavaDownload(download_java) => {
                settings.java.download_java = download_java
            }
            Message::ChangeMonospaceFont(family) => {
                if let font::Family::Name(name) = family {
                    settings.appearance.monospace_font = Some(name.to_string());

                    return Action::instruction(Instruction::SwitchMonospaceFont);
                }
            }
            Message::OpenWebsite => {
                let _ = opener::open_browser(WEBSITE);
            }
            Message::OpenDiscord => {
                let _ = opener::open_browser(DISCORD_LINK);
            }
            Message::OpenLogFolder => {
                let _ = opener::open(&**LOGS_DIR);
            }
            Message::OpenThemesFolder => {
                let _ = opener::open(&**THEMES_DIR);
            }
            Message::ClearHttpCache => return Action::instruction(Instruction::ClearHttpCache),
        }
        Action::none()
    }

    pub fn title(&self) -> String {
        fl!("navbar-settings")
    }

    pub fn view<'a>(
        &'a self,
        settings: &'a crate::Settings,
        selected_theme: &'a Theme,
        selected_mono_font: Font,
        selected_locale: &'a String,
        fonts: &'a Option<combo_box::State<font::Family>>,
    ) -> impl Widget<Message> {
        scrollable(match &self.page {
            Page::General => self.view_general_page(settings, selected_locale).boxed(),
            Page::Appearance => self
                .view_appearance_page(
                    &settings.appearance,
                    selected_theme,
                    selected_mono_font,
                    fonts,
                )
                .boxed(),
            Page::About => self.view_about_page().boxed(),
        })
        .spacing(SCROLLABLE_SPACING)
        .width(Fill)
    }

    pub fn view_general_page<'a>(
        &'a self,
        settings: &'a crate::Settings,
        selected_locale: &'a String,
    ) -> impl Widget<Message> {
        column![
            settings_row(
                fl!("settings-language"),
                pick_list(Some(selected_locale), localize::all_locales(), |locale| {
                    locale_name(&locale)
                })
                .on_select(Message::SwitchLanguage)
            ),
            settings_with_info(
                checkbox(settings.use_hardware_acceleration)
                    .on_toggle(Message::ToggleHardwareAcceleration)
                    .label(fl!("settings-hardware-acceleration")),
                fl!("settings-hardware-acceleration", "info")
            ),
            settings_with_info(
                settings_row(
                    fl!("settings-clear-cache"),
                    button(text(fl!("clear"))).on_press(Message::ClearHttpCache)
                ),
                fl!("settings-clear-cache", "info")
            ),
            section_title("Java"),
            text(fl!("settings-automatic-java-download")),
            radio(
                Some(settings.java.download_java),
                DownloadJava::VARIANTS.iter().copied(),
                |download_java| match download_java {
                    DownloadJava::Always => fl!("always"),
                    DownloadJava::RequiredIsMissing =>
                        fl!("settings-automatic-java-download-missing"),
                    DownloadJava::Never => fl!("never"),
                }
            )
            .on_select(Message::SwitchJavaDownload),
            section_title("Modrinth"),
            settings_with_info(
                // i have to invert logic here as the prompt inside of the link dialog is different from this one
                // and here that dialog prompt isn't great
                checkbox(!settings.modrinth.no_link_dialog)
                    .on_toggle(|t| Message::LinkDialogToggle(!t))
                    .label(fl!("settings-link-dialog"),),
                fl!("settings-link-dialog", "info")
            ),
            settings_with_info(
                checkbox(settings.modrinth.unstable_update_releases)
                    .on_toggle(Message::ToggleUnstableUpdateReleases)
                    .label(fl!("settings-unstable-update-releases")),
                fl!("settings-unstable-update-releases", "info")
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    pub fn view_appearance_page<'a>(
        &'a self,
        appearance: &'a settings::Appearance,
        selected_theme: &'a Theme,
        selected_mono_font: Font,
        fonts: &'a Option<combo_box::State<font::Family>>,
    ) -> impl Widget<Message> {
        column![
            settings_row(
                fl!("settings-themes"),
                row![
                    self.themers(selected_theme),
                    button(icons::folder().view())
                        .on_press(Message::OpenThemesFolder)
                        .style(button::text)
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center)
            ),
            text(fl!("settings-sidebar-placement")),
            radio(
                Some(appearance.sidebar_placement),
                SidebarPlacement::VARIANTS.iter().copied(),
                |placement| match placement {
                    SidebarPlacement::Left => fl!("left"),
                    SidebarPlacement::Right => fl!("right"),
                }
            )
            .on_select(Message::SwitchSidebarPlacement)
            .horizontal(true),
            settings_with_info(
                settings_row(
                    fl!("settings-scale-factor"),
                    slider(-1.0..=1.0, self.scale_factor.log2(), |scale_factor| {
                        Message::ScaleFactor((scale_factor.exp2() * 10.0).round() / 10.0)
                    })
                    .step(f32::EPSILON)
                    .on_release(Message::ScaleFactorReleased)
                ),
                fl!("settings-scale-factor", "info")
            ),
            settings_with_info(
                settings_row(
                    fl!("settings-mascot"),
                    pick_list(
                        appearance.icon,
                        pick_list::options![
                            pick_list::deselect(fl!("nothing")),
                            SillyIcon::VARIANTS
                        ],
                        SillyIcon::to_string
                    )
                    .on_select(Message::SwitchIcon)
                    .on_deselect(Message::ClearIcon)
                    .placeholder(fl!("settings-mascot", "placeholder"))
                ),
                fl!("settings-mascot", "info")
            ),
            settings_with_info(
                settings_row(
                    fl!("settings-monospace-font"),
                    match &fonts {
                        Some(families) => combo_box(
                            families,
                            fl!("settings-monospace-font-picker"),
                            Some(&selected_mono_font.family),
                            Message::ChangeMonospaceFont
                        )
                        .boxed(),
                        None => Linear::new().boxed(),
                    }
                ),
                fl!("settings-monospace-font", "info")
            ),
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    fn themers<'a>(&'a self, selected_theme: &'a Theme) -> impl Widget<Message> {
        let swatch = |color| {
            container(void())
                .width(16)
                .height(16)
                .style(move |_theme: &Theme| container::Style {
                    border: border::rounded(f32::MAX),
                    ..container::background(Background::Color(color))
                })
        };

        pick_list(
            Some(selected_theme),
            pick_list::options![
                pick_list::group(fl!("settings-themes"), &self.themes),
                pick_list::group(fl!("settings-custom-themes"), &self.custom_themes)
            ],
            move |theme| {
                let seed = theme.seed();
                pick_list::Content::Element(
                    center_y(
                        row![
                            text(theme.to_string())
                                .ellipsis(text::Ellipsis::Middle)
                                .wrapping(text::Wrapping::Word)
                                .width(Fill),
                            row([seed.primary, seed.success, seed.danger,]
                                .into_iter()
                                .map(swatch))
                            .spacing(ITEM_SPACING)
                        ]
                        .spacing(PAIR_SPACING)
                        .padding(SMOL_PADDING)
                        .align_y(Center),
                    )
                    .height(36)
                    .width(200)
                    .boxed(),
                )
            },
        )
        .on_select(|theme| Message::SwitchTheme(theme.clone()))
        .boxed()
    }

    pub fn view_about_page(&self) -> impl Widget<Message> {
        column![
            page_title("RustyLauncher"),
            text(fl!(
                "settings-about-version",
                version = env!("CARGO_PKG_VERSION")
            )),
            text(fl!(
                "settings-about-made-by",
                authors = env!("CARGO_PKG_AUTHORS")
            )),
            link_button("Discord".into(), Message::OpenDiscord),
            link_button(fl!("website"), Message::OpenWebsite),
            iced(12.0),
            button(text(fl!("settings-about-open-logs-folder"))).on_press(Message::OpenLogFolder),
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    pub fn sidebar(&self, icon: &Option<SillyIcon>) -> impl Widget<Message> {
        column![
            sidebar_button(
                icons::settings(),
                fl!("settings-general"),
                self.page == Page::General
            )
            .on_press(Message::Page(Page::General)),
            sidebar_button(
                icons::appearance(),
                fl!("settings-appearance"),
                self.page == Page::Appearance
            )
            .on_press(Message::Page(Page::Appearance)),
            sidebar_button(
                icons::info(),
                fl!("settings-about"),
                self.page == Page::About
            )
            .on_press(Message::Page(Page::About)),
            space::vertical(),
            display_silly_icon(icon)
        ]
        .spacing(ITEM_SPACING)
    }
}
