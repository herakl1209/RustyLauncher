use crate::{
    App, Menu, Message,
    action::Action,
    handlers::instance_settings::{InstConfAddon, InstanceConfMsg},
    instances::{Instance, Loader},
    modrinth::{
        self, ModrinthCategoryUnit, ModrinthError, ModrinthProject, ModrinthProjectType,
        ModrinthSearchHit, ModrinthSearchIndex, ModrinthSearchResult, ModrinthVersion,
    },
};
use iced::{
    Task, task,
    widget::{self, combo_box, image, markdown},
};
use iced_toaster::error_toast;
use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    path::PathBuf,
    sync::Arc,
};
use sweeten::scrollable::RelativeOffset;

type ModrinthTaskResult<T> = Result<T, Arc<ModrinthError>>;

// smol Loadable enum to make everything easier to read
pub enum Loadable<T, E = Arc<ModrinthError>> {
    Loading,
    Loaded(T),
    Failed(E),
}

pub struct SelectedProject {
    pub id: String,
    pub chosen_version: Option<ModrinthVersion>,
}

pub(crate) struct ModrinthState {
    pub page: u16,
    pub total_pages: Option<u16>,
    pub list: Loadable<Vec<ModrinthSearchHit>>,
    pub categories: HashMap<ModrinthProjectType, Loadable<Vec<ModrinthCategoryUnit>>>,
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
    pub research_handle: Option<task::Handle>,
    pub selected_project: Option<SelectedProject>,
    pub cached_projects: HashMap<String, Loadable<ModrinthProject>>,
    pub cached_project_versions: HashMap<String, Loadable<combo_box::State<ModrinthVersion>>>,
    pub queue: HashMap<String, ModrinthVersion>, // indexed by the Project ID with the chosen Version. the ID is used PURELY for indexation here since we can't rely much on the cache; so, the "names" of the versions are used for display
    pub link_dialog: Option<String>,
}

pub const PAGE_OPTIONS: [u8; 6] = [5, 10, 15, 20, 50, 100];

#[derive(Debug, Clone)]
pub(crate) enum ModrinthMsg {
    Page(u16),
    ProjectType(ModrinthProjectType),
    UpdateCategories {
        project_type: ModrinthProjectType,
        data: ModrinthTaskResult<Vec<ModrinthCategoryUnit>>,
    },
    SetCategoryType(ModrinthCategoryUnit),
    CategorySearch(String),
    FetchedList {
        page: u16,
        data: ModrinthTaskResult<ModrinthSearchResult>,
    },
    SearchInput(String),
    Search,
    ImageLoaded {
        url: String,
        data: ModrinthTaskResult<image::Handle>,
    },
    ImageVisible(String),
    ImageInvisible(String),
    ShowAmount(u8),
    Index(ModrinthSearchIndex),
    ShowUnsupported(bool),
    ProjectLoaded {
        id: String,
        data: ModrinthTaskResult<ModrinthProject>,
    },
    ProjectVersionsLoaded {
        id: String,
        data: ModrinthTaskResult<Vec<ModrinthVersion>>,
    },
    ProjectSelected(Option<String>), // By making it an Option, we can effectively deselect.
    ProjectVersionSelected(ModrinthVersion),
    ToggleProject,
    LinkDialog(Option<markdown::Uri>),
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
            list: Loadable::Loading,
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
            research_handle: None,
            selected_project: None,
            cached_projects: HashMap::new(),
            cached_project_versions: HashMap::new(),
            queue: HashMap::new(),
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

