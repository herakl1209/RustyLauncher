use iced::Task;

use crate::{
    App, Message,
    accounts::{
        base::{Account, AccountType, AuthResult},
        ely, msa,
    },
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

    pub(crate) fn refresh_accounts(&mut self) -> Task<Message> {
        let tasks = self
            .account_store
            .accounts
            .iter()
            .filter_map(|acc| {
                let Some(token) = acc.token.clone() else {
                    return None;
                };
                let uuid = acc.uuid.clone();

                match acc.kind {
                    AccountType::Msa => {
                        // check whether it has expired or not; update profile if not - update BOTH if token did expire
                        let expired = token
                            .expires_at
                            .map(|expiry| jiff::Timestamp::now().as_second() >= expiry)
                            .unwrap_or(true);

                        if expired && let Some(refresh_token) = token.refresh_token {
                            Some(Task::perform(
                                async move {
                                    (
                                        msa::msa_refresh(&refresh_token)
                                            .await
                                            .map_err(|e| format!("{e:#}")),
                                        uuid,
                                    )
                                },
                                |(r, uuid)| match r {
                                    Ok(data) => Message::RefreshResult(uuid, data),
                                    Err(e) => Message::RefreshResult(uuid, AuthResult::EdgeCase(e)),
                                },
                            ))
                        } else if expired {
                            spdlog::warn!(
                                "expired token, but no refresh token. weird... uuid: {}",
                                uuid
                            );
                            None
                        } else {
                            // token ISN'T expired but we need to refresh the MSA profile
                            Some(Task::perform(
                                async move {
                                    (
                                        msa::fetch_msa_account(token)
                                            .await
                                            .map_err(|e| format!("{e:#}")),
                                        uuid,
                                    )
                                },
                                |(r, uuid)| match r {
                                    Ok(data) => Message::RefreshResult(uuid, data),
                                    Err(e) => Message::RefreshResult(uuid, AuthResult::EdgeCase(e)),
                                },
                            ))
                        }
                    }
                    AccountType::Ely => {
                        // ely.by accounts never expire (atleast in the current system) so here we can just refresh the profile
                        Some(Task::perform(
                            async move {
                                (
                                    ely::fetch_ely_account(token)
                                        .await
                                        .map_err(|e| format!("{e:#}")),
                                    uuid,
                                )
                            },
                            |(r, uuid)| match r {
                                Ok(data) => Message::RefreshResult(uuid, data),
                                Err(e) => Message::RefreshResult(uuid, AuthResult::EdgeCase(e)),
                            },
                        ))
                    }
                    AccountType::Offline => None,
                }
            })
            .collect::<Vec<Task<Message>>>();

        Task::batch(tasks)
    }
}
