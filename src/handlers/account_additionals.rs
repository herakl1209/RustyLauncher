use iced::Task;

use crate::{
    App, Message,
    accounts::{
        self,
        base::{AccountType, AuthResult},
    },
};

impl App {
    // account refreshing, will refresh both accounts & skins
    pub(crate) fn refresh_accounts(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();

        for account in &self.account_store.accounts {
            let uuid = account.uuid.clone();

            match account.kind {
                AccountType::MSA => {
                    if let Some(ref token) = account.token {
                        let is_expired = token
                            .expires_at
                            .map(|exp| jiff::Timestamp::now().as_second() >= exp - 300)
                            .unwrap_or(true);

                        if is_expired {
                            if let Some(ref refresh) = token.refresh_token {
                                let refresh = refresh.clone();
                                tasks.push(Task::perform(
                                    blocking::unblock(move || accounts::msa::msa_refresh(&refresh)),
                                    move |r| match r {
                                        Ok(result) => Message::RefreshResult(uuid.clone(), result),
                                        Err(e) => {
                                            tracing::error!("MSA refresh error: {e:#}");
                                            Message::RefreshResult(
                                                uuid.clone(),
                                                AuthResult::EdgeCase(format!("{e:#}")),
                                            )
                                        }
                                    },
                                ));
                            }
                        } else {
                            let token_clone = token.clone();
                            tasks.push(Task::perform(
                                blocking::unblock(move || {
                                    accounts::msa::fetch_msa_account(token_clone)
                                }),
                                move |r| match r {
                                    Ok(response) => Message::RefreshResult(uuid.clone(), response),
                                    Err(e) => {
                                        tracing::error!("MSA refresh error: {e:#}");
                                        Message::RefreshResult(
                                            uuid.clone(),
                                            AuthResult::EdgeCase(format!("{e:#}")),
                                        )
                                    }
                                },
                            ))
                        }
                    }
                }
                AccountType::Ely => {
                    if let Some(ref token) = account.token {
                        let token = token.clone();
                        tasks.push(Task::perform(
                            blocking::unblock(move || accounts::ely::fetch_ely_account(token)),
                            move |r| match r {
                                Ok(result) => Message::RefreshResult(uuid.clone(), result),
                                Err(e) => {
                                    tracing::error!("Ely.by refresh error: {e:#}");
                                    Message::RefreshResult(
                                        uuid.clone(),
                                        AuthResult::EdgeCase(format!("{e:#}")),
                                    )
                                }
                            },
                        ));
                    }
                }
                AccountType::Offline => {}
            }
        }

        self.pending_refreshes = tasks.len();
        Task::batch(tasks)
    }
}
