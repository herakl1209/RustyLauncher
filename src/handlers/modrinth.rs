use iced::{
    Task, task,
    widget::{self, image},
};
use iced_toaster::error_toast;
use sweeten::scrollable::RelativeOffset;

use crate::modrinth::ModrinthProject;
use crate::{
    App, Menu, Message, fl,
    handlers::instance_settings::{InstConfAddon, InstanceConfMsg},
    instances::{Instance, Loader},
    modrinth::{
        self, ModrinthCategoryUnit, ModrinthProjectType, ModrinthSearchHit, ModrinthSearchIndex,
    },
};
use std::collections::HashSet;
use std::{collections::HashMap, path::PathBuf};

pub(crate) struct ModrinthState {
    pub page: u16,
    pub total_pages: Option<u16>,
    pub list: Option<Vec<ModrinthSearchHit>>,
    pub categories: HashMap<ModrinthProjectType, Vec<ModrinthCategoryUnit>>,
    pub category_type: Vec<ModrinthCategoryUnit>,
    pub category_search: String,
    pub project_type: ModrinthProjectType,
    pub search: String,
    pub reqwest_client: reqwest::Client,
    pub icon_cache: HashMap<String, image::Handle>,
    pub visible_icons: HashSet<String>,
    pub loading_icons: HashMap<String, task::Handle>, // handle to cancel the task in FLIGHT
    pub show_amount: u8,
    pub index: ModrinthSearchIndex,
    pub selected_instance: PathBuf,
    pub show_unsupported: bool,
    pub list_scrollable_id: widget::Id,
    pub search_error: Option<String>,
    pub category_error: Option<String>,
    pub project_error: Option<String>,
    pub research_handle: Option<task::Handle>,
    pub selected_project: Option<String>, // project id
    pub cached_projects: HashMap<String, ModrinthProject>,
    pub link_dialog: Option<String>,
}

pub const PAGE_OPTIONS: [u8; 3] = [10, 50, 100];

#[derive(Debug, Clone)]
enum ErrorFrom {
    Category,
    Search,
    Icon,
    Project,
}

#[derive(Debug, Clone)]
pub(crate) enum ModrinthMsg {
    Page(u16),
    ProjectType(ModrinthProjectType),
    UpdateCategories {
        project_type: ModrinthProjectType,
        category_units: Vec<ModrinthCategoryUnit>,
    },
    Error {
        from: ErrorFrom,
        err: String,
    },
    SetCategoryType(ModrinthCategoryUnit),
    CategorySearch(String),
    FetchedList {
        list: Vec<ModrinthSearchHit>,
        total_hits: u64,
        page: u16,
    },
    SearchInput(String),
    Search,
    ImageLoaded {
        url: String,
        handle: image::Handle,
    },
    ImageVisible(String),
    ImageInvisible(String),
    ShowAmount(u8),
    Index(ModrinthSearchIndex),
    ShowUnsupported(bool),
    ProjectLoaded {
        id: String,
        project: ModrinthProject,
    },
    ProjectSelected(Option<String>), // By making it an Option, we can effectively deselect.
    LinkDialog(Option<String>),
    LinkOpen,
    Close,
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Close,
}

impl ModrinthState {
    pub fn new(instance: &Instance, addon: InstConfAddon) -> (Self, Task<ModrinthMsg>) {
        let path = instance.path.clone();

        let mut state = Self {
            page: 1,
            total_pages: None,
            list: None,
            categories: HashMap::new(),
            project_type: match addon {
                InstConfAddon::Mods => ModrinthProjectType::Mod,
                InstConfAddon::Resourcepacks => ModrinthProjectType::Resourcepack,
                InstConfAddon::Shaderpacks => ModrinthProjectType::Shader,
            },
            search: "".to_string(),
            category_search: "".to_string(),
            category_type: Vec::new(),
            reqwest_client: reqwest::Client::builder()
                .user_agent("RustyLauncher/0.0.0")
                .build()
                .unwrap(),
            icon_cache: HashMap::new(),
            visible_icons: HashSet::new(),
            loading_icons: HashMap::new(),
            show_amount: 10,
            index: ModrinthSearchIndex::Downloads,
            selected_instance: path,
            show_unsupported: false,
            list_scrollable_id: widget::Id::unique(),
            search_error: None,
            category_error: None,
            project_error: None,
            research_handle: None,
            selected_project: None,
            cached_projects: HashMap::new(),
            link_dialog: None,
        };

        let search_task = state.search_task(instance);
        let category_task = state.category_task();

        (state, Task::batch([search_task, category_task]))
    }

