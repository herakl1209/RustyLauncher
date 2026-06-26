use iced::{
    Alignment::Center,
    ContentFit, Element, Font,
    Length::{Fill, FillPortion, Shrink},
    Theme, mouse,
    widget::{
        Column, Row, button, center, center_x, column, combo_box, container, image, keyed_column,
        markdown, mouse_area, pick_list, right, row, rule, sensor, space, svg, text, text_input,
        tooltip, void,
    },
};
use iced_persistent::persistent;
use sweeten::{scrollable, widget::checkbox};

use crate::{
    App, Message,
    error::Localizable,
    fl,
    handlers::modrinth::{
        LinkMsg, Loadable, ModrinthMsg, ModrinthState, PAGE_OPTIONS, SelectedProject,
    },
    instances::InstanceModrinthData,
    modrinth::{ModrinthCategoryUnit, ModrinthProjectType, ModrinthSearchHit, ModrinthSearchIndex},
    stylefns::{dialog, quick_tooltip, weakest_container},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING,
        SECTION_HEADER_SIZE, SMOL_TEXT_SIZE, SPINNER_LG_BAR, SPINNER_LG_SIZE, SUB_TITLE_SIZE,
        TIGHT_SPACING,
    },
    widgets::{Circular, Linear},
};

fn construct_category_content<'a>(
    category: &'a ModrinthCategoryUnit,
    is_text: bool,
) -> Element<'a, ModrinthMsg> {
    let category_text = text(&category.name)
        .height(20)
        .ellipsis(text::Ellipsis::End);

    row![
        match category.icon.clone() {
            Some(handle) => Element::from(svg(handle).width(20).height(20).style(
                move |theme: &iced::Theme, _status: svg::Status| {
                    let color = if is_text {
                        let seed = theme.seed();
                        seed.text
                    } else {
                        button::primary(theme, button::Status::Active).text_color
                    };

                    svg::Style { color: Some(color) }
                }
            )),
            None => space().width(20).into(),
        },
        if is_text {
            Element::from(category_text)
        } else {
            center_x(category_text).into()
        }
    ]
    .width(if is_text { Shrink } else { Fill })
    .align_y(Center)
    .spacing(2.0)
    .into()
}

fn fmt_downloads(n: u64) -> String {
    match n {
        0..1_000 => format!("{n}"),
        1_000..1_000_000 => format!("{:.1}K", n as f64 / 1_000.0),
        1_000_000..1_000_000_000 => format!("{:.1}M", n as f64 / 1_000_000.0),
        _ => format!("{:.1}B", n as f64 / 1_000_000_000.0),
    }
}

const INDEXES: [ModrinthSearchIndex; 5] = [
    ModrinthSearchIndex::Downloads,
    ModrinthSearchIndex::Relevance,
    ModrinthSearchIndex::Follows,
    ModrinthSearchIndex::Updated,
    ModrinthSearchIndex::Newest,
];

