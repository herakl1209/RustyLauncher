use crate::{
    App, DEFAULT_THEME, Message, SettingsMsg, SettingsPage, fl,
    handlers::settings::DeleteSomething,
    stylefns::{dialog, settings_row, settings_with_info, sidebar, sidebar_button},
    themes::SillyIcon,
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING,
        SECTION_HEADER_SIZE, TIGHT_SPACING,
    },
};
use i18n_embed::LanguageLoader;
use iced::{
    Center, Element, Fill, Theme, border, mouse,
    widget::{
        Grid, Row, button, column, combo_box, container, grid::Sizing, iced, right_center, row,
        rule, scrollable, space, text,
    },
};
use sweeten::{pick_list, toggler};

// this is purely for UI so it stays here

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locale {
    pub code: String,
    pub name: String,
}

impl std::fmt::Display for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.name.fmt(f)
    }
}

impl Locale {
    pub fn all() -> Vec<Locale> {
        crate::localize::LANGUAGE_LOADER
            .available_languages(&crate::localize::Localizations)
            .unwrap_or_default()
            .into_iter()
            .map(|lang| Locale {
                code: lang.to_string(),
                name: locale_display_name(&lang.to_string()).to_string(),
            })
            .collect()
    }
}

fn locale_display_name(code: &str) -> &str {
    match code {
        "en" => "English",
        "ru" => "Русский",
        _ => code,
    }
}

impl App {
    pub(crate) fn view_settings_menu(&self, page: &SettingsPage) -> Element<'_, Message> {
        let content = match page {
            SettingsPage::General => self.settings_general(),
            SettingsPage::Appearance => self.settings_appearance(),
            SettingsPage::About => self.settings_about(),
        }
        .map(Message::SettingsMsg);

