use crate::{
    AccountMsg, App, Message, OAuthMessage, OfflinePopupMessage,
    accounts::base::{Account, AccountType, OAuthType},
    fl,
    stylefns::{sidebar, sidebar_button},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING,
        SPINNER_LG_BAR, SPINNER_LG_SIZE, TIGHT_SPACING,
    },
    widgets::Circular,
};
use iced::{
    Center, Element, Fill, Shrink,
    widget::{
        Column, button, center, column, container, mouse_area, qr_code, responsive, row,
        scrollable, space, text, text_input,
    },
};
use iced_dialog::dialog;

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
            scrollable(
                Column::with_children(
                    self.account_store
                        .accounts
                        .iter()
                        .map(|acc| { self.create_account_row(acc).map(Message::Account) })
                )
                .spacing(PAGE_SPACING)
                .padding(PAGE_PADDING)
            )
            .spacing(SCROLLABLE_SPACING)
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

    fn create_account_row(&self, account: &Account) -> Element<'_, AccountMsg> {
        let head_widget: Element<AccountMsg> = if !account.skin.head.is_empty() {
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

        let kind_str: String = match account.kind {
            AccountType::Ely => "Ely.by".to_string(),
            AccountType::Msa => "Microsoft".to_string(),
            AccountType::Offline => fl!("offline"),
        };

        let hovered = self.hovered_account.as_ref().is_some_and(|u| *u == uuid);
        let is_active = self.account_store.active_account.as_deref() == Some(uuid.as_str());

        mouse_area(
            container(
                row![
                    head_widget,
                    column![
                        text(username.clone()),
                        text(kind_str).style(text::secondary)
                    ]
                    .spacing(TIGHT_SPACING),
                    space::horizontal(),
                    (hovered && !is_active)
                        .then(|| button(crate::icons::star()).on_press(AccountMsg::Select)),
                    hovered.then(|| button(crate::icons::delete())
                        .style(button::danger)
                        .on_press(AccountMsg::Delete))
                ]
                .padding(PAGE_PADDING)
                .spacing(PAGE_SPACING)
                .align_y(Center)
                .width(Fill),
            )
            .style(if is_active {
                container::rounded_box
            } else if hovered {
                container::bordered_box
            } else {
                container::transparent
            })
            .width(Fill),
        )
        .on_enter(AccountMsg::Hover(Some(uuid)))
        .on_exit(AccountMsg::Hover(None))
        .into()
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
            space::vertical(),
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
            button(text(fl!(
                "acc-oauth-sub",
                code = self.oauth_popup.user_code.as_str()
            )))
            .style(button::text)
            .on_press_with(|| Message::OpenLink(link_url.to_owned())),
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
