// revamped logging system. Log4R was made in a bad pattern, one-window only and was overall a terrible foundation

use std::{collections::VecDeque, path::PathBuf, sync::LazyLock};

use iced::{Size, Task, widget, window};
use memchr::memmem;

use crate::{App, Message, SYSTEM_TIME_ZONE};

#[derive(Debug)]
pub(crate) struct MCLogger {
    pub content: VecDeque<(u64, LogLine)>, // id, line
    pub capacity: usize,
    pub path: PathBuf,
    pub scrollable_id: widget::Id,
    pub legacy: bool,
    pub next_id: u64,
    pub is_alive: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    Line(LogLine),
    ScrollBottom,
    ScrollTop,
    Stopped,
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
    pub timestamp_str: String,
    pub thread: String,
}

static ERROR_FINDER: LazyLock<memmem::Finder> = LazyLock::new(|| memmem::Finder::new("ERROR"));
static WARN_FINDER: LazyLock<memmem::Finder> = LazyLock::new(|| memmem::Finder::new("WARN"));
static EXCEPTION_FINDER: LazyLock<memmem::Finder> =
    LazyLock::new(|| memmem::Finder::new("Exception"));

pub fn parse_legacy_line(log: &str) -> LogKind {
    if log.starts_with("	at ") {
        return LogKind::Error;
    };

    let bytes = log.as_bytes();

    if EXCEPTION_FINDER.find(bytes).is_some() {
        return LogKind::Error;
    }

    if ERROR_FINDER.find(bytes).is_some() {
        return LogKind::Error;
    }
    if WARN_FINDER.find(bytes).is_some() {
        return LogKind::Warn;
    }

    LogKind::Normal
}

struct Log4jParser {
    level_key: memmem::Finder<'static>,
    timestamp_key: memmem::Finder<'static>,
    thread_key: memmem::Finder<'static>,
    cdata_start: memmem::Finder<'static>,
    cdata_end: memmem::Finder<'static>,
}

fn attr<'a>(raw: &'a [u8], key: &memmem::Finder) -> Option<&'a [u8]> {
    let start = key.find(raw)? + key.needle().len();
    let end = memchr::memchr(b'"', &raw[start..])?;
    Some(&raw[start..start + end])
}

fn cdata<'a>(
    raw: &'a [u8],
    start_finder: &memmem::Finder,
    end_finder: &memmem::Finder,
) -> Option<&'a [u8]> {
    let start = start_finder.find(raw)? + 9; // 9 = len of "<![CDATA["
    let end = end_finder.find(&raw[start..])?;
    Some(&raw[start..start + end])
}

impl Log4jParser {
    pub fn new() -> Self {
        Self {
            level_key: memmem::Finder::new("level=\""),
            timestamp_key: memmem::Finder::new("timestamp=\""),
            thread_key: memmem::Finder::new("thread=\""),
            cdata_start: memmem::Finder::new("<![CDATA["),
            cdata_end: memmem::Finder::new("]]>"),
        }
    }

    pub fn parse(&self, raw: &[u8]) -> Option<LogLine> {
        let level = attr(raw, &self.level_key)?;
        let raw_thread = attr(raw, &self.thread_key)?;
        let raw_timestamp = attr(raw, &self.timestamp_key)?;
        let raw_msg = cdata(raw, &self.cdata_start, &self.cdata_end)?;

        let line = String::from_utf8_lossy(raw_msg).into_owned();
        let thread = String::from_utf8_lossy(raw_thread).into_owned();
        let kind = match level {
            b"ERROR" => LogKind::Error,
            b"WARN" => LogKind::Warn,
            _ => LogKind::Normal, // pray
        };
        let raw_timestamp = std::str::from_utf8(raw_timestamp)
            .ok()?
            .parse::<i64>()
            .ok()?;

        // pre-parse timestamp with jiff
        let jiff_timestamp =
            jiff::Timestamp::from_millisecond(raw_timestamp).unwrap_or(jiff::Timestamp::UNIX_EPOCH);

        let zoned_timestamp = jiff_timestamp.to_zoned(SYSTEM_TIME_ZONE.clone());
        let timestamp_str = zoned_timestamp.strftime("%H:%M:%S%.3f").to_string();

        Some(LogLine {
            line,
            kind,
            timestamp_str,
            thread,
        })
    }
}

static PARSER: LazyLock<Log4jParser> = LazyLock::new(|| Log4jParser::new());

pub fn parse_logs(log: &str) -> Option<LogLine> {
    PARSER.parse(log.as_bytes())
}

impl MCLogger {
    pub fn new(path: PathBuf, capacity: usize, legacy: bool) -> Self {
        Self {
            content: VecDeque::new(),
            capacity,
            path,
            scrollable_id: widget::Id::unique(),
            legacy,
            next_id: 0,
            is_alive: true,
        }
    }

    pub fn start<'a>(&self) -> (window::Id, Task<window::Id>) {
        window::open(window::Settings {
            size: Size::new(600.0, 400.0),
            ..Default::default()
        })
    }

    pub fn update<'a>(&mut self, event: Event, window: &window::Id) -> Task<Event> {
        match event {
            Event::Line(line) => {
                let amount = self.content.len();

                if amount == self.capacity {
                    self.content.pop_front();
                }

                self.next_id += 1;
                self.content.push_back((self.next_id, line));
            }
            Event::ScrollBottom => {
                return widget::operation::snap_to(
                    self.scrollable_id.clone(),
                    widget::scrollable::RelativeOffset::END,
                );
            }
            Event::ScrollTop => {
                return widget::operation::snap_to(
                    self.scrollable_id.clone(),
                    widget::scrollable::RelativeOffset::START,
                );
            }
            Event::Stopped => {
                self.is_alive = false; // this will determine the title. Rather than closing, we now actually let the users see the logs! Wow, how shocking!
            }
            Event::Close => {
                // used for emergency cases like literally the launch code failing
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

        spdlog::info!("log state doesn't exist for window: {}", id);

        Task::none()
    }
}
