use iced::{
    Task, task,
    widget::{self, image},
};
use iced_toaster::error_toast;
use sweeten::scrollable::RelativeOffset;

use crate::{
    App, Menu, Message, fl,
    handlers::instance_settings::{InstConfAddon, InstanceConfMsg},
    instances::{Instance, Loader},
    modrinth::{
        self, ModrinthCategoryUnit, ModrinthProjectType, ModrinthSearchHit, ModrinthSearchIndex,
    },
};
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
    pub show_amount: u8,
    pub index: ModrinthSearchIndex,
    pub selected_instance: PathBuf,
    pub show_unsupported: bool,
    pub list_scrollable_id: widget::Id,
    pub search_error: Option<String>,
    pub category_error: Option<String>,
    pub research_handle: Option<task::Handle>,
}

pub const PAGE_OPTIONS: [u8; 3] = [10, 50, 100];

#[derive(Debug, Clone)]
pub(crate) enum ModrinthMsg {
    Page(u16),
    ProjectType(ModrinthProjectType),
    UpdateCategories {
        project_type: ModrinthProjectType,
        category_units: Vec<ModrinthCategoryUnit>,
    },
    SearchError(String),
    CategoryError(String),
    IconError(String),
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
    ShowAmount(u8),
    Index(ModrinthSearchIndex),
    ShowUnsupported(bool),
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
            show_amount: 10,
            index: ModrinthSearchIndex::Downloads,
            selected_instance: path,
            show_unsupported: false,
            list_scrollable_id: widget::Id::unique(),
            search_error: None,
            category_error: None,
            research_handle: None,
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

        if let Some(handle) = self.research_handle.take()
            && !handle.is_aborted()
        {
            handle.abort();
        }

        Task::perform(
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
                Err(e) => ModrinthMsg::SearchError(e),
            },
        )
    }

    fn category_task(&self) -> Task<ModrinthMsg> {
        let project_clone = self.project_type;
        let client_clone = self.reqwest_client.clone();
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
                tracing::error!(?e, "failed to fetch modrinth categories");
                ModrinthMsg::CategoryError(e)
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

                let mut tasks = list
                    .iter()
                    .filter(|a| !self.icon_cache.contains_key(&a.icon_url))
                    .filter(|a| !a.icon_url.is_empty())
                    .map(|hit| {
                        let icon_url_clone = hit.icon_url.clone();
                        let reqwest_clone = self.reqwest_client.clone();

                        Task::perform(
                            async move {
                                let r = modrinth::fetch_icon(&icon_url_clone, &reqwest_clone)
                                    .await
                                    .map_err(|e| e.to_string());
                                (r, icon_url_clone)
                            },
                            |(r, url)| match r {
                                Ok(handle) => ModrinthMsg::ImageLoaded { url, handle },
                                Err(e) => {
                                    tracing::error!(?e, "failed to fetch image for Modrinth");
                                    ModrinthMsg::IconError(e)
                                }
                            },
                        )
                    })
                    .collect::<Vec<_>>();

                self.list = Some(list);

                tasks.push(widget::operation::snap_to(
                    self.list_scrollable_id.clone(),
                    RelativeOffset::START,
                ));

                let (task, handle) = Task::batch(tasks).abortable();

                self.research_handle = Some(handle);

                return (task, None);
            }
            ModrinthMsg::ImageLoaded { url, handle } => {
                self.icon_cache.insert(url, handle);
            }
            ModrinthMsg::SearchError(e) => {
                self.search_error = Some(e);
            }
            ModrinthMsg::CategoryError(e) => {
                self.category_error = Some(e);
            }
            ModrinthMsg::IconError(e) => {
                toaster.push(error_toast!(fl!("modrinth-icon-error-toast", error = e)));
            }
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
            ModrinthMsg::Close => {
                if let Some(handle) = self.research_handle.take()
                    && !handle.is_aborted()
                {
                    handle.abort()
                };

                return (Task::none(), Some(Event::Close));
            }
            _ => todo!(),
        };

        (Task::none(), None)
    }
}

impl App {
    pub(crate) fn handle_modrinth_message(&mut self, msg: ModrinthMsg) -> Task<Message> {
        let Menu::Rinth(ref mut state) = self.menu else {
            tracing::warn!("No Modrinth state found :(");
            return Task::none();
        };

        let Some(inst) = self
            .cached_instances
            .as_ref()
            .and_then(|cache| cache.iter().find(|a| a.path == state.selected_instance))
        else {
            tracing::warn!("Modrinth state instance not found :(");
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
