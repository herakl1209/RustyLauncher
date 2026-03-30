use crate::accounts::base::{Account, AccountType, OAuthType};
use crate::utils::tr;
use crate::{App, Message, OAuthMessage, OfflinePopupMessage};
use iced::Alignment::Center;
use iced::Length::Shrink;
use iced::widget::{
    button, center, column, container, mouse_area, qr_code, responsive, rich_text, row, rule,
    scrollable, span, svg, text, text_input, tooltip,
};
use iced::{Alignment, Element, Fill, mouse};
use iced_aw::Spinner;
use iced_dialog::dialog;
use rust_i18n::t;

pub const ELY_ICON: &[u8] = include_bytes!("../../assets/ely.svg");
pub const MOJANG_ICON: &[u8] = include_bytes!("../../assets/mojang_dont_strike_pls.svg");

impl App {
    pub(crate) fn view_account_base(&self) -> Element<'_, Message> {
        if self.pending_refreshes > 0 {
            return center(
                column![
                    Spinner::new().width(64).height(64).circle_radius(15.0),
                    tr("account_menu.updating_accounts").size(32)
                ]
                .align_x(Center)
                .spacing(5),
            )
            .width(Fill)
            .height(Fill)
            .into();
        }

        row![
            self.view_account_menu_sidebar(),
            scrollable(self.view_accounts())
        ]
        .width(Fill)
        .height(Fill)
        .into()
    }

    pub(crate) fn view_account_menu(&self) -> Element<'_, Message> {
        // Return early if offline popup is open...
        if self.offline_popup.open {
            return responsive(|size| {
                return dialog(true, self.view_account_base(), self.view_offline_popup())
                    .title(t!("account_menu.manager"))
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.6)
                    .max_height(size.height * 0.4)
                    .into();
            })
            .into();
        }

        dialog(
            self.oauth_popup.open,
            self.view_account_base(),
            self.view_oauth_card(),
        )
        .title(t!("account_menu.manager"))
        .on_press(Message::Dummy)
        .max_width(350) // Honestly? This doesn't need responsive...
        .max_height(450)
        .into()
    }

    pub(crate) fn create_account_row(&self, account: &Account) -> Element<'_, Message> {
        let head_widget: Element<Message> = if !account.skin.head.is_empty() {
            if let Some(handle) = self.base64_to_image_handle(&account.skin.head) {
                iced::widget::Image::new(handle).width(64).height(64).into()
            } else {
                self.get_thinking_icon()
            }
        } else {
            self.get_thinking_icon()
        };

        let username = &account.name;
        let uuid = account.uuid.clone();

        let hint = tooltip(
            button("?").on_press(Message::Dummy),
            container(text(format!("UUID: {uuid}"))).style(container::bordered_box),
            tooltip::Position::FollowCursor,
        );

        let icon: Element<'_, Message> = match account.kind {
            AccountType::Ely => svg::Svg::new(svg::Handle::from_memory(ELY_ICON))
                .width(24)
                .height(24)
                .into(),
            AccountType::MSA => svg::Svg::new(svg::Handle::from_memory(MOJANG_ICON))
                .width(24)
                .height(24)
                .into(),
            AccountType::Offline => crate::icons::offline().size(24.0).into(),
        };

        let selected = self.hovered_account.as_ref().is_some_and(|u| *u == uuid);
        let is_active = self.account_store.active_account.as_deref() == Some(uuid.as_str());

        mouse_area(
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
            .style(if is_active {
                container::rounded_box
            } else if selected {
                container::secondary
            } else {
                container::transparent
            })
            .width(Fill),
        )
        .on_enter(Message::HoverAccount(Some(uuid)))
        .on_exit(Message::HoverAccount(None))
        .on_press(Message::SelectAccount)
        .interaction(if is_active {
            mouse::Interaction::None
        } else {
            mouse::Interaction::Pointer
        })
        .into()
    }

    pub(crate) fn view_accounts(&self) -> Element<'_, Message> {
        let mut columnious = column![].spacing(8).padding(10);

        for (i, account) in self.account_store.accounts.iter().enumerate() {
            if i > 0 {
                columnious = columnious.push(rule::horizontal(3));
            }
            columnious = columnious.push(self.create_account_row(account))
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

        match env!("MSA_ENABLED") {
            "TRUE" => {
                content = content.push(Element::from(self.create_sidebar_button(
                    t!("account_menu.add_msa"),
                    crate::icons::plus(),
                    Message::OAuth(OAuthMessage::CodeStart(OAuthType::MSA)),
                )))
            }
            _ => {}
        }

        match env!("ELYBY_ENABLED") {
            "TRUE" => {
                content = content.push(Element::from(self.create_sidebar_button(
                    t!("account_menu.add_ely"),
                    crate::icons::plus(),
                    Message::OAuth(OAuthMessage::CodeStart(OAuthType::Ely)),
                )))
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

        let qr_element: Element<'_, Message> = if let Some(qr_data) = &self.oauth_popup.qr_code {
            qr_code(&qr_data).cell_size(8).into()
        } else {
            tr("account_menu.loading_qr").into()
        };

        column![
            qr_element,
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
                    .on_press(Message::ClipboardCopy(self.oauth_popup.user_code.clone())),
                iced_dialog::button(t!("misc.cancel"), Message::OAuth(OAuthMessage::CancelPopup))
                    .width(Shrink)
            ]
        ]
        .spacing(10)
        .into()
    }

    fn view_offline_popup(&self) -> Element<'_, Message> {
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
                iced_dialog::button(
                    t!("misc.create"),
                    Message::OfflinePopup(OfflinePopupMessage::Close(true))
                ),
                iced_dialog::button(
                    t!("misc.cancel"),
                    Message::OfflinePopup(OfflinePopupMessage::Close(false))
                ),
            ]
            .spacing(5),
            text(&self.offline_popup.message)
        ]
        .spacing(10)
        .into()
    }
}