        self.list = Loadable::Loading;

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
                .map_err(Arc::new);
                (r, page_clone)
            },
            |(r, page)| ModrinthMsg::FetchedList { page, data: r },
        )
        .abortable();
        self.research_handle = Some(handle);

        task
    }

    fn category_task(&mut self) -> Task<ModrinthMsg> {
        let project_clone = self.project_type;
        let client_clone = self.reqwest_client.clone();

        self.categories.insert(project_clone, Loadable::Loading);

        Task::perform(
            async move {
                let r = modrinth::categories(project_clone, &client_clone)
                    .await
                    .map_err(Arc::new);
                (project_clone, r)
            },
            |(project_type, result)| ModrinthMsg::UpdateCategories {
                project_type,
                data: result,
            },
        )
    }

    pub fn update<'a>(
        &mut self,
        msg: ModrinthMsg,
        held_instance: &Instance,
        toaster: &mut iced_toaster::Toaster<Message>,
    ) -> Action<Event, ModrinthMsg> {
        match msg {
            ModrinthMsg::Page(page) => {
                self.page = page;
                return Action::task(self.search_task(held_instance));
            }
            ModrinthMsg::ProjectType(kind) => {
                if kind == self.project_type {
                    return Action::none(); // NO SPAM
                };

                self.project_type = kind;

                // clear all projects
                self.selected_project = None;
                self.cached_projects.clear();
                self.cached_project_versions.clear();

                self.category_type = Vec::new();
                self.icon_cache.clear();
                self.page = 1;

                let search_task = self.search_task(held_instance);

                // Check if the categories for the said project type are missing.
                if !self.categories.contains_key(&self.project_type) {
                    return Action::task(Task::batch([search_task, self.category_task()]));
                }

                return Action::task(search_task);
            }
            ModrinthMsg::UpdateCategories { project_type, data } => match data {
                Ok(categories) => {
                    self.categories
                        .insert(project_type, Loadable::Loaded(categories));
                }
                Err(e) => {
                    spdlog::error!("failed to load Modrinth categories: {:?}", e);
                    self.categories.insert(project_type, Loadable::Failed(e));
                }
            },
            ModrinthMsg::SetCategoryType(kind) => {
                if self.category_type.contains(&kind) {
                    self.category_type.retain(|a| a != &kind);
                } else {
                    self.category_type.push(kind);
                }
                return Action::task(self.search_task(held_instance));
            }
            ModrinthMsg::SearchInput(s) => {
                self.search = s;
            }
            ModrinthMsg::Search => return Action::task(self.search_task(held_instance)),
            ModrinthMsg::CategorySearch(s) => self.category_search = s.to_lowercase(),
            ModrinthMsg::FetchedList { page, data } => {
                if self.page != page {
                    // we already skipped these search results
                    return Action::none();
                };

                self.visible_icons.clear();
                self.loading_icons.clear();

                match data {
                    Ok(results) => {
                        if results.total_hits == 0 {
                            self.list = Loadable::Loaded(Vec::new());
                            self.total_pages = Some(1);
                            self.page = 1;
                            return Action::none();
                        }

                        let calculated_pages =
                            (results.total_hits as f32 / self.show_amount as f32).ceil() as u16;
                        self.total_pages = Some(calculated_pages);

                        if self.page > calculated_pages {
                            self.page = calculated_pages;
                            return Action::task(self.search_task(held_instance));
                        };

                        self.list = Loadable::Loaded(results.hits);

                        return Action::task(widget::operation::snap_to(
                            self.list_scrollable_id.clone(),
                            RelativeOffset::START,
                        ));
                    }
                    Err(e) => {
                        spdlog::error!("failed to search Modrinth: {:?}", e);
                        self.list = Loadable::Failed(e);
                    }
                }
            }
            ModrinthMsg::ImageLoaded { url, data } => {
                self.visible_icons.insert(url.clone());
                match data {
                    Ok(handle) => {
                        self.icon_cache.insert(url, handle);
                    }
                    Err(e) => {
                        spdlog::error!("failed to fetch icon from Modrinth's CDN: {:?}", e);
                        toaster.push(error_toast!(e.to_string()));
                    }
                }
            }
            ModrinthMsg::ImageVisible(url) => {
                if self.icon_cache.contains_key(&url) {
                    // just add it to the visible ones
                    self.visible_icons.insert(url);
                    return Action::none();
                };

                // check if the loading is in progress, fire a task if not
                if self.loading_icons.contains_key(&url) {
                    return Action::none();
                };

                let url_clone = url.clone();
                let reqwest_clone = self.reqwest_client.clone();

                let (task, mut handle) = Task::perform(
                    async move {
                        let r = modrinth::fetch_icon(&url_clone, &reqwest_clone)
                            .await
                            .map_err(Arc::new);
                        (r, url_clone)
                    },
                    |(data, url)| ModrinthMsg::ImageLoaded { url, data },
                )
                .abortable();

                handle = handle.abort_on_drop();

                self.loading_icons.insert(url, handle);

                return Action::task(task);
            }
            ModrinthMsg::ImageInvisible(url) => {
                self.loading_icons.remove(&url); // aborts it automatically. see abort_on_drop()
                self.visible_icons.remove(&url);
            }
            ModrinthMsg::ShowAmount(amount) => {
                self.show_amount = amount;
                return Action::task(self.search_task(held_instance));
            }
            ModrinthMsg::Index(index) => {
                self.index = index;
                return Action::task(self.search_task(held_instance));
            }
            ModrinthMsg::ShowUnsupported(show) => {
                self.show_unsupported = show;
                return Action::task(self.search_task(held_instance));
            }
            ModrinthMsg::ProjectSelected(opt) => {
                if let Some(id) = opt {
                    let project_task: Task<ModrinthMsg> = match self.cached_projects.get(&id) {
                        None | Some(Loadable::Failed(_)) => {
                            let client = self.reqwest_client.clone();
                            let id_clone = id.clone();

                            self.cached_projects.insert(id.clone(), Loadable::Loading);

                            Task::perform(
                                async move {
                                    let r = modrinth::fetch_project(&id_clone, &client)
                                        .await
                                        .map_err(Arc::new);

                                    (r, id_clone)
                                },
                                |(data, id)| ModrinthMsg::ProjectLoaded { id, data },
                            )
                        }
                        _ => Task::none(),
                    };

                    let project_version_task: Task<ModrinthMsg> =
                        match self.cached_project_versions.get(&id) {
                            None | Some(Loadable::Failed(_)) => {
                                let client = self.reqwest_client.clone();
                                let id_clone = id.clone();

                                // fyi, due to loader check logic the user can NEVER be in the Mod category when they're in vanilla (hopefully) so this works
                                let loader = (self.project_type == ModrinthProjectType::Mod)
                                    .then(|| held_instance.metadata.install.loader());
                                let game_version = (!self.show_unsupported)
                                    .then(|| held_instance.metadata.version.clone());

                                self.cached_project_versions
                                    .insert(id.clone(), Loadable::Loading);

                                Task::perform(
                                    async move {
                                        let r = modrinth::fetch_versions(
                                            &id_clone,
                                            loader,
                                            game_version,
                                            &client,
                                        )
                                        .await
                                        .map_err(Arc::new);
                                        (r, id_clone)
                                    },
                                    |(data, id)| ModrinthMsg::ProjectVersionsLoaded { id, data },
                                )
                            }
                            _ => Task::none(),
                        };

                    self.selected_project = Some(SelectedProject {
                        id,
                        chosen_version: None,
                    });

                    return Action::task(Task::batch([project_task, project_version_task]));
                } else {
                    self.selected_project = None;
                }
            }
            ModrinthMsg::ProjectLoaded { id, data } => match data {
                Ok(project) => {
                    self.cached_projects.insert(id, Loadable::Loaded(project));
                }
                Err(e) => {
                    spdlog::error!("failed to load Modrinth project: {:?}", e);
                    self.cached_projects.insert(id, Loadable::Failed(e));
                }
            },
            ModrinthMsg::ProjectVersionsLoaded { id, data } => match data {
                Ok(versions) => {
                    self.cached_project_versions
                        .insert(id, Loadable::Loaded(combo_box::State::new(versions)));
                }
                Err(e) => {
                    spdlog::error!("failed to load Modrinth project versions: {:?}", e);
                    self.cached_project_versions.insert(id, Loadable::Failed(e));
                }
            },
            ModrinthMsg::ProjectVersionSelected(ver) => {
                if let Some(project) = self.selected_project.as_mut() {
                    project.chosen_version = Some(ver);
                }
            }
            ModrinthMsg::ToggleProject => {
                let Some(project) = self.selected_project.as_mut() else {
                    return Action::none();
                };

                match self.queue.entry(project.id.clone()) {
                    Entry::Occupied(e) => {
                        e.remove();
                    }
                    Entry::Vacant(e) => {
                        if let Some(version) = project.chosen_version.take() {
                            e.insert(version);
                        }
                    }
                }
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

                return Action::instruction(Event::Close);
            }
            ModrinthMsg::LinkDialog(link) => {
                self.link_dialog = link;
            }
            ModrinthMsg::LinkOpen => {
                if let Some(link) = self.link_dialog.take() {
                    let _ = open::that_detached(&link);
                }
            }
        };

        Action::none()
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

        let action = state.update(msg, inst, &mut self.toaster);

        if let Some(event) = action.instruction {
            let event_task = match event {
                Event::Close => Task::done(Message::InstanceConf(InstanceConfMsg::Open(
                    inst.path.clone(),
                ))),
            };

            return action.task.map(Message::ModrinthMsg).chain(event_task);
        };

        action.task.map(Message::ModrinthMsg)
    }
}
