// Offline account creation popup handling

use crate::account::generate_offline_account;
use crate::{App, Message, OfflinePopup, OfflinePopupMessage, success_toast};
use iced::Task;
use std::sync::atomic::Ordering;

impl App {
    pub(crate) fn offline_handler(&mut self, msg: OfflinePopupMessage) -> Task<Message> {
        match msg {
            OfflinePopupMessage::Open => {
                self.offline_popup.open = true;

                if self.ely_popup.open {
                    self.ely_popup.open = false;
                    self.ely_popup.cancel.store(true, Ordering::Relaxed);
                    self.ely_popup.user_code = String::new();
                }
            }
            OfflinePopupMessage::Slim(thing) => self.offline_popup.slim = thing,
            OfflinePopupMessage::Skin(skin) => self.offline_popup.skin = skin,
            OfflinePopupMessage::Username(nick) => self.offline_popup.username = nick,
            OfflinePopupMessage::Close(thing) => {
                if !thing {
                    // user pressed Cancel
                    self.offline_popup = OfflinePopup::default();
                    return Task::none();
                }

                let skin = self.offline_popup.skin.clone();
                let username = self.offline_popup.username.clone();
                let slim = self.offline_popup.slim;

                // checkeroo...

                let has_errors = self.offline_popup.check_errors(&username, &skin);

                if !has_errors {
                    self.offline_popup.open = false;

                    let generated_account =
                        generate_offline_account(&username, &skin.to_lowercase(), slim);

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
