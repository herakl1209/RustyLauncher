use crate::account::Account;
use crate::ferris::{FERRIS_THINK, themed_svg};
use crate::{App, Message, OfflinePopupMessage};
use crate::misc::utilities::{themed_container};
use iced::widget::{
    button, center, column, container, rich_text, row, scrollable, span, svg, text, tooltip,
};
use iced::{Alignment, Element, Fill, Font, font, never};

impl App<'_> {
    pub(crate) fn view_account_menu(&self) -> Element<'_, Message> {
        let base = row![
            self.view_account_menu_sidebar(),
            scrollable(self.view_accounts())
        ];

        if self.offline_popup.open {
            iced::widget::stack![base, center(self.view_offline_popup())].into()
        } else {
            base.into()
        }
    }

    pub(crate) fn create_account_row(&self, account: &Account) -> Element<'_, Message> {
        let palette = self.theme().palette();

        let head_widget: Element<Message> = if !account.skin.head.is_empty() {
            if let Some(handle) = self.base64_to_image_handle(&account.skin.head) {
                iced::widget::Image::new(handle).width(64).height(64).into()
            } else {
                svg::Svg::new(themed_svg(FERRIS_THINK, palette.primary, false))
                    .width(64)
                    .height(64)
                    .into()
            }
        } else {
            svg::Svg::new(themed_svg(FERRIS_THINK, palette.primary, false))
                .width(64)
                .height(64)
                .into()
        };

        let username = &account.username;
        let id = &account.id.to_string();
        let uuid = &account.uuid.to_string();

        let registered_at_real = self.convert_timestamp(&account.registered_at);

        let hint = tooltip(
            button("?").on_press(Message::Dummy),
            container(text(format!(
                "ID: {id}\nRegistered at: {registered_at_real}"
            )))
            .style(themed_container(0.9, true)),
            tooltip::Position::FollowCursor,
        );

        container(
            row![
                head_widget,
                rich_text![span(format!("{username} ({uuid})")).font(Font {
                    weight: font::Weight::Bold,
                    family: font::Family::Monospace,
                    ..Font::default()
                })]
                .on_link_click(never),
                hint
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .width(Fill),
        )
        .style(themed_container(0.8, true))
        .width(Fill)
        .into()
    }

    pub(crate) fn view_accounts(&self) -> Element<'_, Message> {
        let mut columnious = column![].spacing(20);

        for account in &self.account_store.accounts {
            columnious = columnious.push(self.create_account_row(&account))
        }

        columnious.into()
    }

    pub(crate) fn view_account_menu_sidebar(&self) -> Element<'_, Message> {
        let mut content = column![
            self.create_sidebar_button(
                "Add offline",
                Message::OfflinePopup(OfflinePopupMessage::Open)
            )
        ].spacing(8);

        match std::env::var("ELYBY_ENABLED") {
            Ok(val) => match val.as_str() {
                "TRUE" => content = content.push(self.create_sidebar_button("Add Ely.by account", Message::ElyByStart)),
                _ => {}
            },
            Err(_) => {}
        }

        content = content
            .push(self.spacer())
            .push(self.get_silly_icon());

        self.view_sidebar(
            content
            .into(),
        )
        .into()
    }
}
