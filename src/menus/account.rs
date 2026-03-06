use crate::account::{Account, SKIN_LIST};
use crate::ferris::FERRIS_THINK;
use crate::utils::{themed_button, themed_container, tr};
use crate::{App, ElyMessage, Message, OfflinePopupMessage};
use iced::widget::{
    button, center, checkbox, column, container, rich_text, row, scrollable, span, stack, svg,
    text, text_input, tooltip,
};
use iced::{Alignment, Element, Fill, Font, font, never};
use iced_aw::helpers::card;
use rust_i18n::t;

impl App {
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

        let registered_at_real = self.convert_timestamp(&account.registered_at);

        let hint = tooltip(
            button("?").on_press(Message::Dummy),
            container(text(t!(
                "account_menu.tooltip",
                id = id,
                registered_at = registered_at_real
            )))
            .style(themed_container(true, 4.0)),
            tooltip::Position::FollowCursor,
        );

        container(
            row![
                head_widget,
                rich_text![span(format!("{username}")).font(Font {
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
            t!("account_menu.add_offline"),
            crate::icons::plus(),
            Message::OfflinePopup(OfflinePopupMessage::Open)
        )]
        .spacing(8);

        match env!("ELYBY_ENABLED") {
            "TRUE" => {
                content = content.push(self.create_sidebar_button(
                    t!("account_menu.add_ely"),
                    crate::icons::plus(),
                    Message::Ely(ElyMessage::CodeStart),
                ))
            }
            _ => {}
        }

        match env!("MSA_ENABLED") {
            "TRUE" => {
                content = content.push(self.create_sidebar_button(
                    t!("account_menu.add_msa"),
                    crate::icons::plus(),
                    Message::Dummy,
                ))
            }
            _ => {}
        }

        content = content.push(self.spacer()).push(self.get_silly_icon());

        self.view_sidebar(content.into()).into()
    }

    pub(crate) fn view_ely_card(&self) -> Element<'_, Message> {
        card(
            tr("account_menu.manager"),
            column![
                rich_text![
                    span(t!(
                        "account_menu.oauth_text",
                        code = self.ely_popup.user_code
                    ))
                    .link("https://account.ely.by/code")
                ]
                .on_link_click(|link| Message::LinkClicked(link)),
                row![
                    button(crate::icons::clipboard())
                        .on_press(Message::ClipboardCopy(self.ely_popup.user_code.clone()))
                        .style(themed_button(false, 6.0))
                        .height(30),
                    button(tr("misc.cancel"))
                        .on_press(Message::Ely(ElyMessage::CancelPopup))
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

    fn view_offline_popup(&self) -> Element<'_, Message> {
        let skin = self.offline_popup.skin.to_string();

        let skin_buttons = row(SKIN_LIST
            .iter()
            .map(|name| {
                button(*name)
                    .on_press(Message::OfflinePopup(OfflinePopupMessage::Skin(
                        name.to_string(),
                    )))
                    .into()
            })
            .collect::<Vec<Element<Message>>>())
        .spacing(3);

        card(
            text(t!("offline_account_popup.title")),
            column![
                row![
                    text(t!("offline_account_popup.username")),
                    text_input(
                        &*t!("offline_account_popup.username_input"),
                        &self.offline_popup.username
                    )
                    .on_input(|s| Message::OfflinePopup(OfflinePopupMessage::Username(s)))
                ]
                .spacing(10),
                text(t!("offline_account_popup.skin", skin = skin)),
                skin_buttons,
                row![
                    text("Slim"),
                    checkbox(self.offline_popup.slim)
                        .on_toggle(|s| Message::OfflinePopup(OfflinePopupMessage::Slim(s)))
                ]
                .spacing(5),
                row![
                    button("OK").on_press(Message::OfflinePopup(OfflinePopupMessage::Close(true))),
                    button(tr("misc.cancel"))
                        .on_press(Message::OfflinePopup(OfflinePopupMessage::Close(false))),
                    text(&self.offline_popup.message)
                ]
                .spacing(5)
            ]
            .spacing(10),
        )
        .width(550)
        .into()
    }
}
