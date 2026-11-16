use crate::{
    APP_ICON,
    action::Action,
    error::Error,
    fl,
    stylefns::{PAGE_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING},
};
use iced::{
    Fill, Font, Size, Task, Widget,
    widget::{self, column, container, operation, row, scrollable, space, text},
    window,
};
use serde::{Deserialize, Serialize};
use sweeten::widget::{button, fit_text, list};

pub struct Logger {
    pub logs: list::Content<String>,
    pub scrollable_id: widget::Id,
    pub profile_id: usize,
    pub is_uploading: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    LogReceived(String),
    Upload,
    ScrollToBottom,
    ScrollToStart,
}

pub enum Instruction {
    UploadLogs,
}

impl Logger {
    pub fn new(profile_id: usize) -> (Self, Task<window::Id>, window::Id) {
        let (window_id, window_open_task) = window::open(window::Settings {
            size: Size::new(600.0, 400.0),
            icon: APP_ICON.clone(),
            ..Default::default()
        });

        (
            Self {
                logs: list::Content::new(),
                scrollable_id: widget::Id::unique(),
                profile_id,
                is_uploading: false,
            },
            window_open_task,
            window_id,
        )
    }

    pub fn update(&mut self, msg: Message) -> Action<Instruction, Message> {
        match msg {
            Message::LogReceived(log) => self.logs.push(log),
            Message::Upload => return Action::instruction(Instruction::UploadLogs),

            // these are inverted because anchor_bottom makes everything start at the bottom
            Message::ScrollToBottom => {
                return Action::task(operation::scrollable::snap_to(
                    self.scrollable_id.clone(),
                    scrollable::RelativeOffset::START,
                    operation::Animation::Instant,
                ));
            }
            Message::ScrollToStart => {
                return Action::task(operation::scrollable::snap_to(
                    self.scrollable_id.clone(),
                    scrollable::RelativeOffset::END,
                    operation::Animation::Instant,
                ));
            }
        }
        Action::none()
    }

    pub fn title(&self, profile_name: &str, is_running: bool) -> String {
        if is_running {
            fl!("title-logs", name = profile_name)
        } else {
            fl!("title-logs-exited", name = profile_name)
        }
    }

    pub fn view<'a>(&'a self, profile_name: &'a str, mono_font: Font) -> impl Widget<Message> {
        column![
            fit_text(profile_name)
                .min_size(24)
                .max_size(48)
                .center()
                .wrapping(text::Wrapping::None)
                .ellipsis(text::Ellipsis::End),
            row![
                button(text(fl!("scroll-to-start"))).on_press(Message::ScrollToStart),
                button(text(fl!("scroll-to-bottom"))).on_press(Message::ScrollToBottom),
                space::horizontal(),
                button(text(fl!("minecraft-logs-upload")))
                    .on_press_maybe((!self.is_uploading).then_some(Message::Upload))
            ]
            .spacing(PAIR_SPACING),
            container(
                scrollable(list(&self.logs, move |_, log| {
                    text(log)
                        .width(Fill)
                        .font(mono_font)
                        .wrapping(text::Wrapping::WordOrGlyph)
                        .selectable(true)
                }))
                .id(self.scrollable_id.clone())
                .spacing(SCROLLABLE_SPACING)
                .anchor_bottom()
                .click_to_scroll(true)
            )
            .height(Fill)
            .width(Fill)
            .style(container::dark)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }
}

#[derive(Serialize)]
pub struct Upload {
    pub content: String,
    pub source: String,
    pub metadata: Vec<UploadMetadata>,
}

#[derive(Serialize)]
pub struct UploadMetadata {
    pub key: String,
    pub value: String,
    pub label: String,
    pub visible: bool,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum UploadResponse {
    Success { url: String },
    Failure { error: String },
}

const MCLOGS_UPLOAD_URL: &str = "https://api.mclo.gs/1/log";

pub async fn upload_logs(
    upload: Upload,
    client: &reqwest::Client,
) -> Result<UploadResponse, Error> {
    Ok(client
        .post(MCLOGS_UPLOAD_URL)
        .json(&upload)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}
