use crate::{
    App, Menu, Message,
    action::Action,
    download_streamer,
    error::Localizable,
    handlers::{
        download_prep::PrepMessage,
        instance_settings::{InstConfAddon, InstanceConfMsg},
    },
    instances::{Instance, Loader},
    modrinth::{
        self, ModrinthCategoryUnit, ModrinthProject, ModrinthProjectType, ModrinthSearchHit,
        ModrinthSearchIndex, ModrinthSearchResult, ModrinthVersion, ModrinthVersionType,
    },
    utils::GenericLoadable,
};
use iced::{
    Task, task, time,
    widget::{combo_box, image, markdown},
};
use iced_toaster::error_toast;
use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    path::PathBuf,
    sync::Arc,
};

type ModrinthTaskResult<T> = Result<T, Arc<reqwest::Error>>;

// smol Loadable enum to make everything more explicit and sdtore errors
pub type Loadable<T, E = Arc<reqwest::Error>> = GenericLoadable<T, E>;

pub struct SelectedProject {
    pub id: String,
    pub chosen_version: Option<ModrinthVersion>,
}

pub(crate) struct ModrinthState {
    pub page: u16,
    pub total_pages: Option<u16>,
    pub list: Loadable<Vec<ModrinthSearchHit>>,
    pub visible_projects: HashSet<usize>,
    pub categories: HashMap<ModrinthProjectType, Loadable<Vec<ModrinthCategoryUnit>>>,
    pub category_type: Vec<ModrinthCategoryUnit>,
    pub category_search: String,
    pub project_type: ModrinthProjectType,
    pub search: String,
    pub search_temperature: usize,
    pub reqwest_client: reqwest::Client,
    pub icon_cache: HashMap<String, image::Handle>,
    pub loading_icons: HashMap<String, task::Handle>, // handle to cancel the task in FLIGHT
    pub show_amount: u8,
    pub index: ModrinthSearchIndex,
    pub selected_instance: PathBuf,
    pub show_unsupported: bool,
    pub list_scrollable_tree: iced_persistent::Tree, // to make sure that the scrollable doesn't reset with the project sidebar
    pub research_handle: Option<task::Handle>,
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
pub(crate) enum ModrinthMsg {
    Page(u16),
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
    Close,
}

#[derive(Debug, Clone)]
pub(crate) enum Event {
    Close,
    Download,
}

impl ModrinthState {
    pub fn new(instance: &Instance, addon: InstConfAddon) -> (Self, Task<ModrinthMsg>) {
        let path = instance.path.clone();

        let mut state = Self {
            page: 1,
            total_pages: None,
            list: Loadable::NotAsked,
            visible_projects: HashSet::new(),
            categories: HashMap::new(),
            project_type: match addon {
                InstConfAddon::Mods => ModrinthProjectType::Mod,
                InstConfAddon::Resourcepacks => ModrinthProjectType::Resourcepack,
                InstConfAddon::Shaderpacks => ModrinthProjectType::Shader,
            },
            search: String::new(),
            search_temperature: 0,
            category_search: String::new(),
            category_type: Vec::new(),
            reqwest_client: reqwest::Client::builder()
                .user_agent("RustyLauncher/0.0.0")
                .build()
                .unwrap(),
            icon_cache: HashMap::new(),
            loading_icons: HashMap::new(),
            show_amount: 10,
            index: ModrinthSearchIndex::Downloads,
            selected_instance: path,
            show_unsupported: false,
            list_scrollable_tree: iced_persistent::Tree::default(),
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
                    (!query_clone.is_empty()).then_some(query_clone),
                    offset,
                    show_amount,
                    categories,
                    Some(project_clone),
                    (loader != Loader::Vanilla
                        && (project_clone == ModrinthProjectType::Mod
                            || project_clone == ModrinthProjectType::Modpack))
                        .then_some(loader),
                    (!show_unsupported).then_some(version),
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
        no_link_dialog: &mut bool,
    ) -> Action<Event, ModrinthMsg> {
        match msg {
            ModrinthMsg::Page(page) => {
                self.page = page;
                return Action::task(self.search_task(held_instance));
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
            ModrinthMsg::CategorySearch(s) => self.category_search = s.to_lowercase(),
            ModrinthMsg::FetchedList { page, data } => {
                if self.page != page {
                    // we already skipped these search results
                    return Action::none();
                };

                self.visible_projects.clear();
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

                        self.list_scrollable_tree = iced_persistent::Tree::default();
                    }
                    Err(e) => {
                        spdlog::error!("failed to search Modrinth: {:?}", e);
                        self.list = Loadable::Failed(e);
                    }
                }
            }
            ModrinthMsg::ImageLoaded { url, data } => match data {
                Ok(handle) => {
                    self.icon_cache.insert(url, handle);
                }
                Err(e) => {
                    spdlog::error!("failed to fetch icon from Modrinth's CDN: {:?}", e);
                    toaster.push(error_toast!(e.localize()));
                }
            },
            ModrinthMsg::ProjectPoppedIn(id) => {
                match self.list {
                    Loadable::Loaded(ref list) => {
                        let Some(data) = list.get(id) else {
                            return Action::none();
                        };

                        self.visible_projects.insert(id);

                        // loading icons
                        if data.icon_url.is_empty() {
                            return Action::none();
                        };

                        if self.loading_icons.contains_key(&data.icon_url) {
                            return Action::none();
                        };

                        let icon_url = data.icon_url.clone();
                        let client = self.reqwest_client.clone();

                        let (task, mut handle) = Task::perform(
                            async move {
                                let r = modrinth::fetch_icon(&icon_url, &client)
                                    .await
                                    .map_err(Arc::new);
                                (r, icon_url)
                            },
                            |(data, url)| ModrinthMsg::ImageLoaded { url, data },
                        )
                        .abortable();

                        handle = handle.abort_on_drop();

                        self.loading_icons.insert(data.icon_url.clone(), handle);

                        return Action::task(task);
                    }
                    _ => {}
                }
            }
            ModrinthMsg::ProjectPoppedOut(id) => {
                self.visible_projects.remove(&id);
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

                return Action::task(Task::perform(
                    tokio::time::sleep(time::milliseconds(300)),
                    move |()| ModrinthMsg::UnsupportedDebounce(show),
                ));
            }
            ModrinthMsg::UnsupportedDebounce(show) => {
                if self.show_unsupported != show {
                    return Action::none();
                }

                self.selected_project = None;
                self.cached_project_versions.clear();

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

                    let (project_version_task, chosen_version): (
                        Task<ModrinthMsg>,
                        Option<ModrinthVersion>,
                    ) = match self.cached_project_versions.get(&id) {
                        None | Some(Loadable::Failed(_)) => {
                            let client = self.reqwest_client.clone();
                            let id_clone = id.clone();

                            // fyi, due to loader check logic the user can NEVER be in the Mod category when they're in vanilla (hopefully) so this works
                            let loader = (self.project_type == ModrinthProjectType::Mod)
                                .then_some(held_instance.metadata.install.loader());
                            let game_version = (!self.show_unsupported)
                                .then_some(held_instance.metadata.version.clone());

                            self.cached_project_versions
                                .insert(id.clone(), Loadable::Loading);

                            (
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
                                ),
                                None,
                            )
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
            ModrinthMsg::Link(lmsg) => match lmsg {
                LinkMsg::Dialog(link) => {
                    let Some(link) = link else {
                        self.link_dialog = None;
                        return Action::none();
                    };

                    if *no_link_dialog {
                        let _ = open::that_detached(&link);
                    } else {
                        self.link_dialog = Some(link);
                    }
                }
                LinkMsg::Open => {
                    if let Some(link) = self.link_dialog.take() {
                        let _ = open::that_detached(&link);
                    }
                }
                LinkMsg::AskToggle(t) => *no_link_dialog = t,
            },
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
            .maybe_get()
            .and_then(|cache| cache.iter().find(|a| a.path == state.selected_instance))
        else {
            spdlog::warn!("instance selected in Modrinth state is missing :(");
            return Task::none();
        };

        let action = state.update(
            msg,
            inst,
            &mut self.toaster,
            &mut self.settings.no_link_dialog,
        );

        if let Some(event) = action.instruction {
            let event_task = match event {
                Event::Close => self.update(Message::InstanceConf(InstanceConfMsg::Open(
                    inst.path.clone(),
                ))),
                Event::Download => {
                    let request = download_streamer::DownloadRequest::Modrinth {
                        base_path: inst.path.clone(),
                        project_type: state.project_type,
                        versions: state.queue.values().map(|v| v.clone()).collect(),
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