impl ModrinthState {
    fn category_view<'a>(&self, mono_font: Font) -> Element<'_, ModrinthMsg> {
        match self.categories.get(&self.project_type) {
            // the none & NotAsked case is pretty weird, but show a loading screen anyway
            None | Some(Loadable::NotAsked) | Some(Loadable::Loading) => center(
                column![
                    Circular::new()
                        .size(SPINNER_LG_SIZE)
                        .bar_height(SPINNER_LG_BAR),
                    text(fl!("loading")).size(SUB_TITLE_SIZE)
                ]
                .align_x(Center)
                .spacing(TIGHT_SPACING),
            )
            .height(Fill)
            .into(),
            Some(Loadable::Failed(e)) => center(
                text(e.localize())
                    .font(mono_font)
                    .size(SUB_TITLE_SIZE)
                    .wrapping(text::Wrapping::WordOrGlyph),
            )
            .height(Fill)
            .into(),
            Some(Loadable::Loaded(categories)) => column![
                text(fl!("modrinth-category-title")).size(SECTION_HEADER_SIZE),
                text_input(&fl!("search"), &self.category_search)
                    .on_input(ModrinthMsg::CategorySearch)
                    .icon(crate::icons::search_input()),
                scrollable(
                    Column::with_children(
                        categories
                            .iter()
                            .filter(|c| c.name.contains(&self.category_search))
                            .map(|item| {
                                let selected = self.category_type.contains(&item);
                                button(construct_category_content(item, false))
                                    .on_press_with(|| ModrinthMsg::SetCategoryType(item.clone()))
                                    .width(Fill)
                                    .style(if selected {
                                        button::primary
                                    } else {
                                        button::secondary
                                    })
                                    .into()
                            })
                    )
                    .spacing(TIGHT_SPACING)
                )
                .spacing(SCROLLABLE_SPACING)
            ]
            .align_x(Center)
            .spacing(TIGHT_SPACING)
            .height(Fill)
            .into(),
        }
    }

