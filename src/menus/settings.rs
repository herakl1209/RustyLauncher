use crate::ferris::SillyIcon;
use crate::icons::{COFFEE, INFO, PALETTE};
use crate::utils::{page_title, sub_title, sub_title_sized};
use crate::{App, JavaRam, Message, RELEASE_NAME, SettingsPage};
use iced::widget::{
    button, center, checkbox, column, pick_list, rich_text, row, scrollable, slider, span, stack,
};
use iced::{Element, Fill, Font, Theme, font, never};

impl App<'_> {
    pub(crate) fn view_mod_menu(&self, page: SettingsPage) -> Element<'_, Message> {
        // sidebar

        let el = match page {
            SettingsPage::Theming => self.view_mod_menu_theming(),
            SettingsPage::Java => self.view_mod_menu_java(),
            SettingsPage::About => self.view_about(),
        };
        row!(self.view_mod_menu_sidebar(), el).height(Fill).into()
    }

    pub(crate) fn view_mod_menu_theming(&self) -> Element<'_, Message> {
        scrollable(
            column![
                // START
                page_title("Settings"),
                sub_title_sized("Themes", 18.0),
                // THEMER
                pick_list(
                    Theme::ALL,
                    Some(self.real_settings.resolve_theme()),
                    Message::ThemeSwitch
                )
                .placeholder("Select your favourite theme..."),
                // I'm feeling Rust(y)
                sub_title_sized("Rustacean", 18.0),
                pick_list(
                    SillyIcon::all(),
                    Some(self.real_settings.theming.icon),
                    Message::IconSwitch
                )
                .placeholder("Select your favourite Rustacean...")
            ]
            .padding(20)
            .spacing(10),
        )
        .into()
    }

    fn view_mod_menu_java(&self) -> Element<'_, Message> {
        let min = self.real_settings.java.min_mb;
        let max = self.real_settings.java.max_mb;

        let (limits, step) = match self.real_settings.java.advanced {
            true => (256..=65536, 256u32),
            false => (512..=16384, 512u32),
        };

        let content = scrollable(
            column![
                page_title("Java"),
                sub_title_sized("RAM limits", 18.0),
                column![
                    sub_title(format!("Min RAM: {} MB", min)),
                    slider(limits.clone(), min, |v| Message::JavaMemChange(
                        v,
                        JavaRam::Min
                    ))
                    .step(step),
                ]
                .padding(8)
                .spacing(4),
                column![
                    sub_title(format!("Max RAM: {} MB", max)),
                    slider(limits, max, |v| Message::JavaMemChange(v, JavaRam::Max)).step(step),
                ]
                .padding(8)
                .spacing(4),
                row![
                    sub_title("Advanced"),
                    checkbox(self.real_settings.java.advanced).on_toggle(|_| Message::JavaFix)
                ]
                .padding(8)
                .spacing(4),
                button("Choose JVM").on_press(Message::JavaPopupOpen)
            ]
            .padding(20)
            .spacing(10),
        );

        let mut stacked = stack![content].height(Fill);

        if self.java_popup.open {
            stacked = stacked.push(center(self.view_java_manager()));
        }

        stacked.into()
    }

    fn view_about(&self) -> Element<'_, Message> {
        // just a little about page for the launcher :)
        let version = env!("CARGO_PKG_VERSION");

        column![
            page_title("RustyLauncher"),
            sub_title_sized("Made with love in Rust using the Iced toolkit!", 18.0),
            rich_text![
                span("Version: "),
                span(version.to_string()).font(Font {
                    family: font::Family::Monospace,
                    ..Font::default()
                }),
                span(format!(" {RELEASE_NAME}"))
            ]
            .on_link_click(never)
            .size(16),
            rich_text![
                span("Hosted on codeberg.org").link("https://codeberg.org/herakl/RustyLauncher/")
            ]
            .on_link_click(|url| Message::LinkClicked(url))
            .size(16),
        ]
        .spacing(8)
        .padding(10)
        .into()
    }

    fn view_mod_menu_sidebar(&self) -> Element<'_, Message> {
        // this sidebar will essentially just be a navigation row for the settings, including theming, jvm, etc

        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    "Theming",
                    PALETTE,
                    Message::SettingsPageSwitch(SettingsPage::Theming)
                ),
                self.create_sidebar_button(
                    "Java",
                    COFFEE,
                    Message::SettingsPageSwitch(SettingsPage::Java)
                ),
                self.create_sidebar_button(
                    "About",
                    INFO,
                    Message::SettingsPageSwitch(SettingsPage::About)
                ),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }
}
