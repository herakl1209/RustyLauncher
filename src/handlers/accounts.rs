// Account & OAuth handling

use iced::{Task, widget::qr_code};
use iced_toaster::{error_toast, info_toast, success_toast};
use std::sync::Arc;

use crate::{
    App, Message, OAuthMessage, OAuthPopup,
    accounts::{OAuthType, ely, msa},
    error::DialogError,
    fl,
};

#[derive(Debug, Clone)]
pub enum AccountMsg {
    Hover(Option<String>),
    Select,
    Delete,
}

impl App {
    pub(crate) fn handle_account_msg(&mut self, msg: AccountMsg) -> Task<Message> {
        match msg {
            AccountMsg::Hover(acc) => self.hovered_account = acc,
            AccountMsg::Select => {
                self.account_store.active_account = self.hovered_account.clone();
            }
            AccountMsg::Delete => {
                let Some(uuid) = self.hovered_account.take() else {
                    return Task::none();
                };

                if self.account_store.active_account == Some(uuid.clone()) {
                    self.account_store.active_account = None;
                }
                self.account_store.accounts.retain(|i| i.uuid != uuid);
            }
        }
        Task::none()
    }

    pub(crate) fn auth_handler(&mut self, msg: OAuthMessage) -> Task<OAuthMessage> {
        match msg {
            OAuthMessage::Start(kind) => {
                if self.oauth_popup.open {
                    // prevent a second auth flow running at the same time
                    return Task::none();
                };

                self.oauth_popup.provider = kind;
                self.oauth_popup.open = true;

                let (task, handle) = Task::perform(
                    async move {
                        match kind {
                            OAuthType::Ely => ely::device_code().await.map_err(Arc::new),
                            OAuthType::Msa => msa::device_code().await.map_err(Arc::new),
                        }
                    },
                    OAuthMessage::CodeCallback,
                )
                .abortable();

                self.oauth_popup.cancel = Some(handle);

                return task;
            }
            OAuthMessage::CodeCallback(data) => {
                self.oauth_popup.cancel = None;

                match data {
                    Ok(code) => {
                        self.oauth_popup.qr_code =
                            qr_code::Data::new(match self.oauth_popup.provider {
                                OAuthType::Ely => String::from("https://account.ely.by/code"),
                                OAuthType::Msa => {
                                    format!("https://microsoft.com/link?otc={}", code.user_code)
                                }
                            })
                            .ok();
                        self.oauth_popup.user_code = Some(code.user_code);

                        let provider = self.oauth_popup.provider;

                        let (task, handle) = Task::perform(
                            async move {
                                match provider {
                                    OAuthType::Ely => {
                                        ely::token_poll(&code.device_code).await.map_err(Arc::new)
                                    }
                                    OAuthType::Msa => {
                                        msa::token_poll(&code.device_code).await.map_err(Arc::new)
                                    }
                                }
                            },
                            OAuthMessage::TokenCallback,
                        )
                        .abortable();

                        self.oauth_popup.cancel = Some(handle);

                        return task;
                    }
                    Err(e) => {
                        self.oauth_popup = OAuthPopup::default();

                        spdlog::error!("failure while fetching device code: {:?}", e);
                        self.dialog_errors.push(DialogError::Account(e));
                    }
                }
            }
            OAuthMessage::TokenCallback(data) => {
                let provider = self.oauth_popup.provider;

                self.oauth_popup = OAuthPopup::default();

                match data {
                    Ok(token) => {
                        return Task::perform(
                            async move {
                                match provider {
                                    OAuthType::Ely => {
                                        ely::fetch_account(token).await.map_err(Arc::new)
                                    }
                                    OAuthType::Msa => {
                                        msa::fetch_account(token).await.map_err(Arc::new)
                                    }
                                }
                            },
                            OAuthMessage::AccountCallback,
                        );
                    }
                    Err(e) => {
                        spdlog::error!("failure while polling for token: {:?}", e);
                        self.dialog_errors.push(DialogError::Account(e));
                    }
                }
            }
            OAuthMessage::AccountCallback(data) => match data {
                Ok(account) => {
                    if self
                        .account_store
                        .accounts
                        .iter()
                        .any(|a| a.uuid == account.uuid && a.kind == account.kind)
                    {
                        self.toaster.push(error_toast!(fl!(
                            "auth-toast-already-exists",
                            user = account.name.as_str()
                        )));

                        return Task::none();
                    };

                    self.toaster.push(success_toast!(fl!(
                        "auth-toast-success",
                        user = account.name.as_str()
                    )));

                    self.account_store.active_account = Some(account.uuid.clone());
                    self.account_store.accounts.push(account);

                    self.try_save_accounts();
                }
                Err(e) => {
                    spdlog::error!("failure while fetching account: {:?}", e);
                    self.dialog_errors.push(DialogError::Account(e));
                }
            },
            OAuthMessage::Cancel => {
                let Some(handle) = self.oauth_popup.cancel.take() else {
                    return Task::none();
                };

                if handle.is_aborted() {
                    return Task::none();
                };

                self.oauth_popup = OAuthPopup::default();
                handle.abort();

                self.toaster.push(info_toast!(fl!("auth-toast-cancel")));
            }
        }
        Task::none()
    }
}
