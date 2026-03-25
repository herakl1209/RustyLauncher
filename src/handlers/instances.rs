use crate::{
    App, Message,
    launch::launch,
    moyang::VersionDetail,
    types::{InstanceMsg, PrepMessage},
};
use iced::Task;

impl App {
    pub(crate) fn instance_msg_handler(&mut self, msg: InstanceMsg) -> Task<Message> {
        match msg {
            InstanceMsg::Play => {
                let Some(ref inst) = self.hovered_instance else {
                    return Task::none();
                };

                if inst.metadata.is_downloaded {
                    //agauin, temporary solution
                    let Some(active_account) = self.account_store.active_account.clone() else {
                        return Task::none();
                    };
                    let Some(account) = self
                        .account_store
                        .accounts
                        .iter()
                        .find(|a| a.uuid == active_account)
                    else {
                        return Task::none();
                    };
                    let Some(ref install) = inst.settings.java_install else {
                        return Task::none();
                    };
                    let version_detail_path = inst.path.join("version_detail.json");
                    let version_detail_read = std::fs::read_to_string(version_detail_path).unwrap();
                    let parse: VersionDetail = serde_json::from_str(&version_detail_read).unwrap();

                    launch(
                        &parse,
                        inst,
                        account,
                        &install.clone(),
                        &self.data_path.clone(),
                    )
                    .unwrap();
                } else {
                    return Task::done(Message::PrepMessage(PrepMessage::Start(inst.clone())));
                }
            }
            InstanceMsg::HoveredInstance(inst) => self.hovered_instance = inst,
        }
        Task::none()
    }
}