    fn quick_icon<'a>(&self, url: &'a str) -> Element<'a, ModrinthMsg> {
        let blank = url.is_empty();

        let content = if blank {
            Element::from(crate::icons::mods().size(64.0))
        } else {
            match self.icon_cache.get(url) {
                Some(handle) => image(handle)
                    .height(64.0)
                    .width(64.0)
                    .content_fit(ContentFit::Cover)
                    .into(),
                None => Circular::new().size(64.0).into(),
            }
        };

        content
    }

    fn card_view<'a>(
        &'a self,
        idx: usize,
        hit: &'a ModrinthSearchHit,
        installed: bool,
    ) -> Element<'a, ModrinthMsg> {
        let card = if self.visible_projects.contains(&idx) {
            let icon = self.quick_icon(&hit.icon_url);

            let all_categories = self.categories.get(&self.project_type);

            let category_footer = if let Some(Loadable::Loaded(total_categories)) = all_categories {
                Row::with_children(hit.categories.iter().take(3).filter_map(|item| {
                    let Some(category) = total_categories.iter().find(|a| &a.name == item) else {
                        return None;
                    };

                    Some(construct_category_content(category, true))
                }))
                .spacing(TIGHT_SPACING)
            } else {
                Row::new()
            };

            let stats_footer = |icon, num| {
                row![icon, text(fmt_downloads(num))]
                    .spacing(TIGHT_SPACING)
                    .align_y(Center)
            };

            let smol_secondary = |txt| text(txt).size(SMOL_TEXT_SIZE).style(text::secondary);

            let status: Element<'_, ModrinthMsg> = if self.queue.contains_key(&hit.project_id) {
                smol_secondary(fl!("modrinth-in-queue")).into()
            } else if installed {
                smol_secondary(fl!("modrinth-installed")).into()
            } else {
                void().into()
            };

            let main_content = column![
                text(fl!(
                    "modrinth-search-hit-title",
                    title = hit.title.as_str(),
                    author = hit.author.as_str()
                ))
                .size(SUB_TITLE_SIZE),
                status,
                container(
                    text(&hit.description)
                        .size(SMOL_TEXT_SIZE)
                        .ellipsis(text::Ellipsis::End)
                        .height(Fill)
                )
                .max_height(96),
                space::vertical(),
                category_footer
            ]
            .spacing(TIGHT_SPACING);

            let content = row![
                column![
                    icon,
                    space::vertical(),
                    stats_footer(crate::icons::download(), hit.downloads),
                    stats_footer(crate::icons::heart(), hit.follows)
                ],
                main_content.width(FillPortion(5))
            ]
            .padding(PAGE_PADDING)
            .spacing(FORM_SPACING);

            Element::from(
                mouse_area(
                    container(content)
                        .width(Fill)
                        .height(150)
                        .style(container::bordered_box),
                )
                .on_press(ModrinthMsg::ProjectSelected(Some(hit.project_id.clone())))
                .interaction(mouse::Interaction::Pointer),
            )
        } else {
            space().width(Fill).height(150).into()
        };

        sensor(card)
            .anticipate(100)
            .on_show(move |_| ModrinthMsg::ProjectPoppedIn(idx))
            .on_hide(ModrinthMsg::ProjectPoppedOut(idx))
            .into()
    }

    fn view_list_filtering<'a>(&self) -> Element<'_, ModrinthMsg> {
        center_x(
            column![
                row![
                    button(crate::icons::arrow_left())
                        .on_press_maybe(
                            (self.page != 1).then_some(ModrinthMsg::Page(self.page - 1))
                        )
                        .style(button::text),
                    text!("{} / {}", self.page, self.total_pages.unwrap_or(0)),
                    button(crate::icons::arrow_right())
                        .on_press_maybe(
                            (self.page != self.total_pages.unwrap_or(0))
                                .then_some(ModrinthMsg::Page(self.page + 1))
                        )
                        .style(button::text)
                ]
                .align_y(Center)
                .spacing(FORM_SPACING),
                row![
                    pick_list(Some(self.show_amount), PAGE_OPTIONS, |a| fl!(
                        "per-page",
                        number = a.to_string()
                    ))
                    .on_select(ModrinthMsg::ShowAmount),
                    pick_list(Some(self.index), INDEXES, |a| fl!(
                        "sort-by",
                        thing = fl!("modrinth-index", kind = a.to_string())
                    ))
                    .on_select(ModrinthMsg::Index)
                ]
                .align_y(Center)
                .spacing(TIGHT_SPACING)
            ]
            .align_x(Center)
            .spacing(TIGHT_SPACING),
        )
        .into()
    }

    fn project_picker_column<'a>(&self, mono_font: Font) -> Element<'_, ModrinthMsg> {
        let tooltip_text = match self.project_type {
            ModrinthProjectType::Mod => fl!("modrinth-show-unsupported-mod-tooltip"),
            ModrinthProjectType::Resourcepack => fl!("modrinth-show-unsupported-resource-tooltip"),
            ModrinthProjectType::Shader => fl!("modrinth-show-unsupported-shader-tooltip"),
            _ => String::new(),
        };

        column![
            tooltip(
                checkbox(self.show_unsupported)
                    .on_toggle(ModrinthMsg::ShowUnsupported)
                    .label(fl!("modrinth-show-unsupported")),
                quick_tooltip(tooltip_text),
                tooltip::Position::Right
            ),
            self.category_view(mono_font),
        ]
        .align_x(Center)
        .padding(PAGE_PADDING)
        .spacing(FORM_SPACING)
        .into()
    }

    fn mod_list<'a>(
        &self,
        mono_font: Font,
        metadata: &InstanceModrinthData,
    ) -> Element<'_, ModrinthMsg> {
        match &self.list {
            Loadable::NotAsked | Loadable::Loading => center(
                column![
                    Linear::new().width(128),
                    text(fl!("loading")).size(SUB_TITLE_SIZE)
                ]
                .align_x(Center)
                .spacing(TIGHT_SPACING),
            )
            .height(Fill)
            .into(),
            Loadable::Failed(e) => center(
                text(e.localize())
                    .font(mono_font)
                    .size(SUB_TITLE_SIZE)
                    .wrapping(text::Wrapping::WordOrGlyph),
            )
            .height(Fill)
            .into(),
            Loadable::Loaded(list) if list.is_empty() => center(
                column![
                    crate::icons::search_x(),
                    text(fl!("no-search-results")).size(SUB_TITLE_SIZE)
                ]
                .align_x(Center)
                .spacing(TIGHT_SPACING),
            )
            .height(Fill)
            .into(),
            Loadable::Loaded(list) => column![
                persistent(
                    scrollable(
                        keyed_column(list.iter().enumerate().map(|(idx, hit)| {
                            let installed = metadata.0.contains_key(&hit.project_id);

                            (idx, self.card_view(idx, hit, installed))
                        }))
                        .spacing(FORM_SPACING)
                        .width(Fill)
                        .height(Fill)
                    )
                    .spacing(SCROLLABLE_SPACING)
                    .height(FillPortion(2)),
                    &self.list_scrollable_tree
                ),
                self.view_list_filtering()
            ]
            .spacing(FORM_SPACING)
            .height(Fill)
            .width(Fill)
            .into(),
        }
    }

    fn view_project_version_picker<'a>(
        &self,
        state: &SelectedProject,
        mono_font: Font,
    ) -> Element<'_, ModrinthMsg> {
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
                text(fl!("loading")).size(SUB_TITLE_SIZE).into()
            }
            Some(Loadable::Failed(e)) => text(e.localize())
                .font(mono_font)
                .size(SUB_TITLE_SIZE)
                .wrapping(text::Wrapping::WordOrGlyph)
                .into(),
            Some(Loadable::Loaded(versions)) => column![
                combo_box(
                    versions,
                    &match self.project_type {
                        ModrinthProjectType::Mod => fl!("modrinth-version-pick-mod"),
                        ModrinthProjectType::Resourcepack =>
                            fl!("modrinth-version-pick-resourcepack"),
                        ModrinthProjectType::Shader => fl!("modrinth-version-pick-shader"),
                        _ => String::new(),
                    },
                    state.chosen_version.as_ref(),
                    ModrinthMsg::ProjectVersionSelected
                )
                .width(Fill),
                button(text(if delete {
                    fl!("modrinth-version-remove")
                } else {
                    fl!("modrinth-version-add")
                }))
                .on_press_maybe(
                    (delete || state.chosen_version.is_some())
                        .then_some(ModrinthMsg::ToggleProject)
                )
                .width(Fill)
                .style(if delete {
                    button::danger
                } else {
                    button::success
                })
            ]
            .spacing(FORM_SPACING)
            .align_x(Center)
            .into(),
        }
    }

    fn view_project<'a>(
        &self,
        state: &SelectedProject,
        theme: Theme,
        mono_font: Font,
    ) -> Element<'_, ModrinthMsg> {
        match self.cached_projects.get(&state.id) {
            None | Some(Loadable::NotAsked) | Some(Loadable::Loading) => {
                // again the none case here is very weird, shouldn't happen but rust can get angy
                center(
                    column![
                        Circular::new()
                            .size(SPINNER_LG_SIZE)
                            .bar_height(SPINNER_LG_BAR),
                        text(fl!("loading")).size(SUB_TITLE_SIZE)
                    ]
                    .spacing(TIGHT_SPACING)
                    .align_x(Center),
                )
                .into()
            }
            Some(Loadable::Failed(e)) => center(
                text(e.localize())
                    .font(mono_font)
                    .size(SUB_TITLE_SIZE)
                    .wrapping(text::Wrapping::WordOrGlyph),
            )
            .into(),
            Some(Loadable::Loaded(project)) => column![
                right(
                    button(crate::icons::x())
                        .on_press_with(|| ModrinthMsg::ProjectSelected(None))
                        .style(button::text)
                ),
                row![
                    project
                        .icon_url
                        .as_ref()
                        .map(|u| self.quick_icon(u))
                        .unwrap_or(crate::icons::mods().size(64.0).into()),
                    column![
                        text(&project.title),
                        text(&project.description)
                            .size(SMOL_TEXT_SIZE)
                            .height(Shrink)
                            .width(Fill)
                    ]
                    .spacing(TIGHT_SPACING)
                ]
                .spacing(TIGHT_SPACING)
                .align_y(Center),
                rule::horizontal(2),
                scrollable(
                    markdown::view(
                        &project.body,
                        markdown::Settings::with_style(markdown::Style {
                            inline_code_font: mono_font,
                            code_block_font: mono_font,
                            ..markdown::Style::from_palette(theme.seed())
                        })
                    )
                    .map(|link| ModrinthMsg::Link(LinkMsg::Dialog(Some(link))))
                )
                .spacing(SCROLLABLE_SPACING)
                .height(FillPortion(2)),
                rule::horizontal(2),
                self.view_project_version_picker(&state, mono_font)
            ]
            .spacing(PAGE_SPACING)
            .padding(PAGE_PADDING)
            .into(),
        }
    }

    fn main_content<'a>(
        &self,
        mono_font: Font,
        metadata: &InstanceModrinthData,
    ) -> Element<'_, ModrinthMsg> {
        column![
            text("Modrinth").size(PAGE_TITLE_SIZE),
            row![
                self.project_picker_column(mono_font),
                column![
                    text_input(&fl!("search"), &self.search)
                        .on_input(ModrinthMsg::SearchInput)
                        .width(Fill)
                        .icon(crate::icons::search_input()),
                    self.mod_list(mono_font, metadata)
                ]
                .spacing(PAGE_SPACING)
            ]
            .spacing(PAGE_SPACING)
            .padding(PAGE_PADDING),
            right(
                row![
                    text(fl!("modrinth-items-in-queue", number = self.queue.len())),
                    button(text(fl!("modrinth-download")))
                        .on_press_maybe((self.queue.len() > 0).then_some(ModrinthMsg::Download))
                        .style(button::success)
                ]
                .spacing(FORM_SPACING)
                .align_y(Center)
            )
        ]
        .width(FillPortion(2))
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    pub fn link_dialog<'a>(&self, link: &str, no_link_dialog: bool) -> Element<'_, LinkMsg> {
        column![
            text(fl!("link-open-warn", link = link))
                .size(SUB_TITLE_SIZE)
                .ellipsis(text::Ellipsis::Start),
            checkbox(no_link_dialog)
                .on_toggle(LinkMsg::AskToggle)
                .label(fl!("modrinth-dont-ask-again")),
            row![
                iced_dialog::button(fl!("yes"), LinkMsg::Open),
                iced_dialog::button(fl!("no"), LinkMsg::Dialog(None))
            ]
            .spacing(TIGHT_SPACING)
        ]
        .spacing(FORM_SPACING)
        .into()
    }

    pub fn view<'a>(
        &self,
        mono_font: Font,
        theme: Theme,
        no_link_dialog: bool,
        metadata: &InstanceModrinthData,
    ) -> Element<'_, ModrinthMsg> {
        let content: Element<'_, ModrinthMsg> = if let Some(ref project) = self.selected_project {
            row![
                self.main_content(mono_font, metadata),
                container(self.view_project(&project, theme, mono_font))
                    .style(weakest_container)
                    .width(Fill)
                    .height(Fill)
            ]
            .padding(PAGE_PADDING)
            .spacing(FORM_SPACING)
            .into()
        } else {
            self.main_content(mono_font, metadata).into()
        };

        let Some(link) = self.link_dialog.as_ref() else {
            return content;
        };

        dialog(
            true,
            content,
            self.link_dialog(link, no_link_dialog)
                .map(ModrinthMsg::Link),
        )
        .title(fl!("link-open-title"))
        .max_width(350)
        .max_height(500)
        .into()
    }
}

impl App {
    pub(crate) fn view_modrinth<'a>(&'a self, state: &'a ModrinthState) -> Element<'a, Message> {
        let Some(inst) = self
            .cached_instances
            .maybe_get()
            .and_then(|c| c.iter().find(|i| i.path == state.selected_instance))
        else {
            return void().into();
        };

        state
            .view(
                self.monospace_font(),
                self.current_theme(),
                self.settings.no_link_dialog,
                &inst.rinth_meta,
            )
            .map(Message::ModrinthMsg)
            .into()
    }
}