    fn search_task(&mut self, held_instance: &Instance) -> Task<ModrinthMsg> {
        let query_clone = self.search.clone();
        let client_clone = self.reqwest_client.clone();
        let page_clone = self.page;
        let project_clone = self.project_type;
        let show_amount = self.show_amount;

        let offset = (self.page - 1) as u32 * self.show_amount as u32;
        let categories = self.category_type.clone();

        let loader = held_instance.metadata.install.loader();
        let version = held_instance.metadata.version.clone();
        let show_unsupported = self.show_unsupported;
        let index = self.index;

        self.list = None;
        self.search_error = None;

        if let Some(handle) = self.research_handle.take()
            && !handle.is_aborted()
        {
            handle.abort();
        }

        let (task, handle) = Task::perform(
            async move {
                let r = modrinth::search(
                    (!query_clone.is_empty()).then(|| query_clone.as_str()),
                    offset,
                    show_amount,
                    categories,
                    Some(project_clone),
                    (loader != Loader::Vanilla
                        && (project_clone == ModrinthProjectType::Mod
                            || project_clone == ModrinthProjectType::Modpack))
                        .then(|| loader),
                    (!show_unsupported).then(|| version),
                    index,
                    &client_clone,
                )
                .await
                .map_err(|e| e.to_string());
                (r, page_clone)
            },
            |(r, page)| match r {
                Ok(content) => ModrinthMsg::FetchedList {
                    page: page,
                    list: content.hits,
                    total_hits: content.total_hits,
                },
                Err(e) => {
                    spdlog::error!("failed to search Modrinth: {:?}", e);
                    ModrinthMsg::Error {
                        from: ErrorFrom::Search,
                        err: e,
                    }
                }
            },
        )
        .abortable();
        self.research_handle = Some(handle);

        task
    }

    fn category_task(&mut self) -> Task<ModrinthMsg> {
        let project_clone = self.project_type;
        let client_clone = self.reqwest_client.clone();

        self.category_error = None;

        Task::future(async move {
            let r = modrinth::categories(project_clone, &client_clone)
                .await
                .map_err(|e| e.to_string());
            (project_clone, r)
        })
        .map(|(project_type, result)| match result {
            Ok(stuff) => ModrinthMsg::UpdateCategories {
                project_type,
                category_units: stuff,
            },
            Err(e) => {
                spdlog::error!("failed to fetch available Modrinth categories: {:?}", e);
                ModrinthMsg::Error {
                    from: ErrorFrom::Category,
                    err: e,
                }
            }
        })
    }

