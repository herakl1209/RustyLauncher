use std::{path::PathBuf, process::Stdio};

use iced::{Animation, Task, animation::Easing, time, widget::text_editor};
use iced_toaster::{error_toast, success_toast};

use crate::{
    App, Menu, Message, fl,
    handlers::modrinth::ModrinthState,
    instances::Instance,
    jarva::{JavaAdvancedMsg, JavaInstall, JavaMsg, JavaRam},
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

pub(crate) struct InstanceSettingsMenu {
    pub target: PathBuf,
    pub page: InstConfPage,
    pub delete: Animation<bool>,
    pub java_state: JavaState,
    pub custom_java_args: text_editor::Content,
    pub custom_game_args: text_editor::Content,
    pub window_width: String,
    pub window_height: String,
}

#[derive(Default)]
pub(crate) struct JavaState {
    pub entered: String,
    pub check: Option<&'static str>, // this is the key we show to the user upon checking ;)
}

impl Default for InstanceSettingsMenu {
    fn default() -> Self {
        Self {
            target: PathBuf::new(),
            page: InstConfPage::Java,
            delete: Animation::new(false).duration(time::Duration::from_secs(3)),
            java_state: JavaState::default(),
            custom_java_args: text_editor::Content::new(),
            custom_game_args: text_editor::Content::new(),
            window_width: String::new(),
            window_height: String::new(),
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
    ) -> (Task<InstanceConfMsg>, Option<Event>) {
        match msg {
            InstanceConfMsg::Page(page) => {
                self.page = page;
            }
            InstanceConfMsg::Java(jmsg) => match jmsg {
                JavaMsg::JavaChange(install) => {
                    self.java_state.entered = install.java_bin.to_string_lossy().into_owned();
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
                JavaMsg::Checker(adv) => match adv {
                    JavaAdvancedMsg::EnterPath(s) => self.java_state.entered = s,
                    JavaAdvancedMsg::CheckPath => {
                        let path = PathBuf::from(&self.java_state.entered);

                        if !path.exists() {
                            self.java_state.check = Some("pathnone".into());
                            return (Task::none(), None);
                        };

                        let path_clone = path.clone();

                        return (
                            Task::perform(
                                async move {
                                    (
                                        path_clone,
                                        tokio::process::Command::new(path)
                                            .arg("-version")
                                            .stdout(Stdio::null())
                                            .stderr(Stdio::null())
                                            .status()
                                            .await
                                            .map_err(|e| format!("{e:#}")),
                                    )
                                },
                                |r| {
                                    InstanceConfMsg::Java(JavaMsg::Checker(
                                        JavaAdvancedMsg::CheckResults {
                                            path: r.0,
                                            results: r.1,
                                        },
                                    ))
                                },
                            ),
                            None,
                        );
                    }
                    JavaAdvancedMsg::CheckResults { path, results } => match results {
                        Ok(code) => {
                            if code.success() {
                                self.java_state.check = Some("success");
                                // We can leave a lot of these fields blank, because if a JavaInstall is set major isn't checked, and nothing else is except the java_bin!
                                inst.settings.java_install = Some(JavaInstall {
                                    home: PathBuf::new(),
                                    java_bin: path,
                                    version: "Unknown".into(),
                                    major: 0,
                                    vendor: "Unknown".into(),
                                });
                            } else {
                                self.java_state.check = Some("invalid");
                            }
                        }
                        Err(e) => {
                            spdlog::error!("failed to spawn java -version process: {:?}", e);
                            self.java_state.check = Some("unknown");
                        }
                    },
                },
            },
            InstanceConfMsg::LaunchOptions(lmsg) => match lmsg {
                LaunchOptions::Width(w) => {
                    if let Ok(parsed) = w.parse::<u32>() {
                        inst.settings.window_settings.width = parsed;
                    }

                    self.window_width = w;
                }
                LaunchOptions::Height(h) => {
                    if let Ok(parsed) = h.parse::<u32>() {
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
                let _ = open::that(inst.path.join(".minecraft"));
            }
            InstanceConfMsg::Delete(dmsg) => match dmsg {
                InstanceDeleteMsg::Confirm => {
                    // check animation state, dispatch based on...
                    let now = time::Instant::now();

                    if !self.delete.is_animating(now) && !self.delete.value() {
                        self.delete.go_mut(true, now);
                        return (Task::none(), None);
                    }

                    return (Task::none(), Some(Event::Delete));
                }
                _ => {}
            },
            InstanceConfMsg::Close => return (Task::none(), Some(Event::Close)),
            InstanceConfMsg::OpenModrinth(addon) => {
                return (Task::none(), Some(Event::Modrinth(addon)));
            }
            _ => {}
        }
        return (Task::none(), None);
    }
}

impl App {
    pub(crate) fn instance_settings_handler(&mut self, msg: InstanceConfMsg) -> Task<Message> {
        match msg {
            InstanceConfMsg::Open(target) => {
                // attempt to find the custom args text. the issue is that we need a text editor state, so we cant just... forward the instance stuff directly
                let (java_arg_text, game_arg_text, width, height) = self
                    .cached_instances
                    .as_ref()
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
                    page: InstConfPage::Java,
                    delete: Animation::new(false)
                        .duration(time::Duration::from_secs(3))
                        .easing(Easing::Linear),
                    java_state: JavaState::default(),
                    custom_java_args: text_editor::Content::with_text(&java_arg_text),
                    custom_game_args: text_editor::Content::with_text(&game_arg_text),
                    window_width: width,
                    window_height: height,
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
                    if let Some(cache) = self.cached_instances.as_mut() {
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
                    delete: Animation::new(false)
                        .duration(time::Duration::from_secs(3))
                        .easing(Easing::Linear),
                    java_state: JavaState::default(),
                    custom_java_args: text_editor::Content::new(),
                    custom_game_args: text_editor::Content::new(),
                    window_width: String::new(),
                    window_height: String::new(),
                })
            }
            _ => {
                let Menu::InstanceSettings(menu) = &mut self.menu else {
                    return Task::none();
                };

                let path = menu.target.clone();

                let Some(inst) = self
                    .cached_instances
                    .as_mut()
                    .and_then(|cache| cache.iter_mut().find(|i| i.path == path))
                else {
                    return Task::none();
                };

                let (task, event) = menu.update(msg, inst);

                if let Some(event) = event {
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
                    return Task::batch([task.map(Message::InstanceConf), event_task]);
                } else {
                    return task.map(Message::InstanceConf);
                }
            }
        }
        return Task::none();
    }
}
