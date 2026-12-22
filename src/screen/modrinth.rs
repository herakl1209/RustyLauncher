use crate::{
    GEIST_FONT,
    action::Action,
    error::Error,
    fl,
    http_cache::{CachedToDisk, HttpCache},
    icons::{self, Icon},
    loadable::Loadable,
    modrinth::{
        self, ModrinthCategory, ModrinthProject, ModrinthProjectType, ModrinthSearchHit,
        ModrinthSearchIndex, ModrinthSearchResult, ModrinthVersion, ModrinthVersionType,
        SearchConfig,
    },
    profiles::{self, Profile},
    settings::SidebarPlacement,
    stylefns::{
        ITEM_PADDING, ITEM_SPACING, PAGE_PADDING, PAGE_SPACING, PAIR_SPACING, SCROLLABLE_SPACING,
        SECONDARY_TEXT_SIZE, TOOLTIP_EXTRA_INFO_DELAY, TOOLTIP_GAP, TOOLTIP_PADDING, page_title,
        split_sidebar_style, weakest_button, weakest_container,
    },
    widgets::Linear,
};
use iced::{
    Center, ContentFit, Fill, Font,
    Length::{FillPortion, Fit},
    Padding, Task, Theme, Widget, border,
    keyboard::{self, Key, key},
    task, time,
    widget::{
        self, center, center_x, column, combo_box, container, hover, image, keyed_column, markdown,
        right, right_center, row, rule, scrollable, sensor, space, stack, svg, text, text_input,
        tooltip,
    },
};
use iced_split::vertical_split;
use icu::experimental::compactdecimal::CompactDecimalFormatter;
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::{HashMap, hash_map::Entry};
use strum::VariantArray;
use sweeten::{button, checkbox, pick_list};

pub struct SelectedProject {
    pub id: String,
    pub chosen_version: Option<ModrinthVersion>,
}

pub struct Modrinth {
    pub page: u16,
    pub total_pages: Option<u16>,
    pub list: Loadable<Vec<ModrinthSearchHit>>,
    pub categories: Vec<ModrinthCategory>,
    pub selected_category: Option<ModrinthCategory>,
    pub project_type: ModrinthProjectType,
    pub search: String,
    pub search_temperature: usize,
    pub search_input_id: widget::Id,
    pub http_client: reqwest::Client,
    pub icon_cache: FxHashMap<String, ProjectIcon>,
    pub icon_load_attempted: FxHashSet<String>,
    pub visible_projects: FxHashSet<usize>,
    pub index: ModrinthSearchIndex,
    pub profile_id: usize,
    pub unsupported: bool,
    pub search_handle: Option<task::Handle>,
    pub selected_project: Option<SelectedProject>,
    pub cached_projects: HashMap<String, Loadable<ModrinthProject>>,
    pub cached_project_versions: HashMap<String, Loadable<combo_box::State<ModrinthVersion>>>,
    pub cached_markdown_bodies: FxHashMap<String, Vec<markdown::Item>>,
    pub queue: HashMap<String, ModrinthVersion>, // indexed by the Project ID with the chosen Version. the ID is used PURELY for indexation here since we can't rely much on the cache; so, the "names" of the versions are used for display
}

pub enum ProjectIcon {
    Image(image::Allocation),
    Svg(svg::Handle),
}

pub const PAGE_OPTIONS: [u8; 6] = [5, 10, 15, 20, 50, 100];

#[derive(Debug, Clone)]
pub enum Message {
    Page(Page),
    SelectCategory(ModrinthCategory),
    AddCategory,
    RemoveCategory(usize),
    FetchedList {
        page: u16,
        data: Result<ModrinthSearchResult, Error>,
    },
    Search(String),
    SearchCooled,
    FocusSearchInput,
    IconLoaded {
        url: String,
        hash: String,
        data: Result<CachedToDisk, Error>,
    },
    IconAllocated {
        url: String,
        result: Result<image::Allocation, image::Error>,
    },
    ProjectPoppedIn(usize), // by item in Vec
    ProjectPoppedOut(usize),
    ShowAmount(u8),
    Index(ModrinthSearchIndex),
    ToggleUnsupported(bool),
    ToggleNoAI(bool),
    UnsupportedDebounce(bool),
    ProjectLoaded {
        id: String,
        data: Result<ModrinthProject, Error>,
    },
    ProjectVersionsLoaded {
        id: String,
        data: Result<Vec<ModrinthVersion>, Error>,
    },
    ProjectSelected(String),
    ProjectDeselected,
    ProjectVersionSelected(ModrinthVersion),
    ToggleProject,
    Download,
    OpenLink(markdown::Uri),
    Retry(Retry),
    ProjectInfoDrag(f32),
    Close,
}

#[derive(Debug, Clone)]
pub enum Page {
    Previous,
    Next,
    First,
    Last,
}

#[derive(Debug, Clone)]
pub enum Retry {
    Search,
    Categories,
    Project,
}

