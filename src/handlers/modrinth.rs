use crate::{
    App, Menu, Message,
    action::Action,
    download_streamer, fl,
    handlers::{download_prep::PrepMessage, instance_settings::InstanceConfMsg},
    http_cache::{self, HttpIconCache, HttpIconCacheData, HttpIconCacheError, HttpIconCacheItem},
    instances::Instance,
    modrinth::{
        self, ModrinthCachedIcon, ModrinthCategoryUnit, ModrinthIconCache, ModrinthProject,
        ModrinthProjectType, ModrinthSearchHit, ModrinthSearchIndex, ModrinthSearchResult,
        ModrinthVersion, ModrinthVersionType, SearchConfig,
    },
    utils::GenericLoadable,
    widgets::toast::Toast,
};
use iced::{
    Task, task, time,
    widget::{combo_box, markdown},
};
use rustc_hash::{FxHashMap, FxHashSet};
use std::{
    collections::{HashMap, hash_map::Entry},
    path::Path,
    sync::Arc,
};

type ModrinthTaskResult<T> = Result<T, Arc<reqwest::Error>>;

// smol Loadable enum to make everything more explicit and store errors
pub type Loadable<T, E = Arc<reqwest::Error>> = GenericLoadable<T, E>;

pub struct SelectedProject {
    pub id: String,
    pub chosen_version: Option<ModrinthVersion>,
}

pub(crate) struct ModrinthState {
    pub page: u16,
    pub total_pages: Option<u16>,
    pub list: Loadable<Vec<ModrinthSearchHit>>,
    pub category_type: Vec<ModrinthCategoryUnit>,
    pub project_type: ModrinthProjectType,
    pub search: String,
    pub search_temperature: usize,
    pub reqwest_client: reqwest::Client,
    pub icon_cache: FxHashMap<String, ModrinthCachedIcon>,
    pub loading_icons: FxHashSet<String>,
    pub visible_projects: FxHashSet<usize>,
    pub show_amount: u8,
    pub index: ModrinthSearchIndex,
    pub instance_id: usize,
    pub show_unsupported: bool,
    pub list_scrollable_tree: iced_persistent::Tree, // to make sure that the scrollable doesn't reset with the project sidebar
    pub search_handle: Option<task::Handle>,
    pub selected_project: Option<SelectedProject>,
    pub cached_projects: HashMap<String, Loadable<ModrinthProject>>,
    pub cached_project_versions: HashMap<String, Loadable<combo_box::State<ModrinthVersion>>>,
    pub queue: HashMap<String, ModrinthVersion>, // indexed by the Project ID with the chosen Version. the ID is used PURELY for indexation here since we can't rely much on the cache; so, the "names" of the versions are used for display
    pub link_dialog: Option<String>,
}

pub const PAGE_OPTIONS: [u8; 6] = [5, 10, 15, 20, 50, 100];

#[derive(Debug, Clone)]
pub enum LinkMsg {
    Dialog(Option<markdown::Uri>),
    Open,
    AskToggle(bool),
}

#[derive(Debug, Clone)]
pub enum RetryMsg {
    Search,
    Categories,
    Project,
}

#[derive(Debug, Clone)]
pub(crate) enum ModrinthMsg {
    Page(u16),
    UpdateCategories(ModrinthTaskResult<Vec<ModrinthCategoryUnit>>),
    SelectCategory(ModrinthCategoryUnit),
    FetchedList {
        page: u16,
        data: ModrinthTaskResult<ModrinthSearchResult>,
    },
    SearchInput(String),
    Search,
    ImageLoaded {
        url: String,
        hash: String,
        data: Result<(ModrinthCachedIcon, Option<HttpIconCacheItem>), Arc<HttpIconCacheError>>,
    },
    ProjectPoppedIn(usize), // by item in Vec
    ProjectPoppedOut(usize),
    ShowAmount(u8),
    Index(ModrinthSearchIndex),
    ShowUnsupported(bool),
    UnsupportedDebounce(bool),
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
    Download,
    Link(LinkMsg),
    Retry(RetryMsg),
    Close,
}

