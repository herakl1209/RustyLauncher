use std::path::PathBuf;

use iced::{Animation, Task, animation::Easing, time, widget::text_editor};
use iced_toaster::{error_toast, success_toast};

use crate::{
    App, Menu, Message,
    action::Action,
    fl,
    handlers::{instances::InstanceLoadable, modrinth::ModrinthState},
    instances::Instance,
    jarva::{JavaMsg, JavaPickerMsg, JavaRam},
};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum InstConfPage {
    Java,
    Addons(InstConfAddon), // serves as basically the entire mods, shaderpacks, resourcepacks entry,
    LaunchOptions,
    Delete,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum InstConfAddon {
    Mods,
    Shaderpacks,
    Resourcepacks,
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceDeleteMsg {
    Open(PathBuf),
    Confirm,
}

#[derive(Debug, Clone)]
pub(crate) enum LaunchOptions {
    Width(String),
    Height(String),
    WindowSizeEnabled(bool),
    GameArgAction(text_editor::Action),

    // linux
    #[cfg(target_os = "linux")]
    MangoHud(bool),
    #[cfg(target_os = "linux")]
    Gamemode(bool),
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceConfMsg {
    Open(PathBuf),
    Java(JavaMsg),
    LaunchOptions(LaunchOptions),
    Page(InstConfPage),
    Delete(InstanceDeleteMsg),
    OpenModrinth(InstConfAddon),
    OpenMinecraftFolder,
    Close,
    Saved(Result<(), String>),
    Deleted(Result<PathBuf, String>),
}

#[derive(Default)]
pub struct JavaPickerDialog {
    pub open: bool,
    pub search: String,
}

pub(crate) struct InstanceSettingsMenu {
    pub target: PathBuf,
    pub page: InstConfPage,
    pub delete: Animation<bool>,
    pub custom_java_args: text_editor::Content,
    pub custom_game_args: text_editor::Content,
    pub window_width: String,
    pub window_height: String,
    pub java_picker: JavaPickerDialog,
}

impl Default for InstanceSettingsMenu {
    fn default() -> Self {
        Self {
            target: PathBuf::new(),
            page: InstConfPage::Java,
            delete: Animation::new(false)
                .duration(time::Duration::from_secs(3))
                .easing(Easing::Linear),
            custom_java_args: text_editor::Content::new(),
            custom_game_args: text_editor::Content::new(),
            window_width: String::new(),
            window_height: String::new(),
            java_picker: JavaPickerDialog::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Close,
    Delete,
    Modrinth(InstConfAddon),
}

impl InstanceSettingsMenu {
    pub fn update(
        &mut self,
        msg: InstanceConfMsg,
        inst: &mut Instance,
    ) -> Action<Event, InstanceConfMsg> {
        match msg {
            InstanceConfMsg::Page(page) => {
                self.page = page;
            }
            InstanceConfMsg::Java(jmsg) => match jmsg {
                JavaMsg::JavaChange(install) => {
                    inst.settings.java_install = Some(install);
                }
                JavaMsg::MemChange(kind) => match kind {
                    JavaRam::Min(count) => {
                        let s = &mut inst.settings.java_settings;
                        s.min_mb = count;
                        s.max_mb = s.max_mb.max(count);
                    }
                    JavaRam::Max(count) => {
                        let s = &mut inst.settings.java_settings;
                        s.max_mb = count;
                        s.min_mb = s.min_mb.min(count);
                    }
                },
                JavaMsg::OptimizedDefaults(t) => inst.settings.java_settings.optimized_defaults = t,
                JavaMsg::Term(t) => inst.settings.java_settings.spawn_term = t,
                JavaMsg::TermSize(size) => {
                    if let Ok(parsed) = size.parse::<usize>() {
                        inst.settings.java_settings.term_limit = parsed;
                    }
                }
                JavaMsg::JavaArgEditor(action) => self.custom_java_args.perform(action),
                JavaMsg::JavaPicker(jpmsg) => match jpmsg {
                    JavaPickerMsg::Visible(t) => self.java_picker.open = t,
                    JavaPickerMsg::Input(s) => self.java_picker.search = s,
                },
            },
            InstanceConfMsg::LaunchOptions(lmsg) => match lmsg {
                LaunchOptions::Width(w) => {
                    if let Ok(parsed) = w.parse::<u16>() {
                        inst.settings.window_settings.width = parsed;
                    }

                    self.window_width = w;
                }
                LaunchOptions::Height(h) => {
                    if let Ok(parsed) = h.parse::<u16>() {
                        inst.settings.window_settings.height = parsed;
                    }

                    self.window_height = h;
                }
                LaunchOptions::WindowSizeEnabled(t) => inst.settings.window_settings.enabled = t,
                LaunchOptions::GameArgAction(action) => self.custom_game_args.perform(action),

                // linux settings. sorry, there appears to be no better way to do this, i hope im wrong
                #[cfg(target_os = "linux")]
                LaunchOptions::Gamemode(t) => inst.settings.linux_settings.gamemode = t,
                #[cfg(target_os = "linux")]
                LaunchOptions::MangoHud(t) => inst.settings.linux_settings.mangohud = t,
            },
            InstanceConfMsg::OpenMinecraftFolder => {
                let _ = open::that_detached(inst.path.join(".minecraft"));
            }
            InstanceConfMsg::Delete(dmsg) => match dmsg {
                InstanceDeleteMsg::Confirm => {
                    // check animation state, dispatch based on...
                    let now = time::Instant::now();

                    if !self.delete.is_animating(now) && !self.delete.value() {
                        self.delete.go_mut(true, now);
                        return Action::none();
                    }

                    return Action::instruction(Event::Delete);
                }
                _ => {}
            },
            InstanceConfMsg::Close => return Action::instruction(Event::Close),
            InstanceConfMsg::OpenModrinth(addon) => {
                return Action::instruction(Event::Modrinth(addon));
            }
            _ => {}
        }
        return Action::none();
    }
}

impl App {
    pub(crate) fn instance_settings_handler(&mut self, msg: InstanceConfMsg) -> Task<Message> {
        match msg {
            InstanceConfMsg::Open(target) => {
                // attempt to find the custom args text. the issue is that we need a text editor state, so we cant just... forward the instance stuff directly
                let (java_arg_text, game_arg_text, width, height) = self
                    .cached_instances
                    .maybe_get()
                    .and_then(|cache| cache.iter().find(|a| a.path == target))
                    .map(|a| {
                        (
                            a.settings.java_settings.custom_args.clone(),
                            a.settings.game_args.clone(),
                            a.settings.window_settings.width.to_string(),
                            a.settings.window_settings.height.to_string(),
                        )
                    })
                    .unwrap_or((String::new(), String::new(), String::new(), String::new()));

                self.menu = Menu::InstanceSettings(InstanceSettingsMenu {
                    target,
                    custom_java_args: text_editor::Content::with_text(&java_arg_text),
                    custom_game_args: text_editor::Content::with_text(&game_arg_text),
                    window_width: width,
                    window_height: height,
                    ..InstanceSettingsMenu::default()
                });
            }
            InstanceConfMsg::Saved(r) => match r {
                Ok(_) => {}
                Err(err) => {
                    self.toaster
                        .push(error_toast!(fl!("inst-settings-savefail", error = err)));
                }
            },
            InstanceConfMsg::Deleted(r) => match r {
                Ok(path) => {
                    if let InstanceLoadable::Loaded(ref mut cache) = self.cached_instances {
                        cache.retain(|i| i.path != path);

                        for (i, inst) in cache.iter_mut().enumerate() {
                            inst.metadata.index = i as i32;
                            inst.metadata.save(&inst.path).ok();
                        }
                    }

                    self.toaster
                        .push(success_toast!(fl!("inst-delete-success")));
                }
                Err(err) => {
                    self.toaster
                        .push(error_toast!(fl!("inst-delete-fail", error = err)));
                }
            },
            InstanceConfMsg::Delete(InstanceDeleteMsg::Open(target)) => {
                self.menu = Menu::InstanceSettings(InstanceSettingsMenu {
                    target,
                    page: InstConfPage::Delete,
                    ..InstanceSettingsMenu::default()
                })
            }
            _ => {
                let Menu::InstanceSettings(menu) = &mut self.menu else {
                    return Task::none();
                };

                let path = menu.target.clone();

                let InstanceLoadable::Loaded(ref mut cache) = self.cached_instances else {
                    return Task::none();
                };

                let Some(inst) = cache.iter_mut().find(|i| i.path == path) else {
                    return Task::none();
                };

                let action = menu.update(msg, inst);

                if let Some(event) = action.instruction {
                    let event_task = match event {
                        Event::Close => {
                            inst.settings.game_args = menu.custom_game_args.text();
                            inst.settings.java_settings.custom_args = menu.custom_java_args.text();
                            let settings = inst.settings.clone();

                            self.menu = Menu::Instance;
                            Task::perform(
                                async move { settings.save(&path).map_err(|e| format!("{e:#}")) },
                                |r| Message::InstanceConf(InstanceConfMsg::Saved(r)),
                            )
                        }
                        Event::Delete => {
                            // first update cached instances then actually delete the instance
                            self.menu = Menu::Instance;

                            Task::perform(
                                async move {
                                    std::fs::remove_dir_all(&path)
                                        .map(|()| path)
                                        .map_err(|e| format!("{e:#}"))
                                },
                                |r| Message::InstanceConf(InstanceConfMsg::Deleted(r)),
                            )
                        }
                        Event::Modrinth(addon) => {
                            let settings = inst.settings.clone();
                            let path = inst.path.clone();
                            let (state, task) = ModrinthState::new(&inst, addon);

                            self.menu = Menu::Rinth(state);
                            Task::batch([
                                Task::perform(
                                    async move { settings.save(&path).map_err(|e| format!("{e:#}")) },
                                    |r| Message::InstanceConf(InstanceConfMsg::Saved(r)),
                                ),
                                task.map(Message::ModrinthMsg),
                            ])
                        }
                    };
                    return Task::batch([action.task.map(Message::InstanceConf), event_task]);
                } else {
                    return action.task.map(Message::InstanceConf);
                }
            }
        }
        return Task::none();
    }
}
