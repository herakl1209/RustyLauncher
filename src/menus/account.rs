use crate::{
    AccountMsg, App, Message, OAuthMessage, OfflinePopupMessage,
    accounts::{Account, AccountType, OAuthType},
    fl,
    stylefns::{dialog, sidebar, sidebar_button},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING,
        TIGHT_SPACING,
    },
};
use iced::{
    Center, Element, Fill,
    widget::{
        Column, button, column, container, image, mouse_area, qr_code, rich_text, row, scrollable,
        space, span, text, text_input,
    },
};

impl App {
    fn view_account_base(&self) -> Element<'_, Message> {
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
        if self.offline_popup.open {
            return dialog(
                true,
                self.view_account_base(),
                self.view_offline_popup().map(Message::OfflinePopup),
            )
            .title(fl!("offline-acc-title"))
            .on_press(Message::Dummy)
            .max_width(450)
            .max_height(250)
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
                image(handle).width(64).height(64).into()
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
                    hovered.then(|| row![
                        (!is_active)
                            .then(|| button(crate::icons::star()).on_press(AccountMsg::Select)),
                        button(crate::icons::delete())
                            .on_press(AccountMsg::Delete)
                            .style(button::danger)
                    ]
                    .spacing(TIGHT_SPACING))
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
        let msa_enabled = option_env!("MSA_CLIENT_ID").is_some();
        let ely_enabled = option_env!("ELYBY_CLIENT_ID").is_some();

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
            .on_press(Message::OAuth(OAuthMessage::Start(OAuthType::Msa)))),
            ely_enabled.then(|| sidebar_button(
                crate::icons::plus(),
                fl!("acc-add", provider = "Ely.by"),
                false
            )
            .on_press(Message::OAuth(OAuthMessage::Start(OAuthType::Ely)))),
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
            self.oauth_popup.qr_code.as_ref().map(qr_code),
            match &self.oauth_popup.user_code {
                None => Element::new(text(fl!("loading")).size(PAGE_TITLE_SIZE)),
                Some(c) => column![
                    text(c).size(PAGE_TITLE_SIZE),
                    button(crate::icons::clipboard())
                        .on_press_with(|| Message::ClipboardCopy(c.clone()))
                ]
                .spacing(PAGE_SPACING)
                .align_x(Center)
                .into(),
            },
            rich_text![span(link_url).link(link_url)].on_link_click(Message::OpenLink),
            iced_dialog::button(fl!("cancel"), Message::OAuth(OAuthMessage::Cancel))
        ]
        .spacing(PAGE_SPACING)
        .align_x(Center)
        .into()
    }

    fn view_offline_popup(&self) -> Element<'_, OfflinePopupMessage> {
        column![
            row![
                text(fl!("offline-acc-user")),
                text_input(&fl!("offline-acc-user-input"), &self.offline_popup.username)
                    .on_input(OfflinePopupMessage::Username)
            ]
            .spacing(PAGE_SPACING)
            .align_y(Center),
            row![
                iced_dialog::button(fl!("create"), OfflinePopupMessage::Close(true)),
                iced_dialog::button(fl!("cancel"), OfflinePopupMessage::Close(false)),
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
