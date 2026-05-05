use iced::Task;
use iced_toaster::info_toast;

use crate::{
    App, Message,
    accounts::{
        self,
        base::{Account, AccountType, AuthResult},
    },
    fl,
};

impl App {
    // account refreshing, will refresh both accounts & skins
    pub(crate) fn refresh_accounts(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();

        for account in &self.account_store.accounts {
            let uuid = account.uuid.clone();

            match account.kind {
                AccountType::Msa => {
                    if let Some(ref token) = account.token {
                        let is_expired = token
                            .expires_at
                            .map(|exp| jiff::Timestamp::now().as_second() >= exp - 300)
                            .unwrap_or(true);

                        if is_expired {
                            if let Some(ref refresh) = token.refresh_token {
                                let refresh = refresh.clone();
                                tasks.push(Task::perform(
                                    async move { accounts::msa::msa_refresh(&refresh).await },
                                    move |r| match r {
                                        Ok(result) => Message::RefreshResult(uuid.clone(), result),
                                        Err(e) => {
                                            tracing::error!(?e, "msa refresh error");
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
                                async move { accounts::msa::fetch_msa_account(token_clone).await },
                                move |r| match r {
                                    Ok(response) => Message::RefreshResult(uuid.clone(), response),
                                    Err(e) => {
                                        tracing::error!(?e, "msa account refresh error");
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
                            async move { accounts::ely::fetch_ely_account(token).await },
                            move |r| match r {
                                Ok(result) => Message::RefreshResult(uuid.clone(), result),
                                Err(e) => {
                                    tracing::error!(?e, "ely refresh error");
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

    // pub(crate) fn attempt_msa_acc_refresh(
    //     &mut self,
    //     acc: &Account,
    // ) -> Task<Result<AuthResult, String>> {
    //     let Some(ref token) = acc.token else {
    //         tracing::warn!("tried to refresh msa account with no token?");
    //         return Task::none();
    //     };

    //     let is_expired = token
    //         .expires_at
    //         .map(|exp| jiff::Timestamp::now().as_second() >= exp - 300)
    //         .unwrap_or(true);

    //     if !is_expired {
    //         return Task::none();
    //     };

    //     let Some(ref refresh_token) = token.refresh_token else {
    //         tracing::warn!("tried to refresh msa account with no refresh token :(");
    //         return Task::none();
    //     };

    //     self.toaster
    //         .push(info_toast!(fl!("inst-launch-toast-accrefresh")));

    //     let refresh_clone = refresh_token.clone();

    //     Task::future(async move {
    //         accounts::msa::msa_refresh(&refresh_clone)
    //             .await
    //             .map_err(|e| format!("{e:#}"))
    //     })
    // }
}