pub enum Instruction {
    Close,
    Download,
    RetryCategories,
    LinkModal(markdown::Uri),
    IconErrorToast(String),
}

pub const PROJECT_INFO_MINIMUM_SPLIT: f32 = 0.3;

impl Modrinth {
    pub fn new(
        profile: &Profile,
        profile_id: usize,
        project_type: ModrinthProjectType,
        show_amount: u8,
        no_ai: bool,
        http_client: reqwest::Client,
    ) -> (Self, Task<Message>) {
        let mut state = Self {
            page: 1,
            total_pages: None,
            list: Loadable::NotAsked,
            project_type,
            search: String::new(),
            search_temperature: 0,
            search_input_id: widget::Id::unique(),
            categories: Vec::new(),
            selected_category: None,
            http_client,
            icon_cache: FxHashMap::default(),
            icon_load_attempted: FxHashSet::default(),
            visible_projects: FxHashSet::default(),
            index: ModrinthSearchIndex::Downloads,
            profile_id,
            unsupported: false,
            search_handle: None,
            selected_project: None,
            cached_projects: HashMap::new(),
            cached_project_versions: HashMap::new(),
            cached_markdown_bodies: FxHashMap::default(),
            queue: HashMap::new(),
        };

        let search_task = state.search(profile, show_amount, no_ai);

        (state, search_task)
    }

    fn search(&mut self, profile: &Profile, show_amount: u8, no_ai: bool) -> Task<Message> {
        let query = self.search.clone();
        let client_clone = self.http_client.clone();
        let page = self.page;
        let project_type = self.project_type.clone();

        let offset = (self.page - 1) as u32 * show_amount as u32;
        let categories = self.categories.clone();

        let version = (!self.unsupported).then(|| profile.metadata.version.clone());
        let loader =
            (project_type == ModrinthProjectType::Mod).then(|| profile.metadata.install.loader());
        let index = self.index;

        self.list = Loadable::Loading;

        if let Some(handle) = self.search_handle.take()
            && !handle.is_aborted()
        {
            handle.abort();
        }

        let (task, handle) = Task::perform(
            async move {
                modrinth::search(
                    SearchConfig {
                        query: (!query.is_empty()).then_some(query),
                        offset,
                        limit: show_amount,
                        categories,
                        loader,
                        project_type: Some(project_type),
                        version,
                        index,
                        no_ai,
                    },
                    &client_clone,
                )
                .await
            },
            move |data| Message::FetchedList { page, data },
        )
        .abortable();
        self.search_handle = Some(handle);

        task
    }

    fn get_project(&mut self, id: String) -> Task<Message> {
        let client = self.http_client.clone();

        self.cached_projects.insert(id.clone(), Loadable::Loading);

        Task::perform(
            async move {
                let r = modrinth::fetch_project(&id, &client).await;
                (r, id)
            },
            |(data, id)| Message::ProjectLoaded { id, data },
        )
    }

    fn get_project_versions(&mut self, profile: &Profile, id: String) -> Task<Message> {
        let client_clone = self.http_client.clone();

        let loader = (self.project_type == ModrinthProjectType::Mod)
            .then_some(profile.metadata.install.loader());
        let game_version = (!self.unsupported).then_some(profile.metadata.version.clone());

        self.cached_project_versions
            .insert(id.clone(), Loadable::Loading);

        Task::perform(
            async move {
                let r = modrinth::fetch_versions(&id, loader, game_version, &client_clone).await;
                (r, id)
            },
            |(data, id)| Message::ProjectVersionsLoaded { id, data },
        )
    }