#[derive(Debug, Clone)]
pub enum Event {
    Close,
    Download,
}

impl ModrinthState {
    pub fn new(
        instance: &Instance,
        instance_id: usize,
        project_type: ModrinthProjectType,
        category_cache: &mut Loadable<Vec<ModrinthCategoryUnit>>,
    ) -> (Self, Task<ModrinthMsg>) {
        let mut state = Self {
            page: 1,
            total_pages: None,
            list: Loadable::NotAsked,
            project_type,
            search: String::new(),
            search_temperature: 0,
            category_type: Vec::new(),
            reqwest_client: reqwest::Client::builder()
                .user_agent(format!("RustyLauncher/{}", env!("CARGO_PKG_VERSION")))
                .build()
                .unwrap(),
            icon_cache: FxHashMap::default(),
            loading_icons: FxHashSet::default(),
            visible_projects: FxHashSet::default(),
            show_amount: 10,
            index: ModrinthSearchIndex::Downloads,
            instance_id,
            show_unsupported: false,
            list_scrollable_tree: iced_persistent::Tree::default(),
            search_handle: None,
            selected_project: None,
            cached_projects: HashMap::new(),
            cached_project_versions: HashMap::new(),
            queue: HashMap::new(),
            link_dialog: None,
        };

        let search_task = state.search_task(instance);
        let category_task = if category_cache.not_asked() {
            state.category_task(category_cache)
        } else {
            Task::none()
        };

        (state, Task::batch([search_task, category_task]))
    }

    fn category_task(
        &mut self,
        category_cache: &mut Loadable<Vec<ModrinthCategoryUnit>>,
    ) -> Task<ModrinthMsg> {
        let client_clone = self.reqwest_client.clone();

        *category_cache = Loadable::Loading;

        Task::perform(
            async move { modrinth::categories(&client_clone).await.map_err(Arc::new) },
            ModrinthMsg::UpdateCategories,
        )
    }

    fn search_task(&mut self, held_instance: &Instance) -> Task<ModrinthMsg> {
        let query = self.search.clone();
        let client_clone = self.reqwest_client.clone();
        let page = self.page;
        let project_type = self.project_type;
        let show_amount = self.show_amount;

        let offset = (self.page - 1) as u32 * self.show_amount as u32;
        let categories = self.category_type.clone();

        let loader = held_instance.metadata.install.loader();
        let version = held_instance.metadata.version.clone();
        let show_unsupported = self.show_unsupported;
        let index = self.index;

        self.list = Loadable::Loading;

        if let Some(handle) = self.search_handle.take()
            && !handle.is_aborted()
        {
            handle.abort();
        }

        let (task, handle) = Task::perform(
            async move {
                let r = modrinth::search(
                    SearchConfig {
                        query: (!query.is_empty()).then_some(query),
                        offset,
                        limit: show_amount,
                        categories,
                        project_type: Some(project_type),
                        loader: matches!(
                            project_type,
                            ModrinthProjectType::Mod | ModrinthProjectType::Modpack
                        )
                        .then_some(loader),
                        version: (!show_unsupported).then_some(version),
                        index,
                    },
                    &client_clone,
                )
                .await
                .map_err(Arc::new);
                (r, page)
            },
            |(data, page)| ModrinthMsg::FetchedList { page, data },
        )
        .abortable();
        self.search_handle = Some(handle);

        task
    }

    fn project_task(&mut self, id: String) -> Task<ModrinthMsg> {
        let client = self.reqwest_client.clone();

        self.cached_projects.insert(id.clone(), Loadable::Loading);

        Task::perform(
            async move {
                let r = modrinth::fetch_project(&id, &client)
                    .await
                    .map_err(Arc::new);

                (r, id)
            },
            |(data, id)| ModrinthMsg::ProjectLoaded { id, data },
        )
    }

