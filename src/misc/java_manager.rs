use crate::jarva::JavaInstall;
use crate::utils::{themed_container, tr};
use crate::{App, Message};
use iced::Element;
use iced::Length::Fill;
use iced::widget::{button, center_x, column, container, text, tooltip};
use iced_aw::helpers::card;
use rust_i18n::t;

#[derive(Default)]
pub struct JavaManager {
    pub open: bool,
    pub chosen_java: Option<JavaInstall>,
}

impl App {
    pub(crate) fn view_java_manager(&self) -> Element<'_, Message> {
        let mut java_column = column![].spacing(8);

        for (_, install) in self.cached_javas.iter().rev() {
            let (vendor, version, major) = (
                install.vendor.clone(),
                install.version.clone(),
                install.major.clone(),
            );

            let button_text = t!("java_manager.java", major = major);
            let tooltip_text = t!(
                "java_manager.java_tooltip",
                vendor = vendor,
                version = version
            );

            let jarva_button: Element<'_, Message> = center_x(tooltip(
                button(text(button_text.to_string()))
                    .on_press(Message::Dummy)
                    .width(Fill),
                container(text(tooltip_text)).style(themed_container(true, 4.0)),
                tooltip::Position::FollowCursor,
            ))
            .into();

            java_column = java_column.push(jarva_button);
        }

        java_column = java_column.push(button(tr("misc.close")).on_press(Message::JavaPopupOpen));

        card(tr("java_manager.title"), java_column)
            .foot("current java: no idea ngl, brotato.")
            .width(200)
            .into()
    }
}
