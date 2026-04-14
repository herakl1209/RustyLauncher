// Offline account creation popup handling

use crate::accounts::offline::create_offline_account;
use crate::accounts::types::{OAuthPopup, OfflinePopup};
use crate::{App, Message, OfflinePopupMessage, success_toast};
use iced::Task;

impl App {
    pub(crate) fn offline_handler(&mut self, msg: OfflinePopupMessage) -> Task<Message> {
        match msg {
            OfflinePopupMessage::Open => {
                self.offline_popup.open = true;

                if self.oauth_popup.open {
                    self.oauth_popup = OAuthPopup::default();
                }
            }
            OfflinePopupMessage::Username(nick) => self.offline_popup.username = nick,
            OfflinePopupMessage::Close(thing) => {
                if !thing {
                    // user pressed Cancel
                    self.offline_popup = OfflinePopup::default();
                    return Task::none();
                }

                let username = self.offline_popup.username.clone();

                // Check for errors

                let has_errors = self.offline_popup.check_errors(&username);

                if !has_errors {
                    self.offline_popup.open = false;

                    let generated_account = create_offline_account(&username);

                    self.account_store.accounts.push(generated_account.clone());
                    self.account_store.active_account = generated_account.uuid.clone().into();

                    self.try_save_accounts();

                    self.toaster.push(
                        success_toast!(t!("offline_account_popup_toasts.success"))
                            .title(t!("account_menu.manager")),
                    );

                    // reset values back to their defaults
                    self.offline_popup = OfflinePopup::default();
                };
            }
        }
        Task::none()
    }
}
