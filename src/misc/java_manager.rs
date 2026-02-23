use crate::{App, Message};
use crate::misc::utilities::themed_container;
use crate::jarva::{JavaInstall};
use iced::{Element, Fill};
use iced::widget::{tooltip, button, column, text, container, center_x};
use iced_aw::helpers::card;

#[derive(Default)]
pub struct JavaManager {
    pub open: bool,
    pub chosen_java: Option<JavaInstall>
}

impl App<'_> {
    pub(crate) fn view_java_manager(&self) -> Element<'_, Message> {
        let mut java_column = column![].spacing(8);

        for (_, install) in self.cached_javas.iter().rev() {
            let (vendor, version, major) = (&install.vendor, &install.version, &install.major);

            let button_text = format!("Java {major}");
            let tooltip_text = format!("Version: {version}\nVendor: {vendor}");

            let jarva_button: Element<'_, Message> = center_x(tooltip(
                self.create_sidebar_button(&button_text, Message::Dummy),
                container(text(tooltip_text))
                .style(themed_container(0.9, true)),
                tooltip::Position::FollowCursor
            ))
            .into();

            java_column = java_column.push(jarva_button);
        };

        java_column = java_column.push(
            button("Close").on_press(Message::JavaPopupOpen)
        );

        card(
            text("Java manager"),
            java_column,
        )
        .foot("current java: no idea ngl, brotato.")
        .width(200)
        .into()
    }
}