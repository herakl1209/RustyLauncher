use std::path::PathBuf;

use iced::{Animation, Task, animation::Easing, time};
use iced_toaster::{error_toast, success_toast};

use crate::{App, Menu, Message, fl, instances::Instance, jarva::JavaMsg, jarva::JavaRam};

#[derive(Debug, Clone)]
pub(crate) enum InstConfPage {
    Java,
    Addons(InstConfAddon), // serves as basically the entire mods, shaderpacks, resourcepacks entry,
    Delete,
}

#[derive(Debug, Clone, Copy)]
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
pub(crate) enum InstanceConfMsg {
    Open(PathBuf),
    Java(JavaMsg),
    Page(InstConfPage),
    Delete(InstanceDeleteMsg),
    Close,
    Saved(Result<(), String>),
    Deleted(Result<PathBuf, String>),
}

pub(crate) struct InstanceSettingsMenu {
    pub target: PathBuf,
    pub page: InstConfPage,
    pub delete: Animation<bool>,
}

impl Default for InstanceSettingsMenu {
    fn default() -> Self {
        Self {
            target: PathBuf::new(),
            page: InstConfPage::Java,
            delete: Animation::new(false).duration(time::Duration::from_secs(3)),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Close,
    Delete,
}

impl InstanceSettingsMenu {
    pub fn update(
        &mut self,
        msg: InstanceConfMsg,
        inst: &mut Instance,
    ) -> (Task<Message>, Option<Event>) {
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
            },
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
            _ => {}
        }
        return (Task::none(), None);
    }
}

impl App {
    pub(crate) fn instance_settings_handler(&mut self, msg: InstanceConfMsg) -> Task<Message> {
        match msg {
            InstanceConfMsg::Open(target) => {
                self.menu = Menu::InstanceSettings(InstanceSettingsMenu {
                    target,
                    page: InstConfPage::Java,
                    delete: Animation::new(false)
                        .duration(time::Duration::from_secs(3))
                        .easing(Easing::Linear),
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
                    };
                    return Task::batch([task, event_task]);
                } else {
                    return task;
                }
            }
        }
        return Task::none();
    }
}
