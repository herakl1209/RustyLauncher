mod account;
mod ferris;
mod jarva;
mod ping;
mod settings;
mod themes;

use crate::account::*;
use crate::ferris::*;
use crate::jarva::*;
use crate::themes::*;
use iced::widget::{
    Space, button, center, checkbox, column, container, pick_list, rich_text, row, scrollable,
    slider, span, svg, text, text_input, tooltip,
};
use iced::{Alignment, Color, Element, Fill, Font, Task, Theme, font, never};
use iced_aw::helpers::card;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("RustyLauncher")
        .theme(App::theme)
        .run()
}

struct App {
    menu: Menu,
    data_path: PathBuf,
    real_settings: crate::settings::Settings,
    cached_timestamps: RefCell<HashMap<u64, String>>,
    startup_finished: bool,
    offline_popup: OfflinePopup,
}

impl Drop for App {
    fn drop(&mut self) {
        // this code runs when the app is closing
        self.real_settings.save(self.data_path.as_path());
        println!("Goodbye!");
    }
}

#[derive(Debug, Clone)]
enum OfflinePopupMessage {
    Open,
    Username(String),
    Skin(String),
    Slim(bool),
    Close(bool),
}

#[derive(Debug, Clone)]
enum Message {
    MenuSwitch(MenuInstances),
    ThemeSwitch(Themes),
    ElyByStart,
    ElyByEnd(ResponseType),
    IconSwitch(SillyIcon),
    SettingsPageSwitch(SettingsPage),
    JavaMemChange(u32, JavaRam),
    JavaFix,
    Dummy,
    UpdateAllSkins,
    SkinUpdated(String, Skin),
    OfflinePopup(OfflinePopupMessage),
}

#[derive(Debug, Clone, Copy)]
enum MenuInstances {
    Instance,
    Mod,
    Accounts,
}

enum Menu {
    SettingsMenu { page: SettingsPage },
    InstanceMenu,
    AccountMenu,
}

#[derive(Default)]
struct OfflinePopup {
    open: bool,
    username: String,
    skin: String,
    slim: bool,
    message: String,
}

impl OfflinePopup {
    fn check_errors(&mut self, username: &str, skin: &str) -> bool {
        self.message = "".to_string();

        if username.trim().is_empty() {
            self.message.push_str("\nUsername cannot be empty!");
            return true;
        } else if self.username.len() < 3 {
            self.message
                .push_str("\nUsername cannot be shorter than 3 characters!");
            return true;
        } else if self.username.len() > 16 {
            self.message
                .push_str("\nUsername cannot be longer than 16 characters!");
            return true;
        } else if !self
            .username
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_')
        {
            self.message
                .push_str("\nUsername can only contain letters, numbers, and underscores!");
            return true;
        }

        if skin.is_empty() {
            self.message.push_str("\nPlease select a skin!");
            return true;
        }

        false
    }
}

#[derive(Debug, Clone, Copy)]
enum SettingsPage {
    Theming,
    Java,
}

#[derive(Debug, Clone, Copy)]
enum JavaRam {
    Min,
    Max,
}

