// revamped logging system. Log4R was made in a bad pattern, one-window only and was overall a terrible foundation

use std::{collections::VecDeque, path::PathBuf};

use iced::{Size, Task, window};

use crate::{App, Message};

pub(crate) struct MCLogger {
    // pub content: text_editor::Content,
    pub content: VecDeque<LogLine>,
    pub capacity: usize,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub enum Event {
    Line(LogLine),
    // Action(text_editor::Action),
    Close,
}

#[derive(Debug, Clone)]
pub enum LogKind {
    Warn,
    Error,
    Normal,
}

#[derive(Debug, Clone)]
pub struct LogLine {
    pub line: String,
    pub kind: LogKind,
}

pub fn determine_line_kind(line: &str) -> LogKind {
    if line.contains("/ERROR]") {
        LogKind::Error
    } else if line.contains("/WARN]") {
        LogKind::Warn
    } else {
        LogKind::Normal
    }
}

impl MCLogger {
    pub fn new(path: PathBuf, capacity: usize) -> Self {
        Self {
            content: VecDeque::new(),
            capacity,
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
                // self.content
                //     .perform(text_editor::Action::Edit(text_editor::Edit::Paste(
                //         Arc::new(format!("\n{line}")),
                //     )));
                let amount = self.content.len();

                if amount == self.capacity {
                    self.content.pop_front();
                }

                let real_line = if amount > 1 {
                    format!("\n{}", line.line)
                } else {
                    line.line
                };
                self.content.push_back(LogLine {
                    line: real_line,
                    kind: line.kind,
                });
            }
            // Event::Action(action) => match action {
            //     text_editor::Action::Edit(..) => {}
            //     other => self.content.perform(other),
            // },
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
