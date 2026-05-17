use std::sync::LazyLock;

use crate::accounts::base::{Account, AccountType, OAuthType};
use crate::stylefns::{sidebar, sidebar_button};
use crate::utils::{
    FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING, SPINNER_LG_BAR,
    SPINNER_LG_SIZE, TIGHT_SPACING,
};
use crate::widgets::Circular;
use crate::{App, Message, OAuthMessage, OfflinePopupMessage, fl};
use iced::Alignment::Center;
use iced::Length::Shrink;
use iced::widget::tooltip;
use iced::widget::{
    button, center, column, container, mouse_area, qr_code, responsive, rich_text, row, rule,
    scrollable, space::vertical, span, svg, text, text_input,
};
use iced::{Alignment, Element, Fill, mouse};
use iced_dialog::dialog;

pub const ELY_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/ely.svg")));

pub const MSA_HANDLE: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(include_bytes!("../../assets/mojang.svg")));

impl App {
    fn view_account_base(&self) -> Element<'_, Message> {
        if self.pending_refreshes > 0 {
            return center(
                column![
                    Circular::new()
                        .size(SPINNER_LG_SIZE)
                        .bar_height(SPINNER_LG_BAR),
                    text(fl!("acc-updating")).size(PAGE_TITLE_SIZE)
                ]
                .align_x(Center)
                .spacing(TIGHT_SPACING),
            )
            .width(Fill)
            .height(Fill)
            .into();
        }

        row![
            self.view_account_menu_sidebar(),
            scrollable(self.view_accounts()).spacing(SCROLLABLE_SPACING)
        ]
        .padding(PAGE_PADDING)
        .width(Fill)
        .height(Fill)
        .into()
    }

    pub(crate) fn view_account_menu(&self) -> Element<'_, Message> {
        // Return early if offline popup is open...
        if self.offline_popup.open {
            return responsive(|size| {
                dialog(true, self.view_account_base(), self.view_offline_popup())
                    .title(fl!("offline-acc-title"))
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
        .title(fl!("acc-oauth-title"))
        .on_press(Message::Dummy)
        .max_width(350) // Honestly? This doesn't need responsive...
        .max_height(450)
        .into()
    }

    fn create_account_row(&self, account: &Account) -> Element<'_, Message> {
        let head_widget: Element<Message> = if !account.skin.head.is_empty() {
            if let Some(handle) = self.base64_to_image_handle(&account.skin.head) {
                iced::widget::Image::new(handle).width(64).height(64).into()
            } else {
                self.get_thinking_icon(64.0, 64.0)
            }
        } else {
            self.get_thinking_icon(64.0, 64.0)
        };

        let username = &account.name;
        let uuid = account.uuid.clone();

        let hint = tooltip(
            button("?").on_press(Message::Dummy),
            container(text(format!("UUID: {uuid}"))).style(container::bordered_box),
            tooltip::Position::Bottom,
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
                    row![text(username.clone()), icon].spacing(TIGHT_SPACING),
                    hint
                ]
                .spacing(PAGE_SPACING)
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

    fn view_accounts(&self) -> Element<'_, Message> {
        let mut columnious = column![].spacing(PAGE_SPACING).padding(PAGE_PADDING);

        for (i, account) in self.account_store.accounts.iter().enumerate() {
            if i > 0 {
                columnious = columnious.push(rule::horizontal(3));
            }
            columnious = columnious.push(self.create_account_row(account))
        }

        columnious.into()
    }

    fn view_account_menu_sidebar(&self) -> Element<'_, Message> {
        let msa_enabled = !env!("MSA_CLIENT_ID").is_empty();
        let ely_enabled = !env!("ELYBY_CLIENT_ID").is_empty();

        let content = column![
            sidebar_button(
                crate::icons::plus(),
                fl!("acc-add-offline"),
                self.offline_popup.open
            )
            .on_press(Message::OfflinePopup(OfflinePopupMessage::Open)),
            msa_enabled.then(|| sidebar_button(
                crate::icons::plus(),
                fl!("acc-add", provider = "Microsoft"),
                false
            )
            .on_press(Message::OAuth(OAuthMessage::CodeStart(OAuthType::Msa)))),
            ely_enabled.then(|| sidebar_button(
                crate::icons::plus(),
                fl!("acc-add", provider = "Ely.by"),
                false
            )
            .on_press(Message::OAuth(OAuthMessage::CodeStart(OAuthType::Ely)))),
            vertical(),
            self.get_silly_icon()
        ]
        .spacing(FORM_SPACING);

        sidebar(content)
    }

    fn view_oauth_card(&self) -> Element<'_, Message> {
        let link_url = match self.oauth_popup.provider {
            OAuthType::Ely => "https://account.ely.by/code",
            OAuthType::Msa => "https://www.microsoft.com/link",
        };

        column![
            self.oauth_popup.qr_code.as_ref().map(|data| qr_code(data)),
            rich_text![
                span(fl!(
                    "acc-oauth-sub",
                    code = self.oauth_popup.user_code.as_str()
                ))
                .link(link_url)
            ]
            .on_link_click(Message::OpenLink),
            row![
                button(crate::icons::clipboard())
                    .on_press(Message::ClipboardCopy(self.oauth_popup.user_code.clone()))
                    .height(32),
                iced_dialog::button(fl!("cancel"), Message::OAuth(OAuthMessage::CancelPopup))
                    .width(Shrink)
            ]
            .spacing(TIGHT_SPACING)
        ]
        .spacing(PAGE_SPACING)
        .into()
    }

    fn view_offline_popup(&self) -> Element<'_, Message> {
        column![
            row![
                text(fl!("offline-acc-user")),
                text_input(&fl!("offline-acc-user-input"), &self.offline_popup.username)
                    .on_input(|s| Message::OfflinePopup(OfflinePopupMessage::Username(s)))
            ]
            .spacing(PAGE_SPACING)
            .align_y(Center),
            row![
                iced_dialog::button(
                    fl!("create"),
                    Message::OfflinePopup(OfflinePopupMessage::Close(true))
                ),
                iced_dialog::button(
                    fl!("cancel"),
                    Message::OfflinePopup(OfflinePopupMessage::Close(false))
                ),
            ]
            .spacing(TIGHT_SPACING),
            self.offline_popup
                .error_key
                .and_then(|key| text(fl!("offline-acc-err", kind = key)).into())
        ]
        .spacing(PAGE_SPACING)
        .into()
    }
}