impl App {
    fn default() -> Self {
        dotenvy::dotenv().ok(); // initialize .env

        // Make a user data directory...
        let data_dir = dirs::data_dir().unwrap();

        let real_path = data_dir.join("RustyLauncher");
        std::fs::create_dir_all(&real_path).unwrap(); // create the directory at the path!

        let instance_path = real_path.join("instances");
        std::fs::create_dir_all(&instance_path).unwrap(); // create the instances directory if it doesn't exist

        // create settings
        let settings = crate::settings::Settings::load(real_path.as_path());

        let javas = find_javas_by_version();

        for (version, java) in javas.iter() {
            println!("{}", version);
        }

        Self {
            menu: Menu::InstanceMenu,
            data_path: real_path,
            real_settings: settings,
            cached_timestamps: RefCell::new(HashMap::new()),
            startup_finished: false,
            offline_popup: OfflinePopup::default(),
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // Trigger skin updates on first update cycle
        if !self.startup_finished {
            self.startup_finished = true;
            return Task::batch(vec![
                self.update(message),                // Process the current message
                Task::done(Message::UpdateAllSkins), // Queue skin updates
            ]);
        }

        match message {
            // Menu switch
            Message::MenuSwitch(instances) => {
                self.switch_menu(instances);
                Task::none()
            }
            Message::ThemeSwitch(theme) => {
                self.real_settings.theme = theme;
                Task::none()
            }
            Message::ElyByStart => Task::perform(async { authorization_flow() }, |result| {
                Message::ElyByEnd(result)
            }),
            Message::ElyByEnd(response) => {
                match response {
                    ResponseType::Success(account) => {
                        self.real_settings.accounts.push(account.clone());
                        self.real_settings.active_account = account.uuid.clone().into();
                    }
                    ResponseType::OAuthFailed => println!("OAuth failed"),
                    ResponseType::PingFailed => println!("Ely.by ping failed"),
                    ResponseType::EnvyFailure(err) => println!("Envy has failed due to {err} missing"),
                    ResponseType::InfoFetchFail => println!("Failed to fetch user info from OAuth"),
                    ResponseType::InternalFailure => println!("Internal failure"),
                    ResponseType::EdgeCaseFailure => println!("I'm sorry.")
                };
                Task::none()
            }
            Message::IconSwitch(icon) => {
                self.real_settings.icon = icon;
                Task::none()
            }
            Message::SettingsPageSwitch(switcheroo) => {
                self.menu = Menu::SettingsMenu { page: switcheroo };
                Task::none()
            }
            Message::JavaMemChange(mb, min_or_max) => {
                match min_or_max {
                    JavaRam::Min => {
                        if mb > self.real_settings.java_max_mb {
                            println!("cant go higher than the max mb...")
                        } else {
                            self.real_settings.java_min_mb = mb;
                        }
                    }
                    JavaRam::Max => {
                        if mb < self.real_settings.java_min_mb {
                            println!("cant go less than the min mb...")
                        } else {
                            self.real_settings.java_max_mb = mb;
                        }
                    }
                }
                Task::none()
            }
            Message::JavaFix => {
                self.real_settings.java_advanced_controls =
                    !self.real_settings.java_advanced_controls;
                self.real_settings.fix_jvm_ram();
                Task::none()
            }
            Message::Dummy => {
                println!("dummy message...");
                Task::none()
            }
            Message::UpdateAllSkins => {
                // Clone account data before async
                let accounts: Vec<_> = self
                    .real_settings
                    .accounts
                    .iter()
                    .filter(|acc| !acc.offline)
                    .map(|acc| (acc.uuid.clone(), acc.username.clone()))
                    .collect();

                // Spawn tasks for each account
                let tasks: Vec<_> = accounts
                    .into_iter()
                    .map(|(uuid, username)| {
                        Task::perform(
                            async move {
                                let requester = reqwest::blocking::Client::new();
                                let mut skin = Skin::default();
                                let result = skin.update(&username, &requester);

                                println!("Skin update for {}: {:?}", username, result);

                                (uuid, skin)
                            },
                            |(uuid, skin)| Message::SkinUpdated(uuid, skin),
                        )
                    })
                    .collect();

                Task::batch(tasks)
            }
            Message::SkinUpdated(uuid, skin) => {
                // Find the account and update its skin
                if let Some(account) = self
                    .real_settings
                    .accounts
                    .iter_mut()
                    .find(|acc| acc.uuid == uuid)
                {
                    account.skin = skin;
                    println!("Updated skin for account: {}", account.username);
                }
                Task::none()
            },
            Message::OfflinePopup(msg) => {
                match msg {
                    OfflinePopupMessage::Open => self.offline_popup.open = true,
                    OfflinePopupMessage::Slim(thing) => self.offline_popup.slim = thing,
                    OfflinePopupMessage::Skin(skin) => self.offline_popup.skin = skin,
                    OfflinePopupMessage::Username(nick) => self.offline_popup.username = nick,
                    OfflinePopupMessage::Close(thing) => {
                        if !thing {
                            // user pressed Cancel
                            self.offline_popup = OfflinePopup::default();
                            return Task::none()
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

                            self.real_settings.accounts.push(generated_account.clone());
                            self.real_settings.active_account =
                                generated_account.uuid.clone().into();

                            // reset values back to their defaults
                            self.offline_popup = OfflinePopup::default();
                        };
                    }
                }
                Task::none()
            }
        }
    }

    fn switch_menu(&mut self, target: MenuInstances) {
        // another match...
        match target {
            MenuInstances::Instance => self.menu = Menu::InstanceMenu,
            MenuInstances::Mod => {
                self.menu = Menu::SettingsMenu {
                    page: SettingsPage::Theming,
                }
            }
            MenuInstances::Accounts => self.menu = Menu::AccountMenu,
        }
    }

    // MAIN

    fn view(&self) -> Element<'_, Message> {
        let nav = container(
            row![
                button("Profiles").on_press(Message::MenuSwitch(MenuInstances::Instance)),
                button("Settings").on_press(Message::MenuSwitch(MenuInstances::Mod)),
                Space::new().width(Fill),
                button("Accounts").on_press(Message::MenuSwitch(MenuInstances::Accounts))
            ]
            .spacing(10)
            .padding(10),
        )
        .width(Fill)
        .style(|theme: &Theme| {
            let bg = theme.palette().background;
            container::Style {
                background: Some(iced::Background::Color(iced::Color::from_rgb(
                    bg.r * 0.8,
                    bg.g * 0.8,
                    bg.b * 0.8,
                ))),
                ..Default::default()
            }
        });

        let content = match &self.menu {
            Menu::InstanceMenu => self.view_instance_menu(),
            Menu::SettingsMenu { page } => self.view_mod_menu(*page),
            Menu::AccountMenu => self.view_account_menu(),
        };

        column!(nav, content).height(Fill).into()
    }

