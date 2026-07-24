use std::sync::Arc;

use crate::{
    App, Menu, Message,
    action::Action,
    error::DialogError,
    fl,
    handlers::{instances::InstanceLoadable, modrinth::ModrinthState},
    instances::{Instance, MINECRAFT_DIR},
    io::IoError,
    jarva::{JavaMsg, JavaPickerMsg, JavaRam},
    modrinth::ModrinthProjectType,
    widgets::toast::Toast,
};
use iced::{Animation, Task, animation::Easing, time, widget::text_editor};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum InstConfPage {
    Java,
    LaunchOptions,
    Mods,
    Resourcepacks,
    Shaderpacks,
    Delete,
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceDeleteMsg {
    Open(usize),
    Confirm,
}

#[derive(Debug, Clone)]
pub(crate) enum LaunchOptions {
    Width(String),
    Height(String),
    WindowSizeEnabled(bool),
    GameArgAction(text_editor::Action),
    // linux-only stuff
    MangoHud(bool),
    Gamemode(bool),
}

#[derive(Debug, Clone)]
pub(crate) enum InstanceConfMsg {
    Open(usize),
    Java(JavaMsg),
    LaunchOptions(LaunchOptions),
    Page(InstConfPage),
    Delete(InstanceDeleteMsg),
    OpenModrinth(ModrinthProjectType),
    OpenMinecraftFolder,
    Close,
    Saved(Result<(), Arc<IoError>>),
    Deleted(Result<usize, String>),
}

#[derive(Default)]
pub struct JavaPickerDialog {
    pub open: bool,
    pub search: String,
}

pub(crate) struct InstanceSettingsMenu {
    pub instance_id: usize,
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
            instance_id: 0,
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
    Modrinth(ModrinthProjectType),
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
                        inst.settings.java_settings.min_mb = count;
                        inst.settings.java_settings.max_mb =
                            inst.settings.java_settings.max_mb.max(count);
                    }
                    JavaRam::Max(count) => {
                        inst.settings.java_settings.max_mb = count;
                        inst.settings.java_settings.min_mb =
                            inst.settings.java_settings.min_mb.min(count);
                    }
                },
                JavaMsg::OptimizedDefaults(t) => inst.settings.java_settings.optimized_defaults = t,
                JavaMsg::Term(t) => inst.settings.java_settings.spawn_term = t,
                JavaMsg::JavaArgEditor(action) => self.custom_java_args.perform(action),
                JavaMsg::JavaPicker(JavaPickerMsg::Visible(t)) => self.java_picker.open = t,
                JavaMsg::JavaPicker(JavaPickerMsg::Input(s)) => self.java_picker.search = s,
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
                LaunchOptions::MangoHud(t) => {
                    if let Some(settings) = inst.settings.linux_settings.as_mut() {
                        settings.mangohud = t;
                    }
                }
                LaunchOptions::Gamemode(t) => {
                    if let Some(settings) = inst.settings.linux_settings.as_mut() {
                        settings.gamemode = t;
                    }
                }
            },
            InstanceConfMsg::OpenMinecraftFolder => {
                let _ = open::that_in_background(inst.path.join(MINECRAFT_DIR));
            }
            InstanceConfMsg::Delete(dmsg) => {
                if let InstanceDeleteMsg::Confirm = dmsg {
                    let now = time::Instant::now();

                    if !self.delete.is_animating(now) && !self.delete.value() {
                        self.delete.go_mut(true, now);
                        return Action::none();
                    };

                    return Action::instruction(Event::Delete);
                }
            }
            InstanceConfMsg::Close => return Action::instruction(Event::Close),
            InstanceConfMsg::OpenModrinth(addon) => {
                return Action::instruction(Event::Modrinth(addon));
            }
            _ => {}
        }
        Action::none()
    }

    pub fn title(&self, inst: &Instance) -> String {
        fl!(
            "dynamic-title-instance-settings",
            name = inst.metadata.display_name.as_str()
        )
    }
}

impl App {
    pub(crate) fn instance_settings_handler(&mut self, msg: InstanceConfMsg) -> Task<Message> {
        match msg {
            InstanceConfMsg::Open(id) => {
                // attempt to find the custom args text. the issue is that we need a text editor state, so we cant just... forward the instance stuff directly
                let (java_arg_text, game_arg_text, width, height) = self
                    .cached_instances
                    .maybe_get()
                    .and_then(|c| c.get(&id))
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
                    instance_id: id,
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
                    self.dialog_errors.push(DialogError::InstanceSettings(err));
                }
            },
            InstanceConfMsg::Deleted(r) => match r {
                Ok(id) => {
                    if let InstanceLoadable::Loaded(ref mut cache) = self.cached_instances {
                        cache.shift_remove(&id);

                        for (i, (_, inst)) in cache.iter_mut().enumerate() {
                            inst.metadata.index = i as i32;
                            // data will be saved on app drop
                        }
                    }

                    self.toaster
                        .push(Toast::success(fl!("inst-delete-success")));
                }
                Err(err) => {
                    self.toaster
                        .push(Toast::error(fl!("inst-delete-fail", error = err)));
                }
            },
            InstanceConfMsg::Delete(InstanceDeleteMsg::Open(id)) => {
                self.menu = Menu::InstanceSettings(InstanceSettingsMenu {
                    instance_id: id,
                    page: InstConfPage::Delete,
                    ..InstanceSettingsMenu::default()
                })
            }
            _ => {
                let Menu::InstanceSettings(menu) = &mut self.menu else {
                    return Task::none();
                };

                let Some(instance) = self
                    .cached_instances
                    .maybe_get_mut()
                    .and_then(|c| c.get_mut(&menu.instance_id))
                else {
                    return Task::none();
                };

                let action = menu.update(msg, instance);

                let path = instance.path.clone();

                if let Some(event) = action.instruction {
                    let event_task = match event {
                        Event::Close => {
                            instance.settings.game_args = menu.custom_game_args.text();
                            instance.settings.java_settings.custom_args =
                                menu.custom_java_args.text();
                            let settings = instance.settings.clone();

                            self.menu = Menu::Instance;
                            Task::perform(
                                async move { settings.save(&path).map_err(Arc::new) },
                                |r| Message::InstanceConf(InstanceConfMsg::Saved(r)),
                            )
                        }
                        Event::Delete => {
                            // first update cached instances then actually delete the instance
                            let id = menu.instance_id;
                            self.menu = Menu::Instance;

                            Task::perform(
                                async move {
                                    std::fs::remove_dir_all(&path)
                                        .map(|()| id)
                                        .map_err(|e| format!("{e:#}"))
                                },
                                |r| Message::InstanceConf(InstanceConfMsg::Deleted(r)),
                            )
                        }
                        Event::Modrinth(addon) => {
                            let settings = instance.settings.clone();
                            let (state, task) = ModrinthState::new(
                                &instance,
                                menu.instance_id,
                                addon,
                                &mut self.cached_modrinth_categories,
                            );

                            self.menu = Menu::Rinth(state);
                            Task::batch([
                                Task::perform(
                                    async move { settings.save(&path).map_err(Arc::new) },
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
        Task::none()
    }
}