    pub fn update<'a>(
        &mut self,
        msg: ModrinthMsg,
        held_instance: &Instance,
        toaster: &mut iced_toaster::Toaster<Message>,
    ) -> (Task<ModrinthMsg>, Option<Event>) {
        match msg {
            ModrinthMsg::Page(page) => {
                self.page = page;
                return (self.search_task(held_instance), None);
            }
            ModrinthMsg::ProjectType(kind) => {
                if kind == self.project_type {
                    return (Task::none(), None); // NO SPAM
                };

                self.project_type = kind;

                // clear all projects
                self.selected_project = None;
                self.cached_projects.clear();

                self.category_type = Vec::new();
                self.icon_cache.clear();
                self.page = 1;

                let search_task = self.search_task(held_instance);

                // Check if the categories for the said project type are missing.
                if !self.categories.contains_key(&self.project_type) {
                    return (Task::batch([search_task, self.category_task()]), None);
                }

                return (search_task, None);
            }
            ModrinthMsg::UpdateCategories {
                project_type,
                category_units,
            } => {
                self.categories.insert(project_type, category_units);
            }
            ModrinthMsg::SetCategoryType(kind) => {
                if self.category_type.contains(&kind) {
                    self.category_type.retain(|a| a != &kind);
                } else {
                    self.category_type.push(kind);
                }
                return (self.search_task(held_instance), None);
            }
            ModrinthMsg::SearchInput(s) => {
                self.search = s;
            }
            ModrinthMsg::Search => return (self.search_task(held_instance), None),
            ModrinthMsg::CategorySearch(s) => self.category_search = s.to_lowercase(),
            ModrinthMsg::FetchedList {
                list,
                page,
                total_hits,
            } => {
                if self.page != page {
                    // Return if the we already went to the next page.
                    return (Task::none(), None);
                };

                self.visible_icons.clear();
                self.loading_icons.clear();

                if total_hits == 0 {
                    // if empty, return this...

                    self.list = Some(vec![]);
                    self.total_pages = Some(1);
                    self.page = 1;
                    return (Task::none(), None);
                }

                let calculated_pages = (total_hits as f32 / self.show_amount as f32).ceil() as u16;
                self.total_pages = Some(calculated_pages);

                if self.page > calculated_pages {
                    // Research if page is empty.
                    self.page = calculated_pages;
                    return (self.search_task(held_instance), None);
                }

                self.list = Some(list);

                return (
                    widget::operation::snap_to(
                        self.list_scrollable_id.clone(),
                        RelativeOffset::START,
                    ),
                    None,
                );
            }
            ModrinthMsg::ImageLoaded { url, handle } => {
                self.visible_icons.insert(url.clone());
                self.icon_cache.insert(url, handle);
            }
            ModrinthMsg::ImageVisible(url) => {
                if self.icon_cache.contains_key(&url) {
                    // just add it to the visible ones
                    self.visible_icons.insert(url);
                    return (Task::none(), None);
                };

                // check if the loading is in progress, fire a task if not
                if self.loading_icons.contains_key(&url) {
                    return (Task::none(), None);
                };

                let url_clone = url.clone();
                let reqwest_clone = self.reqwest_client.clone();

                let (task, mut handle) = Task::perform(
                    async move {
                        let r = modrinth::fetch_icon(&url_clone, &reqwest_clone)
                            .await
                            .map_err(|e| e.to_string());
                        (r, url_clone)
                    },
                    |(r, url)| match r {
                        Ok(handle) => ModrinthMsg::ImageLoaded { url, handle },
                        Err(e) => {
                            spdlog::error!("failed to fetch icon from Modrinth's CDN: {:?}", e);
                            ModrinthMsg::Error {
                                from: ErrorFrom::Icon,
                                err: e,
                            }
                        }
                    },
                )
                .abortable();

                handle = handle.abort_on_drop();

                self.loading_icons.insert(url, handle);

                return (task, None);
            }
            ModrinthMsg::ImageInvisible(url) => {
                self.loading_icons.remove(&url); // aborts it automatically. see abort_on_drop()
                self.visible_icons.remove(&url);
            }
            ModrinthMsg::Error { from, err } => match from {
                ErrorFrom::Category => self.category_error = Some(err),
                ErrorFrom::Search => self.search_error = Some(err),
                ErrorFrom::Icon => {
                    toaster.push(error_toast!(fl!("modrinth-icon-error-toast", error = err)));
                }
                ErrorFrom::Project => self.project_error = Some(err),
            },
            ModrinthMsg::ShowAmount(amount) => {
                self.show_amount = amount;
                return (self.search_task(held_instance), None);
            }
            ModrinthMsg::Index(index) => {
                self.index = index;
                return (self.search_task(held_instance), None);
            }
            ModrinthMsg::ShowUnsupported(show) => {
                self.show_unsupported = show;
                return (self.search_task(held_instance), None);
            }
            ModrinthMsg::ProjectSelected(opt) => {
                self.project_error = None;

                let task = if let Some(id) = opt.clone() {
                    let client = self.reqwest_client.clone();

                    // start fetching
                    Task::perform(
                        async move {
                            let r = modrinth::fetch_project(&id, &client)
                                .await
                                .map_err(|e| e.to_string());

                            (r, id)
                        },
                        |(r, id)| match r {
                            Ok(project) => ModrinthMsg::ProjectLoaded { id, project },
                            Err(e) => {
                                spdlog::error!("failed to load Modrinth project: {:?}", e);
                                ModrinthMsg::Error {
                                    from: ErrorFrom::Project,
                                    err: e,
                                }
                            }
                        },
                    )
                } else {
                    Task::none()
                };

                self.selected_project = opt;
                return (task, None);
            }
            ModrinthMsg::ProjectLoaded { id, project } => {
                self.cached_projects.insert(id, project);
            }
            ModrinthMsg::Close => {
                if let Some(handle) = self.research_handle.take()
                    && !handle.is_aborted()
                {
                    handle.abort()
                };

                // abort all icon load handles
                for (_, handle) in self.loading_icons.iter() {
                    if !handle.is_aborted() {
                        handle.abort()
                    }
                }

                return (Task::none(), Some(Event::Close));
            }
            ModrinthMsg::LinkDialog(link) => {
                self.link_dialog = link;
            }
            ModrinthMsg::LinkOpen => {
                if let Some(link) = self.link_dialog.take() {
                    let _ = open::that(&link);
                }
            }
        };

        (Task::none(), None)
    }
}

impl App {
    pub(crate) fn handle_modrinth_message(&mut self, msg: ModrinthMsg) -> Task<Message> {
        let Menu::Rinth(ref mut state) = self.menu else {
            spdlog::warn!("no Modrinth state found :(");
            return Task::none();
        };

        let Some(inst) = self
            .cached_instances
            .as_ref()
            .and_then(|cache| cache.iter().find(|a| a.path == state.selected_instance))
        else {
            spdlog::warn!("instance selected in Modrinth state is missing :(");
            return Task::none();
        };

        let (task, event) = state.update(msg, inst, &mut self.toaster);

        if let Some(event) = event {
            let additional_task = match event {
                Event::Close => Task::done(Message::InstanceConf(InstanceConfMsg::Open(
                    state.selected_instance.clone(),
                ))),
            };

            Task::batch([additional_task, task.map(Message::ModrinthMsg)])
        } else {
            task.map(Message::ModrinthMsg)
        }
    }
}
