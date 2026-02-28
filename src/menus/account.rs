use crate::account::Account;
use crate::ferris::FERRIS_THINK;
use crate::icons::{CLIPBOARD, PLUS};
use crate::utils::{themed_button, themed_container};
use crate::{App, ElyMessage, ElyPopupMessage, Message, OfflinePopupMessage};
use iced::widget::{
    button, center, column, container, rich_text, row, scrollable, span, stack, svg, text, tooltip,
};
use iced::{Alignment, Element, Fill, Font, font, never};
use iced_aw::helpers::card;

impl App<'_> {
    pub(crate) fn view_account_menu(&self) -> Element<'_, Message> {
        let base = row![
            self.view_account_menu_sidebar(),
            scrollable(self.view_accounts())
        ]
        .width(Fill)
        .height(Fill);

        if self.offline_popup.open {
            stack![base, center(self.view_offline_popup())].into()
        } else if self.ely_popup.open {
            stack![base, center(self.view_ely_card())].into()
        } else {
            base.into()
        }
    }

    pub(crate) fn create_account_row(&self, account: &Account) -> Element<'_, Message> {
        let head_widget: Element<Message> = if !account.skin.head.is_empty() {
            if let Some(handle) = self.base64_to_image_handle(&account.skin.head) {
                iced::widget::Image::new(handle).width(64).height(64).into()
            } else {
                svg::Svg::new(self.theme_svg(FERRIS_THINK))
                    .width(64)
                    .height(64)
                    .into()
            }
        } else {
            svg::Svg::new(self.theme_svg(FERRIS_THINK))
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
            .style(themed_container(true, 4.0)),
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
        .style(themed_container(true, 0.0))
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
        let mut content = column![self.create_sidebar_button(
            "Add offline",
            PLUS,
            Message::OfflinePopup(OfflinePopupMessage::Open)
        )]
        .spacing(8);

        match env!("ELYBY_ENABLED") {
            "TRUE" => {
                content = content.push(self.create_sidebar_button(
                    "Add Ely.by account",
                    PLUS,
                    Message::Ely(ElyMessage::CodeStart),
                ))
            }
            _ => {}
        }

        content = content.push(self.spacer()).push(self.get_silly_icon());

        self.view_sidebar(content.into()).into()
    }

    pub(crate) fn view_ely_card(&self) -> Element<'_, Message> {
        card(
            text("Account manager"),
            column![
                rich_text![
                    span(format!(
                        "Click this to open the authorization link, then put in the code: {}",
                        self.ely_popup.user_code
                    ))
                    .link("https://account.ely.by/code")
                ]
                .on_link_click(|link| Message::LinkClicked(link)),
                row![
                    button(
                        svg::Svg::new(self.theme_svg(CLIPBOARD))
                            .width(16)
                            .height(16)
                    )
                    .on_press(Message::ClipboardCopy(self.ely_popup.user_code.clone()))
                    .style(themed_button(false, 6.0))
                    .height(30),
                    button("Cancel")
                        .on_press(Message::ElyPopup(ElyPopupMessage::Cancel))
                        .style(themed_button(false, 6.0))
                        .height(30)
                ]
                .spacing(5)
            ]
            .spacing(10),
        )
        .width(400)
        .into()
    }
}
