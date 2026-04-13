use std::sync::LazyLock;

use crate::accounts::base::{Account, AccountType, OAuthType};
use crate::types::OpenThis;
use crate::utils::tr;
use crate::widgets::Circular;
use crate::{App, Message, OAuthMessage, OfflinePopupMessage};
use iced::Alignment::Center;
use iced::Length::Shrink;
use iced::widget::{
    button, center, column, container, mouse_area, responsive, rich_text, row, rule, scrollable,
    span, svg, text, text_input, tooltip,
};
use iced::{Alignment, Element, Fill, mouse};
use iced_dialog::dialog;
use rust_i18n::t;

pub const ELY_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/ely.svg")));

pub const MSA_HANDLE: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(include_bytes!("../../assets/mojang_dont_strike_pls.svg"))
});

impl App {
    pub(crate) fn view_account_base(&self) -> Element<'_, Message> {
        if self.pending_refreshes > 0 {
            return center(
                column![
                    Circular::new().size(64.0).bar_height(4.0),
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
                dialog(true, self.view_account_base(), self.view_offline_popup())
                    .title(t!("account_menu.manager"))
                    .on_press(Message::Dummy)
                    .max_width(size.width * 0.6)
                    .max_height(size.height * 0.4)
                    .into()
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
            AccountType::Ely => svg::Svg::new(ELY_HANDLE.clone())
                .width(24)
                .height(24)
                .into(),
            AccountType::Msa => svg::Svg::new(MSA_HANDLE.clone())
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
            t!("account_menu.add", kind = "offline"),
            crate::icons::plus(),
            Message::OfflinePopup(OfflinePopupMessage::Open)
        )]
        .spacing(8);

        if env!("MSA_ENABLED") == "TRUE" {
            content = content.push(Element::from(self.create_sidebar_button(
                t!("account_menu.add", kind = "Microsoft"),
                crate::icons::plus(),
                Message::OAuth(OAuthMessage::CodeStart(OAuthType::Msa)),
            )))
        }

        if env!("ELYBY_ENABLED") == "TRUE" {
            content = content.push(Element::from(self.create_sidebar_button(
                t!("account_menu.add", kind = "Ely.by"),
                crate::icons::plus(),
                Message::OAuth(OAuthMessage::CodeStart(OAuthType::Ely)),
            )))
        }

        content = content.push(self.spacer()).push(self.get_silly_icon());

        self.view_sidebar(content.into())
    }

    pub(crate) fn view_oauth_card(&self) -> Element<'_, Message> {
        let link_url = match self.oauth_popup.provider {
            OAuthType::Ely => "https://account.ely.by/code",
            OAuthType::Msa => "https://www.microsoft.com/link",
        };

        column![
            rich_text![
                span(t!(
                    "account_menu.oauth_text",
                    code = self.oauth_popup.user_code
                ))
                .link(link_url)
            ]
            .on_link_click(|l| Message::OpenThat(OpenThis::Link(l))),
            row![
                button(crate::icons::clipboard())
                    .on_press(Message::ClipboardCopy(self.oauth_popup.user_code.clone()))
                    .height(32),
                iced_dialog::button(t!("misc.cancel"), Message::OAuth(OAuthMessage::CancelPopup))
                    .width(Shrink)
            ]
            .spacing(4)
        ]
        .spacing(10)
        .into()
    }

    fn view_offline_popup(&self) -> Element<'_, Message> {
        column![
            row![
                text(t!("offline_account_popup.username")),
                text_input(
                    &t!("offline_account_popup.username_input"),
                    &self.offline_popup.username
                )
                .on_input(|s| Message::OfflinePopup(OfflinePopupMessage::Username(s)))
            ]
            .spacing(10)
            .align_y(Center),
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
            self.offline_popup.error_key.and_then(|key| tr(key).into())
        ]
        .spacing(10)
        .into()
    }
}