    pub fn update<'a>(
        &mut self,
        msg: Message,
        profile: &Profile,
        http_cache: &mut HttpCache,
        show_amount: &mut u8,
        no_ai: &mut bool,
        project_info_split: &mut f32,
    ) -> Action<Instruction, Message> {
        match msg {
            Message::Page(page) => {
                match page {
                    Page::Previous => self.page = self.page.saturating_sub(1),
                    Page::Next => self.page = self.page.saturating_add(1),
                    Page::First => {
                        self.page = 1;
                    }
                    Page::Last => self.page = self.total_pages.unwrap_or(1),
                };

                if let Some(selected_project) = self.selected_project.as_ref()
                    && let Some(Loadable::Loaded(project_data)) =
                        self.cached_projects.get(&selected_project.id)
                    && let Some(icon_url) = project_data.icon_url.as_ref()
                {
                    self.icon_cache.retain(|u, _| u == icon_url);
                    self.cached_markdown_bodies
                        .retain(|id, _| *id == selected_project.id);
                } else {
                    self.icon_cache.clear();
                    self.cached_markdown_bodies.clear();
                };

                self.icon_load_attempted.clear();

                return Action::task(self.search(profile, *show_amount, *no_ai));
            }
            Message::SelectCategory(category) => {
                self.selected_category = Some(category);
            }
            Message::AddCategory => {
                let Some(selected_category) = self.selected_category.take() else {
                    return Action::none();
                };

                self.categories.push(selected_category);

                self.search_temperature += 1;
                return Action::task(Task::perform(
                    tokio::time::sleep(time::milliseconds(500)),
                    |()| Message::SearchCooled,
                ));
            }
            Message::RemoveCategory(idx) => {
                self.categories.remove(idx);

                self.search_temperature += 1;
                return Action::task(Task::perform(
                    tokio::time::sleep(time::milliseconds(700)),
                    |()| Message::SearchCooled,
                ));
            }
            Message::Search(s) => {
                self.search = s;
                self.search_temperature += 1;

                return Action::task(Task::perform(tokio::time::sleep(time::seconds(1)), |()| {
                    Message::SearchCooled
                }));
            }
            Message::SearchCooled => {
                self.search_temperature = self.search_temperature.saturating_sub(1);

                if self.search_temperature == 0 {
                    return Action::task(self.search(profile, *show_amount, *no_ai));
                }
            }
            Message::FocusSearchInput => {
                return Action::task(widget::operation::focus(self.search_input_id.clone()));
            }
            Message::FetchedList { page, data } => {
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
                            (results.total_hits as f32 / *show_amount as f32).ceil() as u16;
                        self.total_pages = Some(calculated_pages);

                        if self.page > calculated_pages {
                            self.page = calculated_pages;
                            return Action::task(self.search(profile, *show_amount, *no_ai));
                        };

                        self.list = Loadable::Loaded(results.hits);
                    }
                    Err(e) => {
                        log::error!("failed to search Modrinth: {:?}", e);
                        self.list = Loadable::Failed(e);
                    }
                }
            }
            Message::IconLoaded { url, hash, data } => match data {
                Ok(cached_to_disk) => {
                    http_cache.0.insert(hash, cached_to_disk.new_entry);

                    if let Some((_, ext)) = url.rsplit_once('=')
                        && ext == "svg"
                    {
                        self.icon_cache.insert(
                            url,
                            ProjectIcon::Svg(svg::Handle::from_path(cached_to_disk.path)),
                        );
                    } else {
                        return Action::task(
                            image::allocate(image::Handle::from_path(cached_to_disk.path)).map(
                                move |result| Message::IconAllocated {
                                    url: url.clone(),
                                    result,
                                },
                            ),
                        );
                    }
                }
                Err(e) => {
                    log::error!("failed to grab modrinth icon: {:?}", e);
                    return Action::instruction(Instruction::IconErrorToast(e.to_string()));
                }
            },
            Message::IconAllocated { url, result } => match result {
                Ok(allocation) => {
                    self.icon_cache.insert(url, ProjectIcon::Image(allocation));
                }
                Err(e) => {
                    log::error!("failed to allocate modrinth icon: {:?}", e);
                    return Action::instruction(Instruction::IconErrorToast(e.to_string()));
                }
            },
            Message::ProjectPoppedIn(idx) => {
                if let Loadable::Loaded(ref list) = self.list {
                    let Some(data) = list.get(idx) else {
                        return Action::none();
                    };

                    self.visible_projects.insert(idx);

                    // loading icons
                    if data.icon_url.is_empty() {
                        return Action::none();
                    };

                    if self.icon_load_attempted.contains(&data.icon_url) {
                        return Action::none();
                    };

                    let icon_url = data.icon_url.clone();
                    let icon_url_clone = icon_url.clone();
                    let client = self.http_client.clone();
                    let hash = HttpCache::hash(&icon_url);
                    let entry = http_cache.0.get(&hash).cloned();

                    self.icon_load_attempted.insert(icon_url.clone());

                    // task is no longer abortable, because with the new cache system that would possibly mean half written files on disk
                    return Action::task(Task::perform(
                        async move {
                            HttpCache::cache_to_disk(entry, &icon_url, |bytes| Ok(bytes), &client)
                                .await
                        },
                        move |data| Message::IconLoaded {
                            url: icon_url_clone,
                            hash,
                            data,
                        },
                    ));
                }
            }
            Message::ProjectPoppedOut(idx) => {
                self.visible_projects.remove(&idx);
            }
            Message::ShowAmount(amount) => {
                self.page = 1;
                *show_amount = amount;

                return Action::task(self.search(profile, *show_amount, *no_ai));
            }
            Message::Index(index) => {
                self.index = index;
                return Action::task(self.search(profile, *show_amount, *no_ai));
            }
            Message::ToggleUnsupported(show) => {
                self.unsupported = show;

                return Action::task(Task::perform(
                    tokio::time::sleep(time::milliseconds(300)),
                    move |()| Message::UnsupportedDebounce(show),
                ));
            }
            Message::UnsupportedDebounce(show) => {
                if self.unsupported != show {
                    return Action::none();
                }

                let id = if let Some(project) = self.selected_project.as_mut() {
                    project.chosen_version = None;
                    Some(project.id.clone())
                } else {
                    None
                };

                let project_version_task = if let Some(id) = id {
                    self.get_project_versions(profile, id)
                } else {
                    Task::none()
                };

                self.cached_project_versions.clear();

                return Action::task(Task::batch([
                    self.search(profile, *show_amount, *no_ai),
                    project_version_task,
                ]));
            }
            Message::ToggleNoAI(t) => {
                *no_ai = t;

                self.search_temperature += 1;

                return Action::task(Task::perform(
                    tokio::time::sleep(time::milliseconds(500)),
                    |()| Message::SearchCooled,
                ));
            }
            Message::ProjectSelected(id) => {
                let project_task: Task<Message> = if self.cached_projects.get(&id).is_none() {
                    self.get_project(id.clone())
                } else {
                    Task::none()
                };

                let (project_version_task, chosen_version): (
                    Task<Message>,
                    Option<ModrinthVersion>,
                ) = match self.cached_project_versions.get(&id) {
                    None | Some(Loadable::Failed(_)) => {
                        (self.get_project_versions(profile, id.clone()), None)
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
            }
            Message::ProjectDeselected => {
                self.selected_project = None;
            }
            Message::ProjectLoaded { id, data } => match data {
                Ok(project) => {
                    if !project.body.is_empty() && !self.cached_markdown_bodies.contains_key(&id) {
                        let parsed = markdown::parse(&project.body).collect();

                        self.cached_markdown_bodies.insert(id.clone(), parsed);
                    };

                    self.cached_projects.insert(id, Loadable::Loaded(project));
                }
                Err(e) => {
                    log::error!("failed to load Modrinth project: {:?}", e);
                    self.cached_projects.insert(id, Loadable::Failed(e));
                }
            },
            Message::ProjectVersionsLoaded { id, data } => match data {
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
                    log::error!("failed to load Modrinth project versions: {:?}", e);
                    self.cached_project_versions.insert(id, Loadable::Failed(e));
                }
            },
            Message::ProjectVersionSelected(ver) => {
                if let Some(project) = self.selected_project.as_mut() {
                    project.chosen_version = Some(ver);
                }
            }
            Message::ToggleProject => {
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
            Message::Download => {
                return Action::instruction(Instruction::Download);
            }
            Message::Close => {
                if let Some(handle) = self.search_handle.take()
                    && !handle.is_aborted()
                {
                    handle.abort()
                };

                return Action::instruction(Instruction::Close);
            }
            Message::OpenLink(uri) => return Action::instruction(Instruction::LinkModal(uri)),
            Message::Retry(retry_message) => match retry_message {
                Retry::Search => {
                    if self.list.error().is_none() {
                        return Action::none();
                    };

                    return Action::task(self.search(profile, *show_amount, *no_ai));
                }
                Retry::Categories => {
                    return Action::instruction(Instruction::RetryCategories);
                }
                Retry::Project => {
                    let Some(project) = self.selected_project.as_ref() else {
                        return Action::none();
                    };

                    if let Entry::Occupied(e) = self.cached_projects.entry(project.id.clone()) {
                        if e.get().error().is_none() {
                            return Action::none();
                        };

                        return Action::task(self.get_project(project.id.clone()));
                    }
                }
            },
            Message::ProjectInfoDrag(split) => {
                *project_info_split = split.max(PROJECT_INFO_MINIMUM_SPLIT)
            }
        };

        Action::none()
    }

    pub fn title(&self) -> String {
        match self.project_type {
            ModrinthProjectType::Mod => fl!("title-modrinth-mods"),
            ModrinthProjectType::Resourcepack => fl!("title-modrinth-resourcepacks"),
            ModrinthProjectType::Shader => fl!("title-modrinth-shaderpacks"),
            _ => fl!("title-modrinth"),
        }
    }

    pub fn keybinds(
        key: Key,
        physical_key: key::Physical,
        modifiers: keyboard::Modifiers,
    ) -> Option<Message> {
        if key == keyboard::Key::Named(keyboard::key::Named::Escape) {
            return Some(Message::Close);
        };

        if modifiers.control() && key.to_latin(physical_key) == Some('f') {
            return Some(Message::FocusSearchInput);
        };

        None
    }

    // view code
    fn view_error<'a>(
        &'a self,
        error: &'a Error,
        mono_font: Font,
        retry: Retry,
    ) -> impl Widget<Message> {
        center(
            column![
                text(error.to_string())
                    .font(mono_font)
                    .wrapping(text::Wrapping::WordOrGlyph),
                button(icons::refresh().view())
                    .on_press(Message::Retry(retry))
                    .style(button::text)
            ]
            .spacing(PAIR_SPACING)
            .align_x(Center),
        )
        .height(Fill)
    }

    fn view_icon<'a>(&self, url: &'a str) -> impl Widget<Message> {
        let blank = url.is_empty();

        if blank {
            icons::mods().size(64.0).view().boxed()
        } else {
            match self.icon_cache.get(url) {
                Some(cached_icon) => match cached_icon {
                    ProjectIcon::Image(allocation) => image(allocation.handle())
                        .height(64.0)
                        .width(64.0)
                        .content_fit(ContentFit::ScaleDown)
                        .border_radius(6.0)
                        .boxed(),
                    ProjectIcon::Svg(handle) => svg(handle.clone())
                        .height(64.0)
                        .width(64.0)
                        .content_fit(ContentFit::ScaleDown)
                        .boxed(),
                },
                None => icons::image().size(64.0).view().boxed(), // use placeholder icon here instead of Circular to not waste
            }
        }
    }

    fn view_project_card<'a>(
        &'a self,
        idx: usize,
        hit: &'a ModrinthSearchHit,
        installed: bool,
        formatter: &Option<CompactDecimalFormatter>,
    ) -> impl Widget<Message> {
        let content = if self.visible_projects.contains(&idx) {
            let icon = self.view_icon(&hit.icon_url);

            let stats_text = |icon: Icon, num: u64| {
                row![
                    icon.view(),
                    text(if let Some(formatter) = formatter {
                        formatter.format_fixed_decimal(&num.into()).to_string()
                    } else {
                        fmt_downloads(num)
                    })
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center)
            };

            let status_text = if self.queue.contains_key(&hit.project_id) {
                Some(fl!("modrinth-in-queue"))
            } else if installed {
                Some(fl!("modrinth-installed"))
            } else {
                None
            };

            let text_content = column![
                row![
                    text(&hit.title)
                        .ellipsis(text::Ellipsis::End)
                        .wrapping(text::Wrapping::None),
                    text(&hit.author)
                        .size(SECONDARY_TEXT_SIZE)
                        .style(text::secondary)
                        .ellipsis(text::Ellipsis::End)
                        .wrapping(text::Wrapping::None)
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center),
                status_text.map(|status| text(status)
                    .size(SECONDARY_TEXT_SIZE)
                    .style(text::secondary)),
                text(&hit.description)
                    .size(SECONDARY_TEXT_SIZE)
                    .style(text::secondary)
                    .ellipsis(text::Ellipsis::End)
                    .wrapping(text::Wrapping::Word)
                    .height(Fill),
            ]
            .spacing(ITEM_SPACING)
            .width(Fill);

            button(
                column![
                    row![icon, text_content]
                        .align_y(Center)
                        .spacing(PAIR_SPACING),
                    row![
                        stats_text(icons::download(), hit.downloads),
                        stats_text(icons::heart(), hit.follows)
                    ]
                    .align_y(Center)
                    .spacing(PAIR_SPACING)
                ]
                .spacing(PAIR_SPACING),
            )
            .on_press_with(|| Message::ProjectSelected(hit.project_id.clone()))
            .height(120)
            .padding(ITEM_PADDING)
            .width(Fill)
            .style(
                |theme: &iced::Theme, status: button::Status| button::Style {
                    border: border::color(match status {
                        button::Status::Active
                        | button::Status::Hovered
                        | button::Status::Pressed
                        | button::Status::Disabled => theme.palette().background.strong.color,
                        button::Status::Focused { .. } => theme.palette().primary.weak.color,
                    })
                    .width(1.0)
                    .rounded(5.0),
                    ..weakest_button(theme, status)
                },
            )
            .boxed()
        } else {
            space().height(120).width(Fill).boxed()
        };

        sensor(content)
            .anticipate(100)
            .on_show(move |_| Message::ProjectPoppedIn(idx))
            .on_hide(Message::ProjectPoppedOut(idx))
    }

    fn view_project_version_picker(
        &self,
        state: &SelectedProject,
        mono_font: Font,
    ) -> impl Widget<Message> {
        let delete = if let Some(in_queue) = self.queue.get(&state.id) {
            if let Some(ref chosen) = state.chosen_version {
                chosen.id == in_queue.id
            } else {
                true
            }
        } else {
            false
        };

        match self.cached_project_versions.get(&state.id) {
            None | Some(Loadable::NotAsked) | Some(Loadable::Loading) => {
                text(fl!("loading")).boxed()
            }
            Some(Loadable::Failed(e)) => text(e.to_string())
                .font(mono_font)
                .wrapping(text::Wrapping::WordOrGlyph)
                .boxed(),
            Some(Loadable::Loaded(versions)) => column![
                combo_box(
                    versions,
                    fl!("modrinth-pick-version"),
                    state.chosen_version.as_ref(),
                    Message::ProjectVersionSelected
                )
                .width(Fill),
                button(text(if delete {
                    fl!("modrinth-version-remove")
                } else {
                    fl!("modrinth-version-add")
                }))
                .on_press_maybe(
                    (delete || state.chosen_version.is_some()).then_some(Message::ToggleProject)
                )
                .width(Fill)
                .style(if delete {
                    button::danger
                } else {
                    button::success
                })
            ]
            .spacing(ITEM_SPACING)
            .align_x(Center)
            .boxed(),
        }
    }

    fn view_project<'a>(
        &'a self,
        theme: Theme,
        mono_font: Font,
        sidebar_placement: SidebarPlacement,
    ) -> impl Widget<Message> {
        container(
            column![
                self.selected_project.is_some().then(|| right(
                    button(icons::x().view())
                        .on_press(Message::ProjectDeselected)
                        .style(button::text)
                )),
                if let Some(state) = &self.selected_project {
                    match self.cached_projects.get(&state.id) {
                        None | Some(Loadable::NotAsked) | Some(Loadable::Loading) => {
                            // again the none case here is very weird, shouldn't happen but rust can get angy
                            center(
                                column![Linear::new(), text(fl!("loading"))]
                                    .spacing(PAIR_SPACING)
                                    .align_x(Center),
                            )
                            .boxed()
                        }
                        Some(Loadable::Failed(e)) => {
                            self.view_error(e, mono_font, Retry::Project).boxed()
                        }
                        Some(Loadable::Loaded(project)) => column![
                            row![
                                project
                                    .icon_url
                                    .as_ref()
                                    .map_or(icons::mods().size(64.0).view().boxed(), |u| self
                                        .view_icon(u)
                                        .boxed()),
                                column![
                                    text(&project.title),
                                    text(&project.description)
                                        .size(SECONDARY_TEXT_SIZE)
                                        .style(text::secondary)
                                        .height(64)
                                        .width(Fill)
                                        .ellipsis(text::Ellipsis::End)
                                        .wrapping(text::Wrapping::WordOrGlyph)
                                ]
                                .spacing(PAIR_SPACING)
                            ]
                            .spacing(PAIR_SPACING)
                            .align_y(Center),
                            rule::horizontal(1),
                            if let Some(markdown_items) = self.cached_markdown_bodies.get(&state.id)
                                && !markdown_items.is_empty()
                            {
                                scrollable(
                                    markdown::view(
                                        markdown_items,
                                        markdown::Settings {
                                            inline_code_font: mono_font,
                                            code_block_font: mono_font,
                                            font: GEIST_FONT,
                                            ..markdown::Settings::default()
                                        },
                                        theme,
                                    )
                                    .map(Message::OpenLink),
                                )
                                .spacing(SCROLLABLE_SPACING)
                                .width(Fill)
                                .height(Fill)
                                .boxed()
                            } else {
                                text(fl!("modrinth-no-description-provided"))
                                    .width(Fill)
                                    .height(Fill)
                                    .center()
                                    .style(text::secondary)
                                    .boxed()
                            },
                            rule::horizontal(1),
                            self.view_project_version_picker(&state, mono_font)
                        ]
                        .spacing(PAGE_SPACING)
                        .padding(PAGE_PADDING)
                        .boxed(),
                    }
                } else {
                    center(
                        row![
                            (sidebar_placement == SidebarPlacement::Left)
                                .then(|| icons::left_point().view_secondary()),
                            text(match &self.project_type {
                                ModrinthProjectType::Mod => fl!("modrinth-select-mod"),
                                ModrinthProjectType::Resourcepack =>
                                    fl!("modrinth-select-resourcepack"),
                                ModrinthProjectType::Shader => fl!("modrinth-select-shader"),
                                ModrinthProjectType::Other(s) =>
                                    fl!("modrinth-select-other", other = s),
                            })
                            .style(text::secondary),
                            (sidebar_placement == SidebarPlacement::Right)
                                .then(|| icons::right_point().view_secondary())
                        ]
                        .spacing(PAIR_SPACING)
                        .align_y(Center),
                    )
                    .boxed()
                }
            ]
            .spacing(PAIR_SPACING),
        )
        .width(Fill)
        .height(Fill)
        .style(weakest_container)
    }

    fn main_content<'a>(
        &'a self,
        mono_font: Font,
        metadata: &'a profiles::ModrinthData,
        categories: &'a Loadable<Vec<ModrinthCategory>>,
        formatter: &'a Option<CompactDecimalFormatter>,
        show_amount: u8,
        no_ai: bool,
    ) -> impl Widget<Message> {
        let category_picker = match categories {
            Loadable::NotAsked | Loadable::Loading => text("...").style(text::secondary).boxed(),
            Loadable::Failed(e) => row![
                text(e.to_string())
                    .font(mono_font)
                    .width(96)
                    .height(32)
                    .ellipsis(text::Ellipsis::End),
                button(icons::refresh().view())
                    .on_press(Message::Retry(Retry::Categories))
                    .style(button::text)
            ]
            .spacing(PAIR_SPACING)
            .align_y(Center)
            .boxed(),
            Loadable::Loaded(categories) => {
                row![
                    pick_list(
                        self.selected_category.as_ref(),
                        categories
                            .iter()
                            .filter(|category| category.project_type == self.project_type
                                && !self.categories.contains(&category))
                            .collect::<Vec<&ModrinthCategory>>(),
                        |category| pick_list::Content::Element(
                            row![
                                category.icon.clone().map(|icon| svg(icon)
                                    .height(24)
                                    .width(24)
                                    .style(|theme: &iced::Theme, _: svg::Status| {
                                        svg::Style {
                                            color: Some(theme.seed().text),
                                        }
                                    })),
                                text(category.name.clone())
                                    .width(Fill)
                                    .height(Fill)
                                    .ellipsis(text::Ellipsis::End)
                                    .wrapping(text::Wrapping::WordOrGlyph)
                            ]
                            .spacing(PAIR_SPACING)
                            .align_y(Center)
                            .height(24)
                            .width(128)
                            .boxed()
                        )
                    )
                    .on_select(|category| Message::SelectCategory(category.clone()))
                    .placeholder(fl!("modrinth-select-category-placeholder"))
                    .anchor(pick_list::Anchor::Bottom)
                    .ellipsis(text::Ellipsis::End),
                    button(icons::plus().view())
                        .on_press_maybe(
                            self.selected_category
                                .is_some()
                                .then_some(Message::AddCategory)
                        )
                        .style(button::text)
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center)
                .boxed()
            }
        };

        let picked_categories = (!self.categories.is_empty()).then(|| {
            scrollable(
                row(self.categories.iter().enumerate().map(|(idx, category)| {
                    hover(
                        button(
                            row![
                                category.icon.clone().map(|icon| svg(icon)
                                    .height(16)
                                    .width(16)
                                    .style(|theme: &iced::Theme, _: svg::Status| {
                                        svg::Style {
                                            color: Some(theme.seed().text),
                                        }
                                    })),
                                text(&category.name).wrapping(text::Wrapping::None),
                                space()
                                    .height(icons::DEFAULT_SIZE)
                                    .width(icons::DEFAULT_SIZE)
                            ]
                            .spacing(PAIR_SPACING)
                            .align_y(Center),
                        )
                        .on_press(Message::RemoveCategory(idx))
                        .style(weakest_button),
                        right_center(icons::x().view()),
                    )
                }))
                .spacing(ITEM_SPACING)
                .wrap(),
            )
            .spacing(SCROLLABLE_SPACING)
            .width(Fill)
            .height(Fit.max(96))
        });

        let search_filters = row![
            column![
                text(fl!("per-page")),
                pick_list(Some(show_amount), PAGE_OPTIONS, u8::to_string)
                    .on_select(Message::ShowAmount)
            ]
            .spacing(PAIR_SPACING)
            .align_x(Center),
            column![
                text(fl!("sort-by")),
                pick_list(
                    Some(self.index),
                    ModrinthSearchIndex::VARIANTS,
                    |index| match index {
                        ModrinthSearchIndex::Downloads => fl!("modrinth-index-downloads"),
                        ModrinthSearchIndex::Relevance => fl!("modrinth-index-relevance"),
                        ModrinthSearchIndex::Newest => fl!("modrinth-index-newest"),
                        ModrinthSearchIndex::Updated => fl!("modrinth-index-updated"),
                        ModrinthSearchIndex::Follows => fl!("modrinth-index-follows"),
                    }
                )
                .on_select(Message::Index)
            ]
            .spacing(PAIR_SPACING)
            .align_x(Center),
            column![
                row![
                    checkbox(no_ai)
                        .on_toggle(Message::ToggleNoAI)
                        .label(fl!("modrinth-no-ai")),
                    icons::ai_off().view()
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center),
                tooltip(
                    row![
                        checkbox(self.unsupported)
                            .on_toggle(Message::ToggleUnsupported)
                            .label(match &self.project_type {
                                ModrinthProjectType::Mod => fl!("modrinth-unsupported-mod"),
                                ModrinthProjectType::Resourcepack =>
                                    fl!("modrinth-unsupported-resourcepack"),
                                ModrinthProjectType::Shader => fl!("modrinth-unsupported-shader"),
                                ModrinthProjectType::Other(s) =>
                                    fl!("modrinth-unsupported-other", other = s),
                            })
                            .wrapping(text::Wrapping::WordOrGlyph),
                        icons::mod_x().view()
                    ]
                    .spacing(PAIR_SPACING)
                    .align_y(Center),
                    container(text(match &self.project_type {
                        ModrinthProjectType::Mod => fl!("modrinth-show-unsupported-mod-tooltip"),
                        ModrinthProjectType::Resourcepack =>
                            fl!("modrinth-show-unsupported-resource-tooltip"),
                        ModrinthProjectType::Shader =>
                            fl!("modrinth-show-unsupported-shader-tooltip"),
                        ModrinthProjectType::Other(_) => fl!("watermelon"),
                    }))
                    .style(container::rounded_box)
                    .padding(TOOLTIP_PADDING)
                    .width(Fit.max(200)),
                )
                .gap(TOOLTIP_GAP)
                .position(tooltip::Position::Right)
                .delay(TOOLTIP_EXTRA_INFO_DELAY)
            ]
            .spacing(PAIR_SPACING)
        ]
        .spacing(ITEM_SPACING);

        let search_results = match &self.list {
            Loadable::NotAsked | Loadable::Loading => center(
                column![Linear::new(), text(fl!("loading"))]
                    .spacing(PAIR_SPACING)
                    .align_x(Center),
            )
            .boxed(),
            Loadable::Failed(error) => self.view_error(error, mono_font, Retry::Search).boxed(),
            Loadable::Loaded(search_results) => {
                if !search_results.is_empty() {
                    scrollable(
                        keyed_column(search_results.iter().enumerate().map(|(idx, project)| {
                            let installed = metadata.0.contains_key(&project.project_id);

                            (
                                idx,
                                self.view_project_card(idx, project, installed, formatter),
                            )
                        }))
                        .spacing(ITEM_SPACING),
                    )
                    .spacing(SCROLLABLE_SPACING)
                    .height(Fill)
                    .boxed()
                } else {
                    text("...")
                        .style(text::secondary)
                        .width(Fill)
                        .height(Fill)
                        .center()
                        .boxed()
                }
            }
        };

        let icon_btn = |icon: Icon| button(icon.view()).style(button::text);

        let total_pages = self.total_pages.unwrap_or(0);

        let search_paging = row![
            icon_btn(icons::arrow_double_left())
                .on_press_maybe((self.page > 1).then_some(Page::First)),
            icon_btn(icons::arrow_left()).on_press_maybe((self.page > 1).then_some(Page::Previous)),
            text!("{} / {total_pages}", self.page),
            icon_btn(icons::arrow_right())
                .on_press_maybe((self.page < total_pages).then_some(Page::Next)),
            icon_btn(icons::arrow_double_right())
                .on_press_maybe((self.page < total_pages).then_some(Page::Last))
        ]
        .spacing(PAIR_SPACING)
        .align_y(Center)
        .map(Message::Page);

        column![
            page_title("Modrinth"),
            stack![
                text_input(fl!("search"), &self.search)
                    .on_input(Message::Search)
                    .id(self.search_input_id.clone())
                    .width(Fill)
                    .padding(Padding {
                        right: 28.0,
                        ..text_input::DEFAULT_PADDING
                    }),
                right(
                    button(icons::clear().view())
                        .on_press_with(|| Message::Search(String::new()))
                        .style(button::text)
                )
            ],
            category_picker,
            picked_categories,
            search_filters,
            search_results,
            center_x(search_paging),
            right(
                row![
                    text(fl!("modrinth-items-in-queue", number = self.queue.len())),
                    button(icons::download().view())
                        .on_press_maybe((!self.queue.is_empty()).then_some(Message::Download))
                        .style(button::text)
                ]
                .spacing(PAIR_SPACING)
                .align_y(Center)
            )
        ]
        .width(FillPortion(2))
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
    }

    pub fn view<'a>(
        &'a self,
        mono_font: Font,
        theme: Theme,
        metadata: &'a profiles::ModrinthData,
        categories: &'a Loadable<Vec<ModrinthCategory>>,
        show_amount: u8,
        no_ai: bool,
        project_info_split: f32,
        sidebar_placement: SidebarPlacement,
        formatter: &'a Option<CompactDecimalFormatter>,
    ) -> impl Widget<Message> {
        match sidebar_placement {
            SidebarPlacement::Left => vertical_split(
                self.main_content(
                    mono_font,
                    metadata,
                    categories,
                    formatter,
                    show_amount,
                    no_ai,
                ),
                self.view_project(theme, mono_font, sidebar_placement),
                1.0 - project_info_split,
                |s| Message::ProjectInfoDrag(1.0 - s),
            )
            .style(split_sidebar_style)
            .boxed(),
            SidebarPlacement::Right => vertical_split(
                self.view_project(theme, mono_font, sidebar_placement),
                self.main_content(
                    mono_font,
                    metadata,
                    categories,
                    formatter,
                    show_amount,
                    no_ai,
                ),
                project_info_split,
                Message::ProjectInfoDrag,
            )
            .style(split_sidebar_style)
            .boxed(),
        }
    }
}

fn fmt_downloads(n: u64) -> String {
    match n {
        0..1_000 => format!("{n}"),
        1_000..1_000_000 => format!("{:.1}K", n as f64 / 1_000.0),
        1_000_000..1_000_000_000 => format!("{:.1}M", n as f64 / 1_000_000.0),
        _ => format!("{:.1}B", n as f64 / 1_000_000_000.0),
    }
}
