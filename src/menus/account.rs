use crate::accounts::base::{Account, AccountType, OAuthType};
use crate::ferris::FERRIS_THINK;
use crate::utils::{themed_button, themed_container, tr};
use crate::{App, Message, OAuthMessage, OfflinePopupMessage};
use iced::Alignment::Center;
use iced::widget::{
    Container, button, center, column, container, rich_text, row, scrollable, span, stack, svg,
    text, text_input, tooltip,
};
use iced::{Alignment, Element, Fill};
use iced_aw::Spinner;
use iced_aw::helpers::card;
use rust_i18n::t;

pub const ELY_ICON: &[u8] = include_bytes!("../../assets/ely.png");
pub const MOJANG_ICON: &[u8] = include_bytes!("../../assets/mojang_dont_strike_pls.svg");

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
        } else if self.oauth_popup.open {
            stack![base, center(self.view_oauth_card())].into()
        } else if self.pending_refreshes > 0 {
            let updater_base: Container<'_, Message> = container(
                center(
                    column![
                        Spinner::new().width(100).height(100).circle_radius(10.0),
                        tr("account_menu.updating_accounts").size(32)
                    ]
                    .align_x(Center)
                    .spacing(5),
                )
                .width(Fill)
                .height(Fill),
            )
            .width(Fill)
            .height(Fill);

            updater_base.into()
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

        let username = &account.name;
        let uuid = &account.uuid;

        let hint = tooltip(
            button("?").on_press(Message::Dummy),
            container(text(format!("UUID: {uuid}"))).style(themed_container(true, 4.0)),
            tooltip::Position::FollowCursor,
        );

        let icon: Element<'_, Message> = match account.kind {
            AccountType::Ely => {
                iced::widget::Image::new(iced::widget::image::Handle::from_bytes(ELY_ICON))
                    .width(24)
                    .height(24)
                    .into()
            }
            AccountType::MSA => svg::Svg::new(svg::Handle::from_memory(MOJANG_ICON))
                .width(24)
                .height(24)
                .into(),
            AccountType::Offline => crate::icons::offline().size(24.0).into(),
        };

        container(
            row![
                head_widget,
                row![text(username.clone()), icon].spacing(4),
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
                    Message::OAuth(OAuthMessage::CodeStart(OAuthType::Ely)),
                ))
            }
            _ => {}
        }

        match env!("MSA_ENABLED") {
            "TRUE" => {
                content = content.push(self.create_sidebar_button(
                    t!("account_menu.add_msa"),
                    crate::icons::plus(),
                    Message::OAuth(OAuthMessage::CodeStart(OAuthType::MSA)),
                ))
            }
            _ => {}
        }

        content = content.push(self.spacer()).push(self.get_silly_icon());

        self.view_sidebar(content.into()).into()
    }

    pub(crate) fn view_oauth_card(&self) -> Element<'_, Message> {
        let link_url = match self.oauth_popup.provider {
            OAuthType::Ely => "https://account.ely.by/code",
            OAuthType::MSA => "https://www.microsoft.com/link",
        };

        card(
            tr("account_menu.manager"),
            column![
                rich_text![
                    span(t!(
                        "account_menu.oauth_text",
                        code = self.oauth_popup.user_code
                    ))
                    .link(link_url)
                ]
                .on_link_click(|link| Message::LinkClicked(link)),
                row![
                    button(crate::icons::clipboard())
                        .on_press(Message::ClipboardCopy(self.oauth_popup.user_code.clone()))
                        .style(themed_button(false, 6.0))
                        .height(30),
                    button(tr("misc.cancel"))
                        .on_press(Message::OAuth(OAuthMessage::CancelPopup))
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
