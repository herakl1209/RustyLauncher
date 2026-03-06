// ELy.by authorization flow handler

use crate::{
    App, ElyMessage, Message, OfflinePopup,
    account::{self, AccountType, CodeResponseType, OAuthResponseType},
};
use iced::Task;
use iced_toaster::{error_toast, info_toast, success_toast};
use std::sync::atomic::Ordering;

impl App {
    pub(crate) fn ely_handler(&mut self, msg: ElyMessage) -> Task<Message> {
        match msg {
            ElyMessage::CodeStart => Task::perform(
                async { account::device_code_fetch(AccountType::ElyBy) },
                |result| {
                    Message::Ely(ElyMessage::CodeEnd(
                        result.unwrap_or(CodeResponseType::CodeFail),
                    ))
                },
            ),
            ElyMessage::CodeEnd(response) => match response {
                CodeResponseType::Success(json) => {
                    let device_code = json["device_code"].as_str().unwrap_or("").to_string();
                    let user_code = json["user_code"]
                        .as_str()
                        .unwrap_or("an error has occured...")
                        .to_string();

                    // open popup
                    self.ely_popup.open = true;
                    self.offline_popup = OfflinePopup::default();
                    self.ely_popup.user_code = user_code;
                    self.ely_popup.cancel.store(false, Ordering::Relaxed);

                    let cancel = self.ely_popup.cancel.clone();

                    Task::perform(
                        async move { account::ely_oauth(&device_code, cancel) },
                        |result| Message::Ely(ElyMessage::PollEnd(result)),
                    )
                }
                CodeResponseType::CodeFail => {
                    self.toaster.push(
                        error_toast!(t!("ely_toasters.code_fail"))
                            .title(t!("account_menu.manager")),
                    );
                    Task::none()
                }
                CodeResponseType::PingFail => {
                    self.toaster.push(
                        error_toast!(t!("ely_toasters.ping_fail"))
                            .title(t!("account_menu.manager")),
                    );
                    Task::none()
                }
            },
            ElyMessage::PollEnd(response) => match response {
                OAuthResponseType::Success(client) => {
                    self.account_store.accounts.push(client.clone());
                    self.account_store.active_account = client.uuid.clone().into();
                    self.try_save_accounts();

                    self.ely_popup.open = false;

                    self.toaster.push(
                        success_toast!(t!("ely_toasters.success"))
                            .title(t!("account_menu.manager")),
                    );
                    Task::none()
                }
                OAuthResponseType::ExchangeFail => {
                    self.toaster.push(
                        error_toast!(t!("ely_toasters.exchange_fail"))
                            .title(t!("account_menu.manager")),
                    );
                    Task::none()
                }
                OAuthResponseType::InfoFail => {
                    self.toaster.push(
                        error_toast!(t!("ely_toasters.info_fail"))
                            .title(t!("account_menu.manager")),
                    );
                    Task::none()
                }
                OAuthResponseType::InternalFail(err) => {
                    self.toaster.push(
                        error_toast!(t!("ely_toasters.internal_fail", error = err))
                            .title(t!("account_menu.manager")),
                    );
                    Task::none()
                }
                OAuthResponseType::Cancel => {
                    self.toaster.push(
                        info_toast!(t!("ely_toasters.cancel")).title(t!("account_menu.manager")),
                    );
                    Task::none()
                }
            },
            ElyMessage::CancelPopup => {
                self.ely_popup.cancel.store(true, Ordering::Relaxed);
                self.ely_popup.open = false;
                self.ely_popup.user_code = String::new();
                Task::none()
            }
        }
    }
}
