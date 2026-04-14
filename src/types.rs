use std::{collections::VecDeque, path::PathBuf};

use iced::{Task, window};

use crate::Message;

#[derive(Debug, Clone)]
pub(crate) enum Log4R {
    Push(String),
    Details(bool),
    Cancel,
}

/// Logging usually consists of a stream with opening that is set directly in the starter function
/// and then, sending either an Error upon the stream's error or End if the process completes.
#[derive(Debug, Clone)]
pub(crate) enum UniversalLogging {
    Error(String),
    End(Option<String>), // additional metadata
}

#[derive(Debug, Clone)]
pub enum OpenThis {
    Link(String),
    Path(PathBuf),
}

pub struct DiffusedText {
    pub target: &'static str,
    pub ticks: u64,
    pub duration_ms: u64,
    pub tick_rate: u64,
    pub current: String,
    pub resolved: bool,
    pub linger: u64, // ticks to wait after resolving
    pub done: bool,
}

pub enum LogLevel {
    Info,
    Warn,
    Error,
    Unknown,
}

pub(crate) struct LoggingPopup {
    pub title: String,
    pub lines: VecDeque<String>,
    pub capacity: usize,
    pub detailed: bool,
    pub target_instance: Option<PathBuf>,
    pub cancel_handle: Option<iced::task::Handle>,
}

impl LoggingPopup {
    pub fn new() -> Self {
        Self {
            title: "".into(),
            lines: VecDeque::new(),
            capacity: 1000, // capped limit for now
            detailed: false,
            target_instance: None,
            cancel_handle: None,
        }
    }

    pub fn start(&mut self, title: String, target: PathBuf) -> (window::Id, Task<Message>) {
        self.title = title;
        self.target_instance = Some(target);
        self.lines.clear();
        self.detailed = false;

        let (id, task) = window::open(window::Settings {
            size: iced::Size::new(600.0, 400.0),
            ..Default::default()
        });
        (id, task.discard())
    }

    pub fn parse_level(line: &str) -> LogLevel {
        if line.contains("/ERROR]") {
            LogLevel::Error
        } else if line.contains("/WARN]") {
            LogLevel::Warn
        } else if line.contains("/INFO]") {
            LogLevel::Info
        } else {
            LogLevel::Unknown
        }
    }

    pub fn push(&mut self, line: String) {
        if self.lines.len() == self.capacity {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }
}

pub(crate) enum RunningInstance {
    Silent(std::process::Child),
    Streaming(tokio::process::Child, iced::task::Handle),
}

pub(crate) enum PipeEvent {
    Line(String),
    End(Option<String>), // optional metadata
}

// used for when you need translation but need another variable (only one sadly)
pub(crate) enum TranslationKey {
    Static(&'static str),
    WithName { key: &'static str, var: String },
}

impl TranslationKey {
    pub fn resolve(&self) -> String {
        match *self {
            Self::Static(k) => t!(k).to_string(),
            Self::WithName { key, ref var } => t!(key, var = var).to_string(),
        }
    }
}
