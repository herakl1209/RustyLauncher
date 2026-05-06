use crate::themes::SillyIcon;
use crate::utils::{
    FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SECTION_HEADER_SIZE, TIGHT_SPACING,
};
use crate::{
    App, Message, fl,
    handlers::settings::{DeleteSomething, SettingsMsg, SettingsPage},
};
use i18n_embed::LanguageLoader;
use iced::Alignment::Center;
use iced::Length::FillPortion;
use iced::widget::grid::Sizing;
use iced::widget::space::vertical;
use iced::widget::{Grid, right_center};
use iced::widget::{
    button, column, combo_box, container, iced, pick_list, rich_text, row, scrollable, space, span,
    text,
};
use iced::{Element, Fill, Font, Theme, border, font};

// this is purely for UI so it stays here

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locale {
    pub code: String,
    pub name: String,
}

impl std::fmt::Display for Locale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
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
    pub(crate) fn view_mod_menu(&self, page: &SettingsPage) -> Element<'_, Message> {
        // sidebar

        let el = match page {
            SettingsPage::Theming => self.view_mod_menu_theming().map(Message::SettingMsg),
            SettingsPage::About => self.view_about(),
        };
        row![
            self.view_mod_menu_sidebar(),
            scrollable(el).width(Fill).height(Fill)
        ]
        .height(Fill)
        .width(Fill)
        .into()
    }

    pub(crate) fn view_theming_buttons(&self) -> Element<'_, SettingsMsg> {
        let selected_theme = self.settings.resolve_theme(
            &self.themes,
            self.system_theme.as_ref().unwrap_or(&Theme::Light),
        );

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
                            .width(FillPortion(1)),
                        right_center(colors.into_iter().fold(
                            row![].spacing(FORM_SPACING),
                            |mut row, color| {
                                row = row.push(swatch(color));
                                row
                            }
                        ),)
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

    pub(crate) fn view_mod_menu_theming(&self) -> Element<'_, SettingsMsg> {
        let current_locale = Locale::all()
            .into_iter()
            .find(|l| l.code == self.settings.locale);

        column![
            // START
            row![
                text(fl!("settings-themes")).size(SECTION_HEADER_SIZE),
                button(text(fl!("settings-theme-import"))).on_press(SettingsMsg::ImportTheme)
            ]
            .align_y(Center)
            .spacing(FORM_SPACING),
            // THEMER
            self.view_theming_buttons(),
            text(fl!("settings-mascot")).size(SECTION_HEADER_SIZE),
            pick_list(Some(self.settings.theming.icon), SillyIcon::all(), |i| {
                i.to_string()
            })
            .on_select(|i| SettingsMsg::IconSwitch(i))
            .placeholder(fl!("settings-mascot-picker")),
            // Locale
            text(fl!("settings-language")).size(SECTION_HEADER_SIZE),
            pick_list(current_locale, Locale::all(), |l| l.to_string())
                .on_select(|l: Locale| SettingsMsg::LocaleSwitch(l.code)),
            text(fl!("settings-logging")).size(SECTION_HEADER_SIZE),
            match self.fonts.as_ref() {
                Some(f) => Element::from(combo_box(
                    f,
                    &fl!("settings-logging-picker"),
                    self.settings.logging_family(),
                    |fam| { SettingsMsg::ChangeLoggingFont(fam) }
                )),
                None => text(fl!("loading")).into(),
            },
            // Danger zone
            text(fl!("settings-danger")).size(SECTION_HEADER_SIZE),
            // wrap this in a container so its more visible
            container(
                column![
                    button(text(fl!("settings-reset")))
                        .style(button::danger)
                        .on_press(SettingsMsg::DeleteThings(DeleteSomething::SettingsRequest))
                        .width(250),
                    button(text(fl!("settings-reset-accounts")))
                        .style(button::danger)
                        .on_press(SettingsMsg::DeleteThings(
                            DeleteSomething::AccountDataRequest
                        ))
                        .width(250),
                ]
                .spacing(FORM_SPACING)
                .padding(PAGE_PADDING)
            )
            .style(container::bordered_box),
        ]
        .padding(PAGE_PADDING)
        .spacing(PAGE_SPACING)
        .into()
    }

    fn view_about(&self) -> Element<'_, Message> {
        let ver = env!("CARGO_PKG_VERSION");

        column![
            text!("RustyLauncher {ver}").size(PAGE_TITLE_SIZE),
            iced(32.0),
            rich_text![
                span(fl!("settings-about-git")).link("https://codeberg.org/herakl/RustyLauncher")
            ]
            .on_link_click(Message::OpenLink),
            button(text(fl!("settings-about-logs")))
                .on_press(Message::OpenPath(self.data_path.join("rusty_logs"))),
            space().height(3000),
            text(fl!("watermelon")).font(Font::MONOSPACE).size(8.0)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    fn view_mod_menu_sidebar(&self) -> Element<'_, Message> {
        // this sidebar will essentially just be a navigation row for the settings, including theming, jvm, etc

        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    fl!("settings-general"),
                    crate::icons::settings(),
                    Message::SettingMsg(SettingsMsg::PageSwitch(SettingsPage::Theming))
                ),
                self.create_sidebar_button(
                    fl!("settings-about"),
                    crate::icons::info(),
                    Message::SettingMsg(SettingsMsg::PageSwitch(SettingsPage::About))
                ),
                vertical(),
                self.get_silly_icon()
            ]
            .spacing(FORM_SPACING)
            .into(),
        )
    }
}
