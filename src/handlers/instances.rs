use crate::{
    App, Message,
    types::{InstanceMsg, PrepMessage},
};
use iced::Task;

impl App {
    pub(crate) fn instance_msg_handler(&mut self, msg: InstanceMsg) -> Task<Message> {
        match msg {
            InstanceMsg::Play => {
                // temporary placeholder with downloads ; )
                let Some(ref inst) = self.hovered_instance else {
                    return Task::none();
                };

                return Task::done(Message::PrepMessage(PrepMessage::Start {
                    instance_path: inst.path.clone(),
                    version: inst.metadata.version.clone(),
                }));
            }
            InstanceMsg::HoveredInstance(inst) => self.hovered_instance = inst,
            InstanceMsg::Delete => {
                // delete stuff idk
                todo!()
            }
        }
        Task::none()
    }
}
