use crate::icons::PLUS;
use crate::{App, Message};
use iced::widget::{center, column, container, rich_text, row, scrollable, span};
use iced::{Element, Fill, Font, font, never};

impl App<'_> {
    pub(crate) fn view_instance_menu_sidebar(&self) -> Element<'_, Message> {
        // sidebar
        self.view_sidebar(
            column![
                self.create_sidebar_button("Add profile", PLUS, None),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }

    pub(crate) fn view_instance_menu(&self) -> Element<'_, Message> {
        row![
            // sidebar
            self.view_instance_menu_sidebar(),
            // content
            scrollable(container(center(
                rich_text![
                    span("You have no profiles quite yet... Click add profile to add one!").font(
                        Font {
                            weight: font::Weight::ExtraBold,
                            ..Font::default()
                        }
                    )
                ]
                .on_link_click(never)
                .size(30)
            )))
            .width(Fill)
            .height(Fill)
        ]
        .height(Fill)
        .into()
    }
}
