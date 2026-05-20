use iced::widget::{markdown, sensor};
use iced::{
    Alignment::Center,
    Background, Color, ContentFit, Element, Font,
    Length::{Fill, FillPortion, Shrink},
    Theme, border,
    widget::{
        Column, Row, button, center, center_x, column, container, image, mouse_area, pick_list,
        row, rule, space, svg, text, text_input, tooltip,
    },
};
use iced_dialog::Dialog;
use sweeten::{scrollable, toggler};

use crate::instances::{Instance, Loader};
use crate::{
    SYSTEM_TIME_ZONE, fl,
    handlers::modrinth::{ModrinthMsg, ModrinthState, PAGE_OPTIONS},
    icons::SEARCH_TEXT_INPUT_ICON,
    modrinth::{ModrinthCategoryUnit, ModrinthProjectType, ModrinthSearchHit, ModrinthSearchIndex},
    stylefns::{button_with_radius, quick_tooltip},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SCROLLABLE_SPACING,
        SECTION_HEADER_SIZE, SUB_TITLE_SIZE, TIGHT_SPACING,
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
            Some(handle) => Element::from(svg::Svg::new(handle).width(20).height(20).style(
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

const PROJECT_TYPES: [(&str, ModrinthProjectType, crate::icons::Icon); 3] = [
    ("mods", ModrinthProjectType::Mod, crate::icons::mods()),
    (
        "resource",
        ModrinthProjectType::Resourcepack,
        crate::icons::resourcepacks(),
    ),
    (
        "shader",
        ModrinthProjectType::Shader,
        crate::icons::shaderpacks(),
    ),
];

const INDEXES: [ModrinthSearchIndex; 5] = [
    ModrinthSearchIndex::Downloads,
    ModrinthSearchIndex::Relevance,
    ModrinthSearchIndex::Follows,
    ModrinthSearchIndex::Updated,
    ModrinthSearchIndex::Newest,
];

impl ModrinthState {
    fn project_types<'a>(&self, instance: &Instance) -> Element<'_, ModrinthMsg> {
        let count = PROJECT_TYPES.len() - 1;

        PROJECT_TYPES
            .into_iter()
            .enumerate()
            .fold(
                Column::new().spacing(1),
                |mut col, (index, (term, kind, icon))| {
                    let border = if index == count {
                        border::bottom(5)
                    } else if index == 0 {
                        border::top(5)
                    } else {
                        border::radius(0)
                    };

                    let selected = self.project_type == kind;

                    let available = if kind == ModrinthProjectType::Mod {
                        instance.metadata.install.loader() != Loader::Vanilla
                    } else {
                        true
                    };

                    col = col.push(
                        button(
                            row![
                                icon,
                                center_x(text(fl!("mc-terms", term = term, number = 3)))
                            ]
                            .spacing(2.0),
                        )
                        .style(button_with_radius(
                            if !available {
                                button::subtle
                            } else if selected {
                                button::primary
                            } else {
                                button::secondary
                            },
                            border,
                        ))
                        .on_press_maybe(available.then(|| ModrinthMsg::ProjectType(kind)))
                        .width(Fill),
                    );

                    col
                },
            )
            .into()
    }

    fn category_view<'a>(&self, mono_font: Font) -> Element<'_, ModrinthMsg> {
        match self.categories.get(&self.project_type) {
            None => {
                let children: [Element<'_, ModrinthMsg>; 2] =
                    if let Some(ref error) = self.category_error {
                        [
                            text(fl!("something-went-wrong")).into(),
                            text(error).font(mono_font).into(),
                        ]
                    } else {
                        [
                            Linear::new().into(),
                            text(fl!("loading")).size(SUB_TITLE_SIZE).into(),
                        ]
                    };

                center(
                    Column::with_children(children)
                        .align_x(Center)
                        .spacing(TIGHT_SPACING),
                )
                .height(Fill)
                .into()
            }
            Some(categories) => column![
                text(fl!("modrinth-category-title")).size(SECTION_HEADER_SIZE),
                text_input("", &self.category_search)
                    .on_input(ModrinthMsg::CategorySearch)
                    .icon(SEARCH_TEXT_INPUT_ICON),
                scrollable(
                    Column::with_children(
                        categories
                            .iter()
                            .filter(|c| c.name.contains(&self.category_search))
                            .map(|item| {
                                let selected = self.category_type.contains(&item);
                                button(construct_category_content(item, false))
                                    .width(Fill)
                                    .style(if selected {
                                        button::primary
                                    } else {
                                        button::secondary
                                    })
                                    .width(Fill)
                                    .on_press_with(|| ModrinthMsg::SetCategoryType(item.clone()))
                                    .into()
                            })
                    )
                    .spacing(TIGHT_SPACING)
                )
                .spacing(SCROLLABLE_SPACING)
            ]
            .align_x(Center)
            .spacing(TIGHT_SPACING)
            .into(),
        }
    }

    fn quick_icon<'a>(&self, url: &'a str, cached: bool) -> Element<'a, ModrinthMsg> {
        let content = if url.is_empty() {
            Element::from(crate::icons::question().size(64.0))
        } else if let Some(handle) = self.icon_cache.get(url)
            && (if cached {
                self.visible_icons.contains(url)
            } else {
                true
            })
        {
            image(handle)
                .height(64.0)
                .width(64.0)
                .content_fit(ContentFit::Cover)
                .into()
        } else {
            Circular::new().size(64.0).into()
        };

        if !cached {
            return content;
        }

        sensor(content)
            .on_show(|_| ModrinthMsg::ImageVisible(url.to_owned()))
            .on_hide(ModrinthMsg::ImageInvisible(url.to_owned()))
            .into()
    }

    fn card_view<'a>(&'a self, hit: &'a ModrinthSearchHit) -> Element<'a, ModrinthMsg> {
        let color = hit.color.map(|numb| {
            let r = (numb >> 16) as u8;
            let g = (numb >> 8) as u8;
            let b = numb as u8;
            Color::from_rgb8(r, g, b)
        });

        let icon = self.quick_icon(&hit.icon_url, true);

        let all_categories = self.categories.get(&self.project_type);

        let category_footer = if let Some(total_categories) = all_categories {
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

        let download_footer = row![crate::icons::download(), text(fmt_downloads(hit.downloads))]
            .spacing(TIGHT_SPACING);

        let main_content = column![
            text(&hit.title).size(SUB_TITLE_SIZE),
            text(&hit.description)
                .size(12.0)
                .height(Shrink)
                .ellipsis(text::Ellipsis::End),
            space().height(50),
            row![download_footer, category_footer].spacing(TIGHT_SPACING)
        ]
        .spacing(TIGHT_SPACING);

        let content = row![icon, main_content.width(FillPortion(5))]
            .padding(PAGE_PADDING)
            .spacing(FORM_SPACING);

        let card = container(content)
            .width(Fill)
            .max_height(350)
            .style(container::bordered_box);
        // .style(move |theme: &Theme| {
        //     if let Some(color) = color {
        //         let palette = theme.palette();
        //         let seed = theme.seed();
        //         let mixed = palette.background.neutral.color.mix(color, 0.5);
        //         let mut oklch = Color::into_oklch(mixed);
        //
        //         oklch.l = oklch.l.clamp(0.35, 0.72);
        //         oklch.c = oklch.c.min(0.12);
        //
        //         let bg = Color::from_oklch(oklch);
        //         let mut style = container::background(Background::Color(bg));
        //         style.text_color = Some(if seed.text.is_readable_on(bg) {
        //             seed.text
        //         } else {
        //             palette.primary.base.text
        //         });
        //         style
        //     } else {
        //         container::primary(theme)
        //     }
        // });

        button(card)
            .style(button::text)
            .on_press_with(|| ModrinthMsg::ProjectSelected(Some(hit.project_id.clone()))) // lazy build
            .into()
    }

    fn view_page_switch<'a>(&self) -> Element<'_, ModrinthMsg> {
        center_x(
            row![
                button(crate::icons::arrow_left())
                    .on_press_maybe((self.page != 1).then(|| ModrinthMsg::Page(self.page - 1))),
                text(format!("{} / {}", self.page, self.total_pages.unwrap_or(0))),
                button(crate::icons::arrow_right()).on_press_maybe(
                    (self.page != self.total_pages.unwrap_or(0))
                        .then(|| ModrinthMsg::Page(self.page + 1))
                )
            ]
            .align_y(Center)
            .spacing(FORM_SPACING),
        )
        .into()
    }

    fn project_picker_column<'a>(
        &self,
        mono_font: Font,
        instance: &Instance,
    ) -> Element<'_, ModrinthMsg> {
        column![
            tooltip(
                toggler(self.show_unsupported)
                    .on_toggle(ModrinthMsg::ShowUnsupported)
                    .label(fl!("modrinth-show-unsupported")),
                quick_tooltip(fl!("modrinth-show-unsupported-tooltip")),
                tooltip::Position::Right
            ),
            text(fl!("modrinth-search-type-title")).size(SECTION_HEADER_SIZE),
            self.project_types(instance),
            rule::horizontal(2),
            self.category_view(mono_font)
        ]
        .align_x(Center)
        .padding(PAGE_PADDING)
        .spacing(FORM_SPACING)
        .into()
    }

    fn mod_list<'a>(&self, mono_font: Font) -> Element<'_, ModrinthMsg> {
        match self.list.as_ref() {
            None => {
                let children: [Element<'_, ModrinthMsg>; 2] =
                    if let Some(ref error) = self.category_error {
                        [
                            text(fl!("something-went-wrong")).into(),
                            text(error).font(mono_font).into(),
                        ]
                    } else {
                        [
                            Linear::new().into(),
                            text(fl!("loading")).size(SUB_TITLE_SIZE).into(),
                        ]
                    };

                center(
                    Column::with_children(children)
                        .align_x(Center)
                        .spacing(TIGHT_SPACING),
                )
                .height(Fill)
                .into()
            }
            Some(l) if l.is_empty() => center(
                column![
                    crate::icons::search_x(),
                    text(fl!("no-search-results")).size(SUB_TITLE_SIZE),
                ]
                .align_x(Center)
                .spacing(TIGHT_SPACING),
            )
            .height(Fill)
            .into(),
            Some(list) => column![
                scrollable(
                    Column::with_children(list.iter().map(|hit| self.card_view(hit)))
                        .width(Fill)
                        .height(Fill)
                        .spacing(FORM_SPACING),
                )
                .spacing(SCROLLABLE_SPACING)
                .height(FillPortion(2))
                .id(self.list_scrollable_id.clone()),
                self.view_page_switch(),
                center_x(
                    row![
                        text(fl!("per-page")),
                        pick_list(Some(self.show_amount), PAGE_OPTIONS, |a| a.to_string())
                            .on_select(ModrinthMsg::ShowAmount),
                        text(fl!("sort-by")),
                        pick_list(Some(self.index), INDEXES, |a| fl!(
                            "modrinth-index",
                            kind = a.to_string()
                        ))
                        .on_select(ModrinthMsg::Index)
                    ]
                    .align_y(Center)
                    .spacing(TIGHT_SPACING)
                )
            ]
            .spacing(FORM_SPACING)
            .height(Fill)
            .width(Fill)
            .into(),
        }
    }

    fn main_content<'a>(&self, mono_font: Font, instance: &Instance) -> Element<'_, ModrinthMsg> {
        column![
            text("Modrinth").size(PAGE_TITLE_SIZE),
            row![
                self.project_picker_column(mono_font, instance),
                column![
                    text_input(&fl!("search-and-enter"), &self.search)
                        .on_input(ModrinthMsg::SearchInput)
                        .on_submit(ModrinthMsg::Search)
                        .icon(SEARCH_TEXT_INPUT_ICON),
                    self.mod_list(mono_font)
                ]
                .spacing(PAGE_SPACING)
            ]
            .spacing(PAGE_SPACING)
            .padding(PAGE_PADDING)
        ]
        .width(FillPortion(2))
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    fn view_project<'a>(&self, project: &str, theme: Theme) -> Element<'_, ModrinthMsg> {
        let Some(info) = self.cached_projects.get(project) else {
            return center(
                column![Linear::new(), text(fl!("loading")).size(SUB_TITLE_SIZE)]
                    .spacing(TIGHT_SPACING)
                    .align_x(Center),
            )
            .into();
        };

        column![
            button(crate::icons::x())
                .on_press_with(|| ModrinthMsg::ProjectSelected(None))
                .style(button::text),
            row![
                self.quick_icon(&info.icon_url, false),
                column![
                    text(&info.title).size(PAGE_TITLE_SIZE),
                    text(&info.description)
                        .size(12.0)
                        .height(Shrink)
                        .width(Fill),
                ]
                .spacing(TIGHT_SPACING)
            ]
            .align_y(Center)
            .spacing(TIGHT_SPACING),
            rule::horizontal(2),
            scrollable(
                markdown::view(&info.body, theme).map(|link| ModrinthMsg::LinkDialog(Some(link)))
            )
            .spacing(SCROLLABLE_SPACING)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }

    pub fn view<'a>(
        &self,
        mono_font: Font,
        theme: Theme,
        instance: &Instance,
    ) -> Element<'_, ModrinthMsg> {
        let content: Element<'_, ModrinthMsg> = if let Some(ref project) = self.selected_project {
            // try a fixed row; there appears to be a hard iced crash with iced_split sometimes and it's not my fault pretty much but I need to somehow solve it and not ship it into production.
            // SO, what we will do is just make a fixed sidebar; the clamped split doesn't give much use anyway...
            row![
                self.main_content(mono_font, instance),
                container(self.view_project(&project, theme))
                    .style(|theme: &Theme| {
                        let palette = theme.palette();
                        container::background(Background::Color(palette.background.weaker.color))
                    })
                    .width(Fill)
                    .height(Fill)
            ]
            .padding(PAGE_PADDING)
            .spacing(FORM_SPACING)
            .into()
        } else {
            self.main_content(mono_font, instance).into()
        };

        let Some(ref link) = self.link_dialog else {
            return content;
        };

        Dialog::with_buttons(
            true,
            content,
            text(fl!("link-open-warn", link = link)).ellipsis(text::Ellipsis::End),
            vec![
                iced_dialog::button(fl!("yes"), ModrinthMsg::LinkOpen).into(),
                iced_dialog::button(fl!("no"), ModrinthMsg::LinkDialog(None)).into(),
            ],
        )
        .title(fl!("link-open-title"))
        .into()
    }
}