    fn project_version_task(&mut self, held_instance: &Instance, id: String) -> Task<ModrinthMsg> {
        let client_clone = self.reqwest_client.clone();

        let loader = (self.project_type == ModrinthProjectType::Mod)
            .then_some(held_instance.metadata.install.loader());
        let game_version =
            (!self.show_unsupported).then_some(held_instance.metadata.version.clone());

        self.cached_project_versions
            .insert(id.clone(), Loadable::Loading);

        Task::perform(
            async move {
                let r = modrinth::fetch_versions(&id, loader, game_version, &client_clone)
                    .await
                    .map_err(Arc::new);
                (r, id)
            },
            |(data, id)| ModrinthMsg::ProjectVersionsLoaded { id, data },
        )
    }

    pub fn update<'a>(
        &mut self,
        msg: ModrinthMsg,
        held_instance: &Instance,
        category_cache: &mut Loadable<Vec<ModrinthCategoryUnit>>,
        disk_icon_cache: &mut HttpIconCacheData,
        toaster: &mut Vec<Toast>,
        cache_path: &Path,
        no_link_dialog: &mut bool,
    ) -> Action<Event, ModrinthMsg> {
        match msg {
            ModrinthMsg::Page(page) => {
                self.page = page;

                if let Some(selected_project) = self.selected_project.as_ref()
                    && let Some(Loadable::Loaded(project_data)) =
                        self.cached_projects.get(&selected_project.id)
                    && let Some(icon_url) = project_data.icon_url.as_ref()
                {
                    self.icon_cache.retain(|u, _| u == icon_url);
                } else {
                    self.icon_cache.clear();
                };

                return Action::task(self.search_task(held_instance));
            }
            ModrinthMsg::UpdateCategories(data) => match data {
                Ok(categories) => {
                    *category_cache = Loadable::Loaded(categories);
                }
                Err(e) => {
                    spdlog::error!("failed to load Modrinth categories: {:?}", e);
                    *category_cache = Loadable::Failed(e);
                }
            },
            ModrinthMsg::SelectCategory(kind) => {
                if self.category_type.contains(&kind) {
                    self.category_type.retain(|a| a != &kind);
                } else {
                    self.category_type.push(kind);
                }

                self.search_temperature += 1;
                return Action::task(Task::perform(
                    tokio::time::sleep(time::milliseconds(500)),
                    |()| ModrinthMsg::Search,
                ));
            }
            ModrinthMsg::SearchInput(s) => {
                self.search = s;
                self.search_temperature += 1;

                return Action::task(Task::perform(tokio::time::sleep(time::seconds(1)), |()| {
                    ModrinthMsg::Search
                }));
            }
            ModrinthMsg::Search => {
                self.search_temperature = self.search_temperature.saturating_sub(1);

                if self.search_temperature == 0 {
                    return Action::task(self.search_task(held_instance));
                }
            }
            ModrinthMsg::FetchedList { page, data } => {
                if self.page != page {
                    // we already skipped these search results
                    return Action::none();
                };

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

                        self.list_scrollable_tree = iced_persistent::Tree::default();
                    }
                    Err(e) => {
                        spdlog::error!("failed to search Modrinth: {:?}", e);
                        self.list = Loadable::Failed(e);
                    }
                }
            }
            ModrinthMsg::ImageLoaded { url, hash, data } => {
                self.loading_icons.remove(&url);

                match data {
                    Ok((icon, None)) => {
                        self.icon_cache.insert(url, icon);
                    }
                    Ok((icon, Some(cached))) => {
                        self.icon_cache.insert(url, icon);

                        disk_icon_cache.0.insert(hash, cached);
                    }
                    Err(e) => {
                        spdlog::error!("failed to grab modrinth image: {:?}", e);
                        toaster.push(Toast::error(fl!(
                            "modrinth-icon-error-toast",
                            error = e.to_string()
                        )));
                    }
                }
            }
            ModrinthMsg::ProjectPoppedIn(idx) => {
                if let Loadable::Loaded(ref list) = self.list {
                    let Some(data) = list.get(idx) else {
                        return Action::none();
                    };

                    self.visible_projects.insert(idx);

                    // loading icons
                    if data.icon_url.is_empty() {
                        return Action::none();
                    };

                    if self.loading_icons.contains(&data.icon_url) {
                        return Action::none();
                    };

                    let icon_url = data.icon_url.clone();
                    let client = self.reqwest_client.clone();

                    let hash = ModrinthIconCache::hash(&icon_url);
                    let entry = disk_icon_cache.0.get(&hash).cloned();
                    let path = cache_path.join(format!("modrinth/{hash}"));

                    self.loading_icons.insert(icon_url.clone());

                    // task is no longer abortable, because with the new cache system that would possibly mean half written files on disk
                    return Action::task(Task::perform(
                        async move {
                            let r = ModrinthIconCache::get_icon(
                                http_cache::now(),
                                entry,
                                &path,
                                &client,
                                &icon_url,
                            )
                            .await
                            .map_err(Arc::new);
                            (r, hash, icon_url)
                        },
                        |(data, hash, url)| ModrinthMsg::ImageLoaded { url, hash, data },
                    ));
                }
            }
            ModrinthMsg::ProjectPoppedOut(idx) => {
                self.visible_projects.remove(&idx);
            }
            ModrinthMsg::ShowAmount(amount) => {
                self.page = 1;
                self.show_amount = amount;

                return Action::task(self.search_task(held_instance));
            }
            ModrinthMsg::Index(index) => {
                self.index = index;
                return Action::task(self.search_task(held_instance));
            }
            ModrinthMsg::ShowUnsupported(show) => {
                self.show_unsupported = show;

                return Action::task(Task::perform(
                    tokio::time::sleep(time::milliseconds(300)),
                    move |()| ModrinthMsg::UnsupportedDebounce(show),
                ));
            }
            ModrinthMsg::UnsupportedDebounce(show) => {
                if self.show_unsupported != show {
                    return Action::none();
                }

                let id = if let Some(project) = self.selected_project.as_mut() {
                    project.chosen_version = None;
                    Some(project.id.clone())
                } else {
                    None
                };

                let project_version_task = if let Some(id) = id {
                    self.project_version_task(held_instance, id)
                } else {
                    Task::none()
                };

                self.cached_project_versions.clear();

                return Action::task(Task::batch([
                    self.search_task(held_instance),
                    project_version_task,
                ]));
            }
            ModrinthMsg::ProjectSelected(opt) => {
                if let Some(id) = opt {
                    let project_task: Task<ModrinthMsg> = if self.cached_projects.get(&id).is_none()
                    {
                        self.project_task(id.clone())
                    } else {
                        Task::none()
                    };

                    let (project_version_task, chosen_version): (
                        Task<ModrinthMsg>,
                        Option<ModrinthVersion>,
                    ) = match self.cached_project_versions.get(&id) {
                        None | Some(Loadable::Failed(_)) => {
                            (self.project_version_task(held_instance, id.clone()), None)
                        }
                        Some(Loadable::Loaded(combo_state)) => {
                            let versions = combo_state.options();
                            (
                                Task::none(),
                                versions
                                    .iter()
                                    .find(|v| v.version_type == ModrinthVersionType::Release)
                                    .or(versions.first())
                                    .cloned(),
                            )
                        }
                        _ => (Task::none(), None),
                    };

                    self.selected_project = Some(SelectedProject { id, chosen_version });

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
                    if let Some(project) = self.selected_project.as_mut()
                        && project.id == id
                    {
                        project.chosen_version = versions
                            .iter()
                            .find(|v| v.version_type == ModrinthVersionType::Release)
                            .or(versions.first())
                            .cloned();
                    }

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

                let Some(version) = project.chosen_version.take() else {
                    // this means it has been fired for delete
                    self.queue.remove(&project.id);
                    return Action::none();
                };

                match self.queue.entry(project.id.clone()) {
                    Entry::Occupied(mut e) => {
                        if e.get().id == version.id {
                            e.remove();
                        } else {
                            e.insert(version);
                        }
                    }
                    Entry::Vacant(e) => {
                        e.insert(version);
                    }
                }
            }
            ModrinthMsg::Download => {
                return Action::instruction(Event::Download);
            }
            ModrinthMsg::Close => {
                if let Some(handle) = self.search_handle.take()
                    && !handle.is_aborted()
                {
                    handle.abort()
                };

                return Action::instruction(Event::Close);
            }
            ModrinthMsg::Link(lmsg) => match lmsg {
                LinkMsg::Dialog(link) => {
                    let Some(link) = link else {
                        self.link_dialog = None;
                        return Action::none();
                    };

                    if *no_link_dialog {
                        let _ = open::that_in_background(&link);
                    } else {
                        self.link_dialog = Some(link);
                    }
                }
                LinkMsg::Open => {
                    if let Some(link) = self.link_dialog.take() {
                        let _ = open::that_in_background(&link);
                    }
                }
                LinkMsg::AskToggle(t) => *no_link_dialog = t,
            },
            ModrinthMsg::Retry(rmsg) => match rmsg {
                RetryMsg::Search => {
                    if self.list.error().is_none() {
                        return Action::none();
                    };

                    return Action::task(self.search_task(held_instance));
                }
                RetryMsg::Categories => {
                    if category_cache.error().is_none() {
                        return Action::none();
                    };

                    return Action::task(self.category_task(category_cache));
                }
                RetryMsg::Project => {
                    let Some(project) = self.selected_project.as_ref() else {
                        return Action::none();
                    };

                    if let Entry::Occupied(e) = self.cached_projects.entry(project.id.clone()) {
                        if e.get().error().is_none() {
                            return Action::none();
                        };

                        return Action::task(self.project_task(project.id.clone()));
                    }
                }
            },
        };

        Action::none()
    }

    // this only returns the title suffix
    pub fn title(&self) -> String {
        match self.project_type {
            ModrinthProjectType::Mod => fl!("dynamic-title-modrinth-mods"),
            ModrinthProjectType::Resourcepack => fl!("dynamic-title-modrinth-resourcepacks"),
            ModrinthProjectType::Shader => fl!("dynamic-title-modrinth-shaderpacks"),
            _ => fl!("dynamic-title-modrinth"),
        }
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
            .maybe_get()
            .and_then(|c| c.get(&state.instance_id))
        else {
            spdlog::warn!("instance selected in Modrinth state is missing :(");
            return Task::none();
        };

        let action = state.update(
            msg,
            inst,
            &mut self.cached_modrinth_categories,
            &mut self.modrinth_icon_cache,
            &mut self.toaster,
            &self.cache_path,
            &mut self.settings.modrinth.no_link_dialog,
        );

        if let Some(event) = action.instruction {
            let event_task = match event {
                Event::Close => {
                    let id = state.instance_id;
                    self.update(Message::InstanceConf(InstanceConfMsg::Open(id)))
                }
                Event::Download => {
                    let request = download_streamer::DownloadRequest::Modrinth {
                        base_path: inst.path.clone(),
                        project_type: state.project_type,
                        versions: state.queue.values().cloned().collect(),
                    };

                    state.queue.clear();

                    self.update(Message::PrepMessage(PrepMessage::Start(request)))
                }
            };

            return action.task.map(Message::ModrinthMsg).chain(event_task);
        };

        action.task.map(Message::ModrinthMsg)
    }
}