        row![
            self.settings_sidebar(page),
            scrollable(content)
                .width(Fill)
                .height(Fill)
                .spacing(SCROLLABLE_SPACING)
        ]
        .padding(PAGE_PADDING)
        .spacing(PAGE_SPACING)
        .into()
    }

    fn settings_general(&self) -> Element<'_, SettingsMsg> {
        let current_locale = Locale::all()
            .into_iter()
            .find(|l| l.code == self.settings.locale);

        column![
            text(fl!("settings-general")).size(PAGE_TITLE_SIZE),
            settings_row(
                fl!("settings-language"),
                pick_list(current_locale, Locale::all(), Locale::to_string)
                    .on_select(|l| SettingsMsg::LocaleSwitch(l.code))
            ),
            text("Modrinth").size(SECTION_HEADER_SIZE),
            settings_with_info(
                toggler(!self.settings.no_link_dialog)
                    .on_toggle(|t| SettingsMsg::LinkDialogToggle(!t))
                    .interaction(mouse::Interaction::Pointer)
                    .label(fl!("settings-link-dialog")),
                fl!("settings-link-dialog", "info")
            ),
            settings_with_info(
                settings_row(
                    fl!("settings-clear-modrinth-cache"),
                    button(text(fl!("clear")))
                        .on_press(SettingsMsg::Delete(DeleteSomething::ModrinthCache))
                ),
                fl!("settings-clear-modrinth-cache", "info")
            ),
            rule::horizontal(1),
            text(fl!("settings-danger")).size(SECTION_HEADER_SIZE),
            settings_with_info(
                settings_row(
                    fl!("settings-reset"),
                    button(text(fl!("reset")).width(64).center())
                        .on_press(SettingsMsg::Delete(DeleteSomething::Settings))
                        .style(button::danger)
                ),
                fl!("settings-reset", "info")
            ),
            settings_with_info(
                settings_row(
                    fl!("settings-reset-accounts"),
                    button(text(fl!("delete")).width(64).center())
                        .on_press(SettingsMsg::Delete(DeleteSomething::AccountData))
                        .style(button::danger)
                ),
                fl!("settings-reset-accounts", "info")
            ),
        ]
        .spacing(PAGE_SPACING)
        .into()
    }

    fn settings_appearance(&self) -> Element<'_, SettingsMsg> {
        column![
            text(fl!("settings-appearance")).size(PAGE_TITLE_SIZE),
            row![
                text(fl!("settings-themes")).size(SECTION_HEADER_SIZE).width(Fill),
                button(text(fl!("settings-theme-import"))).on_press(SettingsMsg::ImportTheme)
            ]
            .align_y(Center),
            self.theming_buttons(),
            settings_with_info(
                settings_row(
                    fl!("settings-mascot"),
                    pick_list(
                        Some(self.settings.icon),
                        SillyIcon::ALL,
                        SillyIcon::to_string
                    )
                    .on_select(SettingsMsg::IconSwitch)
                ),
                fl!("settings-mascot", "info")
            ),
            text(fl!("settings-logging")).size(SECTION_HEADER_SIZE),
            match self.fonts.as_ref() {
                Some(families) => Element::from(
                    column![
                        combo_box(
                            families,
                            &fl!("settings-logging-picker"),
                            self.settings.logging_family(),
                            SettingsMsg::ChangeLoggingFont,
                        ),
                        text("00:00:00.000 main INFO Loading Minecraft 26.1.2 with Fabric Loader 0.19.3")
                            .font(self.monospace_font())
                    ]
                    .spacing(TIGHT_SPACING)
                ),
                None => text(fl!("loading")).into(),
            }
        ]
        .spacing(PAGE_SPACING)
        .into()
    }

    fn theming_buttons(&self) -> Element<'_, SettingsMsg> {
        let selected_theme = self.settings.resolve_theme(&self.themes, &DEFAULT_THEME);

        let theme_row = self.themes.iter().fold(
            Grid::new()
                .fluid(256)
                .height(Sizing::AspectRatio(256.0 / 64.0))
                .spacing(FORM_SPACING),
            |mut row, theme| {
                let swatch = |color| {
                    Element::from(container(space()).width(18).height(18).style(
                        move |_theme: &Theme| {
                            container::Style::default()
                                .background(color)
                                .border(border::rounded(16))
                        },
                    ))
                };

                let is_selected = *theme == selected_theme;

                let palette = *theme.palette();
                let theme_text = theme.to_string();
                let colors = [
                    palette.primary.base.color,
                    palette.success.base.color,
                    palette.danger.base.color,
                ];
                let seed = theme.seed();

                let stuff = button(
                    row![
                        text(theme_text)
                            .size(14.0)
                            .ellipsis(text::Ellipsis::Middle)
                            .width(Fill),
                        right_center(
                            Row::with_children(colors.into_iter().map(swatch))
                                .spacing(FORM_SPACING)
                        )
                    ]
                    .align_y(Center)
                    .spacing(PAGE_SPACING)
                    .padding([4, 8])
                    .width(Fill)
                    .height(Fill),
                )
                .style(move |_theme: &Theme, status: button::Status| {
                    let mut style = button::Style {
                        background: Some(palette.background.base.color.into()),
                        text_color: seed.text,
                        ..Default::default()
                    };

                    if is_selected {
                        style.border = border::color(palette.success.strong.color).width(3.0);
                        return style;
                    }

                    if matches!(status, button::Status::Hovered) {
                        style.border = border::color(palette.primary.base.color).width(2.0);
                    };

                    style
                })
                .on_press_with(|| SettingsMsg::ThemeSwitch(theme.clone()));

                row = row.push(stuff);
                row
            },
        );

        theme_row.into()
    }

    fn settings_about(&self) -> Element<'_, SettingsMsg> {
        let ver = env!("CARGO_PKG_VERSION");

        column![
            text!("RustyLauncher {ver}").size(PAGE_TITLE_SIZE),
            iced(32.0),
        ]
        .spacing(PAGE_SPACING)
        .into()
    }

    fn settings_sidebar(&self, page: &SettingsPage) -> Element<'_, Message> {
        sidebar(
            column![
                sidebar_button(
                    crate::icons::settings(),
                    fl!("settings-general"),
                    *page == SettingsPage::General
                )
                .on_press(Message::SettingsMsg(SettingsMsg::PageSwitch(
                    SettingsPage::General
                ))),
                sidebar_button(
                    crate::icons::customization(),
                    fl!("settings-appearance"),
                    *page == SettingsPage::Appearance
                )
                .on_press(Message::SettingsMsg(SettingsMsg::PageSwitch(
                    SettingsPage::Appearance
                ))),
                sidebar_button(
                    crate::icons::info(),
                    fl!("settings-about"),
                    *page == SettingsPage::About
                )
                .on_press(Message::SettingsMsg(SettingsMsg::PageSwitch(
                    SettingsPage::About
                ))),
                space::vertical(),
                self.get_silly_icon()
            ]
            .spacing(FORM_SPACING),
        )
    }

    pub(crate) fn view_modrinth_cache_clear_dialog<'a>(
        &'a self,
        base: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        dialog(
            self.modrinth_cache_clear_dialog,
            base,
            text(fl!("modrinth-cache-clear-dialog-text")),
        )
        .title(fl!("please-wait"))
        .width(300)
        .max_height(150)
        .into()
    }
}
