// Rewrite from the ground up ;)
// Made to be rigid and expect different providers.

use iced::Task;
use iced_toaster::{error_toast, info_toast, success_toast};

use crate::{
    App, Message, OAuthMessage,
    accounts::{
        self,
        base::{AuthResult, DeviceCodeResponse, OAuthResponse, OAuthType},
        types::OfflinePopup,
    },
};

impl App {
    pub(crate) fn auth_handler(&mut self, msg: OAuthMessage) -> Task<Message> {
        match msg {
            OAuthMessage::CodeStart(kind) => {
                if self.oauth_popup.open {
                    // prevent a second auth flow running at the same time
                    return Task::none();
                }
                self.oauth_popup.provider = kind;

                let (task, handle) = Task::abortable(Task::perform(
                    async move {
                        match kind {
                            OAuthType::Ely => accounts::ely::ely_device_code().await,
                            OAuthType::Msa => accounts::msa::msa_device_code().await,
                        }
                    },
                    |result| match result {
                        Ok(response) => Message::OAuth(OAuthMessage::CodeEnd(response)),
                        Err(e) => {
                            tracing::error!(?e, "device code request failed");
                            Message::OAuth(OAuthMessage::CodeEnd(DeviceCodeResponse::EdgeCase(
                                format!("{e:#}"),
                            )))
                        }
                    },
                ));

                self.oauth_popup.cancel = Some(handle);

                task
            }
            OAuthMessage::CodeEnd(result) => {
                let prefix = match self.oauth_popup.provider {
                    OAuthType::Ely => "Ely.by",
                    OAuthType::Msa => "Microsoft",
                };
                self.oauth_popup.cancel = None;

                match result {
                    DeviceCodeResponse::Success(val) => {
                        // Device code and user code are already validated, no point in testing further
                        let device_code = val["device_code"].as_str().unwrap().to_string();
                        let user_code = val["user_code"].as_str().unwrap().to_string();

                        self.oauth_popup.open = true;
                        self.offline_popup = OfflinePopup::default();
                        self.oauth_popup.user_code = user_code;

                        let provider = self.oauth_popup.provider;

                        let (task, handle) = Task::abortable(Task::perform(
                            async move {
                                match provider {
                                    OAuthType::Ely => accounts::ely::ely_flow(&device_code).await,
                                    OAuthType::Msa => accounts::msa::msa_flow(&device_code).await,
                                }
                            },
                            |result| match result {
                                Ok(val) => Message::OAuth(OAuthMessage::PollEnd(val)),
                                Err(e) => {
                                    tracing::error!(?e, "token polling failed");
                                    Message::OAuth(OAuthMessage::PollEnd(OAuthResponse::EdgeCase(
                                        format!("{e:#}"),
                                    )))
                                }
                            },
                        ));

                        self.oauth_popup.cancel = Some(handle);

                        return task;
                    }
                    DeviceCodeResponse::FetchFail => {
                        tracing::error!(provider = %prefix, "failed to fetch device code");
                        self.toaster
                            .push(error_toast!(t!("auth_toasters.code_fail", web = prefix)));
                    }
                    DeviceCodeResponse::InvalidData => {
                        tracing::error!(
                            provider = %prefix,
                            "received invalid data while trying to fetch device code"
                        );
                        self.toaster.push(error_toast!(t!(
                            "auth_toasters.invalid_data_code",
                            web = prefix
                        )));
                    }
                    DeviceCodeResponse::EdgeCase(err) => {
                        self.toaster.push(error_toast!(t!(
                            "auth_toasters.code_edge_case",
                            web = prefix,
                            err = format!("{err:#}")
                        )));
                    }
                }
                Task::none()
            }
            OAuthMessage::PollEnd(result) => {
                let provider = self.oauth_popup.provider;
                let prefix = match provider {
                    OAuthType::Ely => "Ely.by".to_string(),
                    OAuthType::Msa => "Microsoft".to_string(),
                };
                self.oauth_popup.open = false;
                self.oauth_popup.cancel = None;

                match result {
                    OAuthResponse::Success(token) => {
                        // Start the actual info fetch
                        return Task::perform(
                            async move {
                                match provider {
                                    OAuthType::Ely => {
                                        accounts::ely::fetch_ely_account(token.clone()).await
                                    }
                                    OAuthType::Msa => {
                                        accounts::msa::fetch_msa_account(token.clone()).await
                                    }
                                }
                            },
                            move |result| match result {
                                Ok(val) => Message::OAuth(OAuthMessage::AuthEnd(val)),
                                Err(err) => {
                                    tracing::error!(provider = %prefix, "failed to fetch account info");
                                    Message::OAuth(OAuthMessage::AuthEnd(AuthResult::EdgeCase(
                                        format!("{err:#}"),
                                    )))
                                }
                            },
                        );
                    }
                    OAuthResponse::PollingFailure(err) => {
                        tracing::error!(provider = %prefix, error = ?err, "oauth token polling failed");
                        self.toaster.push(error_toast!(t!(
                            "auth_toasters.polling_failure",
                            web = prefix,
                            err = format!("{err:#}")
                        )));
                    }
                    OAuthResponse::InvalidData => {
                        tracing::error!(provider = %prefix, "received invalid data during oauth");
                        self.toaster.push(error_toast!(t!(
                            "auth_toasters.invalid_data_token",
                            web = prefix
                        )));
                    }
                    OAuthResponse::EdgeCase(err) => {
                        self.toaster.push(error_toast!(t!(
                            "auth_toasters.polling_edge_case",
                            web = prefix,
                            err = format!("{err:#}")
                        )));
                    }
                }
                Task::none()
            }
            OAuthMessage::AuthEnd(result) => {
                let prefix = match self.oauth_popup.provider {
                    OAuthType::Ely => "Ely.by",
                    OAuthType::Msa => "Microsoft",
                };

                match result {
                    AuthResult::Success(client) => {
                        self.account_store.accounts.push(client.clone());
                        self.account_store.active_account = client.uuid.clone().into();

                        self.try_save_accounts();

                        self.toaster.push(success_toast!(t!(
                            "auth_toasters.success",
                            web = prefix,
                            name = client.name.clone()
                        )));
                    }
                    AuthResult::InfoFetchFailure => {
                        tracing::error!(provider = %prefix, "failed to fetch account info");
                        self.toaster
                            .push(error_toast!(t!("auth_toasters.info_fail", web = prefix)));
                    }
                    AuthResult::InvalidData => {
                        tracing::error!(
                            provider = %prefix,
                            "received invalid data while fetching account info"
                        );
                        self.toaster.push(error_toast!(t!(
                            "auth_toasters.invalid_data_account",
                            web = prefix
                        )));
                    }
                    AuthResult::EdgeCase(err) => {
                        self.toaster.push(error_toast!(t!(
                            "auth_toasters.edge_case_account",
                            web = prefix,
                            err = format!("{err:#}")
                        )));
                    }
                }

                Task::none()
            }
            OAuthMessage::CancelPopup => {
                self.oauth_popup.open = false;
                self.oauth_popup.user_code = String::new();

                let prefix = match self.oauth_popup.provider {
                    OAuthType::Ely => "Ely.by",
                    OAuthType::Msa => "Microsoft",
                };

                let Some(handle) = self.oauth_popup.cancel.take() else {
                    tracing::warn!("tried to cancel oauth popup with no handle");
                    return Task::none();
                };

                if handle.is_aborted() {
                    tracing::warn!("tried to cancel oauth popup when it was already aborted");
                    return Task::none();
                };

                // edge cases above should REALLY never happen
                handle.abort();

                self.toaster
                    .push(info_toast!(t!("auth_toasters.cancel", web = prefix)));

                Task::none()
            }
        }
    }
}
