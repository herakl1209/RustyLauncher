mod account;
mod ferris;
mod ping;
mod settings;
mod themes;

use crate::account::{ResponseType, authorization_flow, Account, Skin};
use crate::ferris::*;
use crate::themes::*;
use iced::widget::{
    Space, button, center, column, container, pick_list, rich_text, row, scrollable, span, svg,
    text, text_input,
};
use iced::{Color, Element, Fill, Font, Task, Theme, font, never};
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
    globals: GlobalSettings,
    real_settings: crate::settings::Settings,
    temporary_settings: TemporarySettings
}

impl Drop for App {
    fn drop(&mut self) {
        // this code runs when the app is closing
        self.real_settings.save(self.data_path.as_path());
        println!("Goodbye!");
    }
}

#[derive(Debug, Clone)]
enum Message {
    MenuSwitch(MenuInstances),
    ThemeSwitch(Themes),
    WeirdMessage,
    VeryWeirdMessage(ResponseType),
    IconSwitch(SillyIcon),
    SettingsPageSwitch(SettingsPage),
    JavaMemChange(String, JavaRam),
    JavaMemSubmit(JavaRam)
}

#[derive(Debug, Clone, Copy)]
enum MenuInstances {
    Instance,
    Mod,
    Accounts,
}

enum Menu {
    ModMenu { page: SettingsPage },
    InstanceMenu,
    AccountMenu,
}

struct GlobalSettings {
    selected_instance: String,
    path_to_instance: String,
}

// Temporary settings are settings that are used BEFORE actually submitting them to the real settings. Sadly, we have to do this
// because Iced 14.0 currently does not have a on_focus_lost function or anything like that on text_input.
struct TemporarySettings {
    java_min_mb: String,
    java_max_mb: String
}

#[derive(Debug, Clone, Copy)]
enum SettingsPage {
    Theming,
    Java,
}

#[derive(Debug,Clone,Copy)]
enum JavaRam {
    Min,
    Max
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

        let java_min_mb_ref = settings.java_min_mb.to_string();
        let java_max_mb_ref = settings.java_max_mb.to_string();

        Self {
            menu: Menu::InstanceMenu,
            data_path: real_path,
            globals: GlobalSettings {
                selected_instance: "None".to_string(),
                path_to_instance: "None".to_string(),
            },
            temporary_settings: TemporarySettings {java_min_mb: java_min_mb_ref, java_max_mb: java_max_mb_ref},
            real_settings: settings,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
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
            Message::WeirdMessage => Task::perform(async { authorization_flow() }, |result| {
                Message::VeryWeirdMessage(result)
            }),
            Message::VeryWeirdMessage(response) => {
                match response {
                    ResponseType::Success(account) => {
                        self.real_settings.active_account = account.clone().into();
                        self.real_settings.accounts.push(account);
                    },
                    ResponseType::OAuthFailed => println!("our oauth failed : ("),
                    ResponseType::PingFailed => println!("pnig failed : ("),
                    ResponseType::EnvyFailure(_) => println!("envy failure"),
                    ResponseType::InfoFetchFail => println!("info fetch failure"),
                    ResponseType::InternalFailure => println!("what"),
                };
                Task::none()
            }
            Message::IconSwitch(icon) => {
                self.real_settings.icon = icon;
                Task::none()
            }
            Message::SettingsPageSwitch(switcheroo) => {
                self.menu = Menu::ModMenu { page: switcheroo };
                Task::none()
            },
            Message::JavaMemChange(mb, min_or_max) => {
                match min_or_max {
                    JavaRam::Min => self.temporary_settings.java_min_mb = mb,
                    JavaRam::Max => self.temporary_settings.java_max_mb = mb,
                }    

                Task::none()
            },
            Message::JavaMemSubmit(min_or_max) => {
                match min_or_max {
                    JavaRam::Min => {
                        if let Ok(val) = self.temporary_settings.java_min_mb.parse::<u32>() {
                            self.real_settings.java_min_mb = val;
                        }
                    }
                    JavaRam::Max => {
                        if let Ok(val) = self.temporary_settings.java_max_mb.parse::<u32>() {
                            self.real_settings.java_max_mb = val;
                        }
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
                self.menu = Menu::ModMenu {
                    page: SettingsPage::Theming,
                }
            }
            MenuInstances::Accounts => self.menu = Menu::AccountMenu,
        }
    }

    // MAIN

    fn view(&self) -> Element<Message> {
        let nav = container(
            row![
                button("Profiles").on_press(Message::MenuSwitch(MenuInstances::Instance)),
                button("Settings").on_press(Message::MenuSwitch(MenuInstances::Mod)),
                Space::new().width(Fill),
                button("Accounts & Skins").on_press(Message::MenuSwitch(MenuInstances::Accounts))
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
            Menu::ModMenu { page } => self.view_mod_menu(*page),
            Menu::AccountMenu => self.view_account_menu(),
        };

        column!(nav, content).height(Fill).into()
    }

    // global sidebar function, accepts an element to put into the container, like a column

    fn view_sidebar<'a>(&self, element: Element<'a, Message>) -> Element<'a, Message> {
        container(
            element
        )
        .style(|theme: &Theme| {
            let bg: Color = theme.palette().background;

            container::Style {
                background: Some(iced::Background::Color(iced::Color::from_rgb(
                    bg.r *0.8,
                    bg.g * 0.8,
                    bg.b * 0.8
                ))),
                ..Default::default()
            }
        })
        .height(Fill)
        .padding(10)
        .width(150)
        .into()
    }