    // global sidebar function, accepts an element to put into the container, like a column

    fn view_sidebar<'a>(&self, element: Element<'a, Message>) -> Element<'a, Message> {
        container(element)
            .style(|theme: &Theme| {
                let bg: Color = theme.palette().background;

                container::Style {
                    background: Some(iced::Background::Color(iced::Color::from_rgb(
                        bg.r * 0.8,
                        bg.g * 0.8,
                        bg.b * 0.8,
                    ))),
                    ..Default::default()
                }
            })
            .height(Fill)
            .padding(10)
            .width(150)
            .into()
    }

    fn create_sidebar_button(
        &self,
        human_readable_text: &str,
        message: impl Into<Option<Message>>,
    ) -> Element<'_, Message> {
        button(text(human_readable_text.to_string()).center().width(Fill))
            .width(Fill)
            .on_press_maybe(message.into())
            .into()
    }

    // INSTANCE MENU

    fn view_instance_menu(&self) -> Element<'_, Message> {
        row![
            // sidebar
            self.view_instance_menu_sidebar(),
            // content
            scrollable(container(center(
                rich_text![
                    span("You have no profiles quite yet... Click add profile to add one!").font(
                        Font {
                            weight: font::Weight::ExtraBold,
                            ..Font::default()
                        }
                    )
                ]
                .on_link_click(never)
                .size(30)
            )))
            .width(Fill)
            .height(Fill)
        ]
        .height(Fill)
        .into()
    }

    fn view_instance_menu_sidebar(&self) -> Element<'_, Message> {
        // sidebar
        self.view_sidebar(
            column![
                self.create_sidebar_button("+ Add profile", None),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }

    // MOD MENU

    fn view_mod_menu(&self, page: SettingsPage) -> Element<'_, Message> {
        // sidebar

        let el = match page {
            SettingsPage::Theming => self.view_mod_menu_theming(),
            SettingsPage::Java => self.view_mod_menu_java(),
        };
        row!(self.view_mod_menu_sidebar(), el).height(Fill).into()
    }

    fn view_mod_menu_theming(&self) -> Element<'_, Message> {
        scrollable(
            column![
                // START
                rich_text![span("SETTINGS").font(Font {
                    weight: font::Weight::Black,
                    ..Font::default()
                }),]
                .on_link_click(never)
                .size(30),
                rich_text![span("Theming").font(Font {
                    weight: font::Weight::Semibold,
                    ..Font::default()
                })]
                .on_link_click(never),
                // THEMER
                pick_list(
                    ALL_THEMES,
                    Some(self.real_settings.theme),
                    Message::ThemeSwitch
                )
                .placeholder("Select your favourite theme..."),
                // I'm feeling Rust(y)
                rich_text![span("Rustacean").font(Font {
                    weight: font::Weight::Semibold,
                    ..Font::default()
                })]
                .on_link_click(never),
                pick_list(
                    ALL_SILLY_ICONS,
                    Some(self.real_settings.icon),
                    Message::IconSwitch
                )
                .placeholder("Select your favourite Rustacean...")
            ]
            .padding(20)
            .spacing(10),
        )
        .into()
    }

    fn view_mod_menu_java(&self) -> Element<'_, Message> {
        let min = self.real_settings.java_min_mb;
        let max = self.real_settings.java_max_mb;

        let (limits, step) = match self.real_settings.java_advanced_controls {
            true => (256..=65536, 256u32),
            false => (512..=16384, 512u32),
        };

        scrollable(
            column![
                rich_text![span("JAVA").font(Font {
                    weight: font::Weight::Black,
                    ..Font::default()
                })]
                .on_link_click(never)
                .size(30),
                rich_text![span("Allocated RAM").font(Font {
                    weight: font::Weight::Semibold,
                    ..Font::default()
                })]
                .on_link_click(never),
                column![
                    text(format!("Min RAM: {} MB", min)),
                    slider(limits.clone(), min, |v| Message::JavaMemChange(
                        v,
                        JavaRam::Min
                    ))
                    .step(step),
                ]
                .padding(8)
                .spacing(4),
                column![
                    text(format!("Max RAM: {} MB", max)),
                    slider(limits, max, |v| Message::JavaMemChange(v, JavaRam::Max)).step(step),
                ]
                .padding(8)
                .spacing(4),
                row![
                    text("Advanced"),
                    checkbox(self.real_settings.java_advanced_controls)
                        .on_toggle(|_| Message::JavaFix)
                ]
                .padding(8)
                .spacing(4)
            ]
            .padding(20)
            .spacing(10),
        )
        .into()
    }

    fn view_mod_menu_sidebar(&self) -> Element<'_, Message> {
        // this sidebar will essentially just be a navigation row for the settings, including theming, jvm, etc

        self.view_sidebar(
            column![
                self.create_sidebar_button(
                    "Theming",
                    Message::SettingsPageSwitch(SettingsPage::Theming)
                ),
                self.create_sidebar_button("Java", Message::SettingsPageSwitch(SettingsPage::Java)),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }

    fn view_account_menu(&self) -> Element<'_, Message> {
        let base = row![
            self.view_account_menu_sidebar(),
            scrollable(self.view_accounts())
        ];

        if self.offline_popup.open {
            iced::widget::stack![base, center(self.view_offline_popup())].into()
        } else {
            base.into()
        }
    }

    fn create_account_row(&self, account: &Account) -> Element<'_, Message> {
        let palette = self.theme().palette();

        let head_widget: Element<Message> = if !account.skin.head.is_empty() {
            if let Some(handle) = self.base64_to_image_handle(&account.skin.head) {
                iced::widget::Image::new(handle).width(64).height(64).into()
            } else {
                svg::Svg::new(themed_svg(FERRIS_THINK, palette.primary, false))
                    .width(64)
                    .height(64)
                    .into()
            }
        } else {
            svg::Svg::new(themed_svg(FERRIS_THINK, palette.primary, false))
                .width(64)
                .height(64)
                .into()
        };

        let username = &account.username;
        let id = &account.id.to_string();
        let uuid = &account.uuid.to_string();

        let registered_at_real = self.convert_timestamp(&account.registered_at);

        let hint = tooltip(
            button("?").on_press(Message::Dummy),
            container(text(format!(
                "ID: {id}\nRegistered at: {registered_at_real}"
            )))
            .style(|theme: &Theme| {
                let palette = theme.palette();
                container::Style {
                    background: Some(iced::Background::Color(Color::from_rgb(
                        palette.background.r * 0.9,
                        palette.background.g * 0.9,
                        palette.background.b * 0.9,
                    ))),
                    border: iced::Border {
                        color: palette.primary,
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    text_color: Some(palette.text),
                    ..Default::default()
                }
            }),
            tooltip::Position::Bottom,
        );

        container(
            row![
                head_widget,
                rich_text![span(format!("{username} ({uuid})")).font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                })]
                .on_link_click(never),
                hint
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .width(Fill),
        )
        .style(|theme: &Theme| {
            let bg: Color = theme.palette().background;

            container::Style {
                background: Some(iced::Background::Color(iced::Color::from_rgb(
                    bg.r * 0.8,
                    bg.g * 0.8,
                    bg.b * 0.8,
                ))),
                ..Default::default()
            }
        })
        .width(Fill)
        .into()
    }

    fn view_accounts(&self) -> Element<'_, Message> {
        let mut columnious = column![].spacing(10);

        for account in &self.real_settings.accounts {
            columnious = columnious.push(self.create_account_row(&account))
        }

        columnious.into()
    }

    fn view_account_menu_sidebar(&self) -> Element<'_, Message> {
        self.view_sidebar(
            column![
                self.create_sidebar_button("Add Ely.by account", Message::ElyByStart),
                self.create_sidebar_button(
                    "Add offline",
                    Message::OfflinePopup(OfflinePopupMessage::Open)
                ),
                self.spacer(),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into(),
        )
        .into()
    }

    fn view_offline_popup(&self) -> Element<'_, Message> {
        let skin = self.offline_popup.skin.to_string();

        let skin_buttons = row(SKIN_LIST
            .iter()
            .map(|name| {
                button(*name)
                    .on_press(Message::OfflinePopup(OfflinePopupMessage::Skin(name.to_string())))
                    .into()
            })
            .collect::<Vec<Element<Message>>>())
        .spacing(3);

        card(
            text("Create an offline account"),
            column![
                row![
                    text("Username"),
                    text_input("Enter your username here...", &self.offline_popup.username)
                        .on_input(|s| Message::OfflinePopup(OfflinePopupMessage::Username(s)))
                ]
                .spacing(10),
                text(format!("Skin: {skin}")),
                skin_buttons,
                row![
                    text("Slim"),
                    checkbox(self.offline_popup.slim)
                        .on_toggle(|s| Message::OfflinePopup(OfflinePopupMessage::Slim(s)))
                ]
                .spacing(5),
                row![
                    button("OK").on_press(Message::OfflinePopup(OfflinePopupMessage::Close(true))),
                    button("Cancel")
                        .on_press(Message::OfflinePopup(OfflinePopupMessage::Close(false))),
                    text(&self.offline_popup.message)
                ]
                .spacing(5)
            ]
            .spacing(10),
        )
        .width(550)
        .into()
    }

    // MISC

    fn get_silly_icon(&self) -> Element<'_, Message> {
        let palette = self.theme().palette();
        let (chooser, dark) = match self.real_settings.icon {
            SillyIcon::Ferris => (FERRIS, false),
            SillyIcon::Corro => (CORRO, true),
        };

        svg::Svg::new(themed_svg(chooser, palette.primary, dark))
            .width(Fill)
            .height(100)
            .into()
    }

    fn base64_to_image_handle(&self, base64_string: &str) -> Option<iced::widget::image::Handle> {
        use base64::{Engine, engine::general_purpose};

        let bytes = general_purpose::STANDARD.decode(base64_string).ok()?;

        let img = image::load_from_memory(&bytes).ok()?;
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();

        Some(iced::widget::image::Handle::from_rgba(
            width,
            height,
            rgba.into_raw(),
        ))
    }

    fn spacer(&self) -> Element<'_, Message> {
        // literally just a spacer helper, lol
        return Space::new().height(Fill).into();
    }

    fn convert_timestamp(&self, timestamp: &u64) -> String {
        if let Some(cached) = self.cached_timestamps.borrow().get(&timestamp) {
            return cached.clone();
        }

        use chrono::{Local, TimeZone};

        let formatted = Local
            .timestamp_opt(timestamp.clone() as i64, 0)
            .single()
            .map(|dt| dt.format("%d-%m-%Y %H:%M:%S").to_string())
            .unwrap_or_else(|| "Unknown".to_string());

        self.cached_timestamps
            .borrow_mut()
            .insert(*timestamp, formatted.clone());

        formatted
    }

    fn theme(&self) -> Theme {
        // return the selected theme from settings.json
        // use themes.rs instead of cluttering main.rs

        self.real_settings.theme.into()
    }
}
