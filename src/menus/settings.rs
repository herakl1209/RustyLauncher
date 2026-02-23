use crate::{App, Message, SettingsPage, JavaRam};
use crate::ferris::{SillyIcon};
use iced::widget::{row, rich_text, span, column, scrollable, pick_list, text, slider, checkbox, stack,
    button, center
};
use iced::{Element, font, Font, Fill, never, Theme};

impl App<'_> {
    pub(crate) fn view_mod_menu(&self, page: SettingsPage) -> Element<'_, Message> {
        // sidebar

        let el = match page {
            SettingsPage::Theming => self.view_mod_menu_theming(),
            SettingsPage::Java => self.view_mod_menu_java(),
        };
        row!(self.view_mod_menu_sidebar(), el).height(Fill).into()
    }

    pub(crate) fn view_mod_menu_theming(&self) -> Element<'_, Message> {
        scrollable(
            column![
                // START
                rich_text![span("SETTINGS").font(Font {
                    weight: font::Weight::Black,
                    ..Font::default()
                }),]
                .on_link_click(never)
                .size(30),
                rich_text![span("Theming").font(Font {
                    weight: font::Weight::Semibold,
                    ..Font::default()
                })]
                .on_link_click(never),
                // THEMER
                pick_list(
                    Theme::ALL,
                    Some(self.real_settings.resolve_theme()),
                    Message::ThemeSwitch
                )
                .placeholder("Select your favourite theme..."),
                // I'm feeling Rust(y)
                rich_text![span("Rustacean").font(Font {
                    weight: font::Weight::Semibold,
                    ..Font::default()
                })]
                .on_link_click(never),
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
                rich_text![span("JAVA").font(Font {
                    weight: font::Weight::Black,
                    ..Font::default()
                })]
                .on_link_click(never)
                .size(30),
                rich_text![span("Allocated RAM").font(Font {
                    weight: font::Weight::Semibold,
                    ..Font::default()
                })]
                .on_link_click(never),
                column![
                    text(format!("Min RAM: {} MB", min)),
                    slider(limits.clone(), min, |v| Message::JavaMemChange(
                        v,
                        JavaRam::Min
                    ))
                    .step(step),
                ]
                .padding(8)
                .spacing(4),
                column![
                    text(format!("Max RAM: {} MB", max)),
                    slider(limits, max, |v| Message::JavaMemChange(v, JavaRam::Max)).step(step),
                ]
                .padding(8)
                .spacing(4),
                row![
                    text("Advanced"),
                    checkbox(self.real_settings.java.advanced)
                        .on_toggle(|_| Message::JavaFix)
                ]
                .padding(8)
                .spacing(4),
                button("Choose JVM").on_press(Message::JavaPopupOpen)
            ]
            .padding(20)
            .spacing(10),
        );
        
        let mut stacked = stack![
            content
        ]
        .height(Fill);

        if self.java_popup.open {
            stacked=stacked.push(center(self.view_java_manager()));
        }

        stacked.into()
    }

    fn view_mod_menu_sidebar(&self) -> Element<'_, Message> {
        // this sidebar will essentially just be a navigation row for the settings, including theming, jvm, etc

        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    "Theming",
                    Message::SettingsPageSwitch(SettingsPage::Theming)
                ),
                self.create_sidebar_button("Java", Message::SettingsPageSwitch(SettingsPage::Java)),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }
}