    fn create_sidebar_button(&self, human_readable_text: &str, message: impl Into<Option<Message>>) -> Element<Message> {
        button(text(human_readable_text.to_string()).center().width(Fill))
            .width(Fill)
            .on_press_maybe(message.into())
            .into()
    }

    fn create_text_input(&self, text_above: &str, placeholder_text: &str, value: &str,
        saved_value: &str, on_input: impl Fn(String) -> Message + 'static,
        on_submit: impl Into<Option<Message>>) -> Element<Message>
    {
        let status = if value == saved_value {
            "Applied!"
        } else {
            "Press Enter to apply"
        };

        column![
            text(text_above.to_string()),
            text_input(placeholder_text, value)
                .on_input(on_input)
                .on_submit_maybe(on_submit.into()),
            text(status).size(12)
        ]
        .padding(8)
        .into()
    }

    // INSTANCE MENU

    fn view_instance_menu(&self) -> Element<Message> {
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

    fn view_instance_menu_sidebar(&self) -> Element<Message> {
        // sidebar
        self.view_sidebar(column![
            self.create_sidebar_button("+ Add profile", None),
            self.get_silly_icon()
        ]
        .spacing(8)
        .into()).into()
    }

    // MOD MENU

    fn view_mod_menu(&self, page: SettingsPage) -> Element<Message> {
        // sidebar

        let el = match page {
            SettingsPage::Theming => self.view_mod_menu_theming(),
            SettingsPage::Java => self.view_mod_menu_java(),
        };
        row!(self.view_mod_menu_sidebar(), el).height(Fill).into()
    }

    fn view_mod_menu_theming(&self) -> Element<Message> {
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

    fn view_mod_menu_java(&self) -> Element<Message> {
        scrollable(column![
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
            self.create_text_input(
                "Min RAM (MB)",
                "Enter min RAM...",
                &self.temporary_settings.java_min_mb.to_string(),
                &self.real_settings.java_min_mb.to_string(),
                |s| Message::JavaMemChange(s, JavaRam::Min),
                Message::JavaMemSubmit(JavaRam::Min)
            ),
            self.create_text_input(
                "Max RAM (MB)",
                "Enter max RAM...",
                &self.temporary_settings.java_max_mb.to_string(),
                &self.real_settings.java_max_mb.to_string(),
                |s| Message::JavaMemChange(s, JavaRam::Max),
                Message::JavaMemSubmit(JavaRam::Max)
            )
        ]
        .padding(20)
        .spacing(10))
        .into()
    }

    fn view_mod_menu_sidebar(&self) -> Element<Message> {
        // this sidebar will essentially just be a navigation row for the settings, including theming, jvm, etc

        self.view_sidebar(column![
            self.create_sidebar_button("Theming", Message::SettingsPageSwitch(SettingsPage::Theming)),
            self.create_sidebar_button("Java", Message::SettingsPageSwitch(SettingsPage::Java)),
            self.get_silly_icon()
        ]
        .spacing(8)
        .into())
            .into()
    }

    fn view_account_menu(&self) -> Element<Message> {
        column![
            button("Click. ME.")
            .on_press(Message::WeirdMessage)
            .padding(20),
            self.view_accounts()
        ].into()
    }

    fn view_accounts(&self) -> Element<Message> {
        let mut columnious = column![].spacing(10);

        for account in self.real_settings.accounts.clone() {
            columnious = columnious.push(
                row![
                    text(account.username)
                ]
                .spacing(10)
            )
        }

        columnious.into()
    }

    fn view_account_menu_sidebar(&self) -> Element<Message> {
        self.view_sidebar(
            column![
                self.create_sidebar_button("Accounts", None),
                self.create_sidebar_button("Skins", None),
                self.get_silly_icon()
            ]
            .spacing(8)
            .into()
        ).into()
    }

    // MISC

    fn get_silly_icon(&self) -> Element<Message> {
        let palette = self.theme().palette();
        let (chooser, dark) = match self.real_settings.icon {
            SillyIcon::Ferris => (FERRIS, false),
            SillyIcon::Corro => (CORRO, true)
        };

        svg::Svg::new(themed_svg(
            chooser,
            palette.primary,
            dark,
        ))
        .width(Fill)
        .height(100)
        .into()
    }

    fn theme(&self) -> Theme {
        // return the selected theme from settings.json
        // use themes.rs instead of cluttering main.rs

        find_theme(self.real_settings.theme.clone().to_string())
    }
}
