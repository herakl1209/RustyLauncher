use iced::{
    Background, Center, Fill, Font, Theme, Widget, border, font,
    widget::{
        column, combo_box, container, iced, right_center, row, scrollable, slider, space, text,
        void,
    },
};
use sweeten::{button, checkbox, pick_list};

use crate::{
    LOGS_DIR, THEMES_DIR,
    action::Action,
    fl, icons, localize,
    settings::{self, DownloadJava},
    stylefns::{
        ITEM_SPACING, PAGE_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING, page_title,
        section_title, settings_row, settings_with_info, sidebar_button,
    },
    themes::{SillyIcon, display_silly_icon},
    widgets::Linear,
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
    ScaleFactor(f32),
    ScaleFactorReleased,
    SwitchIcon(SillyIcon),
    ClearIcon,
    SwitchLanguage(String),
    SwitchJavaDownload(settings::DownloadJava),
    LinkDialogToggle(bool),
    ChangeMonospaceFont(font::Family),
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
            Message::LinkDialogToggle(t) => settings.modrinth.no_link_dialog = t,
            Message::SwitchJavaDownload(download_java) => {
                settings.java.download_java = download_java
            }
            Message::ChangeMonospaceFont(family) => {
                if let font::Family::Name(name) = family {
                    settings.appearance.monospace_font = Some(name.to_string());

                    return Action::instruction(Instruction::SwitchMonospaceFont);
                }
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
                .view_appearance_page(settings, selected_theme, selected_mono_font, fonts)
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
                .typeahead(|locale| locale_name(&locale))
            ),
            section_title("Java"),
            settings_row(
                fl!("settings-automatic-java-download"),
                pick_list(
                    Some(&settings.java.download_java),
                    DownloadJava::ALL,
                    |option| match option {
                        DownloadJava::Always => fl!("always"),
                        DownloadJava::RequiredIsMissing =>
                            fl!("settings-automatic-java-download-missing"),
                        DownloadJava::Never => fl!("never"),
                    }
                )
                .on_select(Message::SwitchJavaDownload)
            ),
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
                settings_row(
                    fl!("settings-clear-cache"),
                    button(text(fl!("clear"))).on_press(Message::ClearHttpCache)
                ),
                fl!("settings-clear-cache", "info")
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    pub fn view_appearance_page<'a>(
        &'a self,
        settings: &'a crate::Settings,
        selected_theme: &'a Theme,
        selected_mono_font: Font,
        fonts: &'a Option<combo_box::State<font::Family>>,
    ) -> impl Widget<Message> {
        column![
            section_title(fl!("settings-themes")),
            self.themers(selected_theme, ThemerMode::Default),
            row![
                section_title(fl!("settings-custom-themes")),
                button(icons::folder().view())
                    .on_press(Message::OpenThemesFolder)
                    .style(button::text)
            ]
            .align_y(Center)
            .spacing(PAIR_SPACING),
            self.themers(selected_theme, ThemerMode::Custom),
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
                        settings.appearance.icon,
                        pick_list::options![pick_list::deselect(fl!("nothing")), SillyIcon::ALL],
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
            )
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    fn themers<'a>(&'a self, selected_theme: &'a Theme, mode: ThemerMode) -> impl Widget<Message> {
        let themes = match mode {
            ThemerMode::Default => &self.themes,
            ThemerMode::Custom => &self.custom_themes,
        };

        let swatch = |color| {
            container(void())
                .width(16)
                .height(16)
                .style(move |_theme: &Theme| container::Style {
                    border: border::rounded(f32::MAX),
                    ..container::background(Background::Color(color))
                })
        };

        if themes.is_empty() {
            return text(fl!("settings-no-themes-found")).boxed();
        }

        pick_list(Some(selected_theme), themes, move |theme| {
            let seed = theme.seed();
            pick_list::Content::Element(
                row![
                    text(theme.to_string()),
                    right_center(
                        row([seed.primary, seed.success, seed.danger,]
                            .into_iter()
                            .map(swatch))
                        .spacing(ITEM_SPACING)
                    )
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center)
                .height(24)
                .boxed(),
            )
        })
        .on_select(Message::SwitchTheme)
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
            row![text(fl!("settings-about-made-with")), iced(16.0)].spacing(PAIR_SPACING),
            button(text(fl!("settings-about-open-logs-folder"))).on_press(Message::OpenLogFolder)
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

#[derive(PartialEq)]
enum ThemerMode {
    Default,
    Custom,
}
