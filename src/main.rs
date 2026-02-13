mod account;
mod ferris;
mod ping;
mod settings;
mod themes;

use crate::account::{ResponseType, authorization_flow};
use crate::ferris::*;
use crate::themes::*;
use iced::widget::{
    Space, button, center, column, container, pick_list, rich_text, row, scrollable, span, svg,
    text, text_input,
};
use iced::{Element, Fill, Font, Task, Theme, font, never};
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
    JavaMemChange(String, JavaRam)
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

        Self {
            menu: Menu::InstanceMenu,
            data_path: real_path,
            globals: GlobalSettings {
                selected_instance: "None".to_string(),
                path_to_instance: "None".to_string(),
            },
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
                    ResponseType::Success => println!("oh cool, our authorization flow worked"),
                    ResponseType::OAuthFailed => println!("our oauth failed : ("),
                    ResponseType::PingFailed => println!("pnig failed : ("),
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
                if let Ok(val) = mb.parse::<u32>() {
                    match min_or_max {
                        JavaRam::Min => self.real_settings.java_min_mb = val,
                        JavaRam::Max => self.real_settings.java_max_mb = val,
                    }           
                }
                
                let min_mb = self.real_settings.java_min_mb;
                let max_mb = self.real_settings.java_max_mb;
                let outputter = format!("java min mb: {min_mb}; java max mb: {max_mb}");

                println!("{}", outputter);
                Task::none()
            },
            _ => {
                println!("Unhandled message: {:?}", message);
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

    fn view(&self) -> Element<Message> {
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
            Menu::ModMenu { page } => self.view_mod_menu(*page),
            Menu::AccountMenu => self.view_account_menu(),
        };

        column!(nav, content).height(Fill).into()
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
        container(
            column![
                button(text("+ Add profile").center().width(Fill)).width(Fill),
                self.get_silly_icon()
            ]
            .spacing(8),
        )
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
        })
        .height(Fill)
        .padding(10)
        .width(150)
        .into()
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
                .on_link_click(never)
                .size(15),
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
                .on_link_click(never)
                .size(30),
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
            rich_text![span("RAM limits").font(Font {
                weight: font::Weight::Semibold,
                ..Font::default()
            })]
            .on_link_click(never)
            .size(15),
            text_input("Min RAM (MB)", &self.real_settings.java_min_mb.to_string())
                .on_input(|s| Message::JavaMemChange(s, JavaRam::Min)),
            text_input("Max RAM (MB)", &self.real_settings.java_max_mb.to_string())
                .on_input(|s| Message::JavaMemChange(s, JavaRam::Max))
        ]
        .padding(20)
        .spacing(10))
        .into()
    }

    fn view_mod_menu_sidebar(&self) -> Element<Message> {
        // this sidebar will essentially just be a navigation row for the settings, including theming, jvm, etc

        container(
            column![
                button(text("Theming").center().width(Fill))
                    .on_press(Message::SettingsPageSwitch(SettingsPage::Theming))
                    .width(Fill),
                button(text("Java").center().width(Fill))
                    .on_press(Message::SettingsPageSwitch(SettingsPage::Java))
                    .width(Fill),
                self.get_silly_icon()
            ]
            .spacing(8),
        )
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
        })
        .height(Fill)
        .padding(10)
        .width(150)
        .into()
    }

    fn view_account_menu(&self) -> Element<Message> {
        button("Click. ME.")
            .on_press(Message::WeirdMessage)
            .padding(20)
            .into()
    }

    // MISC

    fn get_silly_icon(&self) -> Element<Message> {
        let palette = self.theme().palette();
        let (chooser, dark) = match self.real_settings.icon {
            SillyIcon::Ferris => (FERRIS, false),
            SillyIcon::Corro => (CORRO, true),
            _ => (CORRO, true),
        };

        svg::Svg::new(themed_svg(
            chooser,
            palette.background,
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
