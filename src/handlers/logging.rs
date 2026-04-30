// revamped logging system. Log4R was made in a bad pattern, one-window only and was overall a terrible foundation

use std::{path::PathBuf, sync::Arc};

use iced::{Size, Task, widget::text_editor, window};

use crate::{App, Message};

pub(crate) struct MCLogger {
    pub content: text_editor::Content,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub enum Event {
    Line(String),
    Action(text_editor::Action),
    Close,
}

impl MCLogger {
    pub fn new(path: PathBuf) -> Self {
        Self {
            content: text_editor::Content::default(),
            path,
        }
    }

    pub fn start<'a>(&'a self) -> (window::Id, Task<window::Id>) {
        window::open(window::Settings {
            size: Size::new(600.0, 400.0),
            ..Default::default()
        })
    }

    pub fn update<'a>(&'a mut self, event: Event, window: &window::Id) -> Task<Event> {
        match event {
            Event::Line(line) => {
                self.content
                    .perform(text_editor::Action::Edit(text_editor::Edit::Paste(
                        Arc::new(format!("\n{line}")),
                    )));
            }
            Event::Action(action) => match action {
                text_editor::Action::Edit(..) => {}
                other => self.content.perform(other),
            },
            Event::Close => {
                return window::close(*window);
            }
        };

        Task::none()
    }
}

impl App {
    pub(crate) fn handle_logging(&mut self, id: window::Id, event: Event) -> Task<Message> {
        if let Some(state) = self.loggers.get_mut(&id) {
            let task = state.update(event, &id);

            return task.map(move |t| Message::Logging {
                window: id,
                event: t,
            });
        };

        Task::none()
    }
}
