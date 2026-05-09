use iced::{
    Alignment::Center,
    Background, Color, ContentFit, Element,
    Length::{Fill, FillPortion, Shrink},
    Theme, border,
    widget::{
        Column, Row, button, center, column, container, image, row, rule, space, svg, text,
        text_input, tooltip,
    },
};
use sweeten::{pick_list, scrollable, toggler};

use crate::{
    fl,
    handlers::modrinth::{ModrinthMsg, ModrinthState, PAGE_OPTIONS},
    modrinth::{ModrinthCategoryUnit, ModrinthProjectType},
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_SPACING, PAGE_TITLE_SIZE, SECTION_HEADER_SIZE,
        SUB_TITLE_SIZE, TIGHT_SPACING,
    },
    widgets::Linear,
};

fn button_with_radius(
    f: impl Fn(&Theme, button::Status) -> button::Style,
    r: impl Into<border::Radius>,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    let r = r.into();
    move |t, s| {
        let mut style = f(t, s);
        style.border.radius = r;
        style
    }
}

fn construct_category_content<'a>(
    category: &'a ModrinthCategoryUnit,
    width: f32,
) -> Element<'a, ModrinthMsg> {
    row![
        category
            .icon
            .clone()
            .map(|icon| svg::Svg::new(icon).width(20).height(20).style(
                |theme: &iced::Theme, _status: svg::Status| {
                    let seed = theme.seed();
                    svg::Style {
                        color: Some(seed.text),
                    }
                }
            )),
        text(&category.name)
            .width(Fill)
            .center()
            .height(20)
            .ellipsis(text::Ellipsis::End)
    ]
    .width(width)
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

impl ModrinthState {
    pub fn view<'a>(&self) -> Element<'_, ModrinthMsg> {
        let project_types = [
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
        let count = project_types.len() - 1;
        let category_info = self.categories.get(&self.project_type);

        column![
            text("Modrinth").size(PAGE_TITLE_SIZE),
            row![
                // Category/type picker -> List
                column![
                    tooltip(
                        toggler(self.show_unsupported)
                            .on_toggle(ModrinthMsg::ShowUnsupported)
                            .label(fl!("modrinth-show-unsupported")),
                        container(text(fl!(
                            "modrinth-show-unsupported-tooltip",
                            kind = self.project_type.to_string()
                        )))
                        .max_width(250)
                        .style(container::rounded_box),
                        tooltip::Position::FollowCursor
                    ),
                    text(fl!("modrinth-search-type-title"))
                        .size(SECTION_HEADER_SIZE)
                        .align_x(Center),
                    project_types.into_iter().enumerate().fold(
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

                            col = col.push(
                                button(
                                    row![icon, text(fl!("mc-terms", term = term, number = 3))]
                                        .spacing(2.0),
                                )
                                .style(button_with_radius(
                                    if selected {
                                        button::primary
                                    } else {
                                        button::secondary
                                    },
                                    border,
                                ))
                                .on_press(ModrinthMsg::ProjectType(kind))
                                .width(Fill),
                            );

                            col
                        }
                    ),
                    rule::horizontal(5),
                    category_info
                        .map(|categories| {
                            Element::from(
                                column![
                                    text(fl!("modrinth-category-title")).size(SECTION_HEADER_SIZE),
                                    text_input(&fl!("search"), &self.category_search)
                                        .on_input(ModrinthMsg::CategorySearch),
                                    scrollable(
                                        categories
                                            .iter()
                                            .filter(|c| c.name.contains(&self.category_search))
                                            .fold(
                                                Column::new()
                                                    .padding(PAGE_PADDING)
                                                    .spacing(TIGHT_SPACING),
                                                |mut col, category| {
                                                    let selected =
                                                        self.category_type.contains(category);
                                                    col = col.push(
                                                        button(construct_category_content(
                                                            category, 150.0,
                                                        ))
                                                        .width(Fill)
                                                        .style(if selected {
                                                            button::primary
                                                        } else {
                                                            button::secondary
                                                        })
                                                        .on_press_with(|| {
                                                            ModrinthMsg::SetCategoryType(
                                                                category.clone(),
                                                            )
                                                        }),
                                                    );

                                                    col
                                                },
                                            )
                                    )
                                    .height(Fill)
                                ]
                                .align_x(Center)
                                .spacing(TIGHT_SPACING),
                            )
                        })
                        .unwrap_or(
                            container(center(
                                column![Linear::new(), text(fl!("loading"))]
                                    .align_x(Center)
                                    .spacing(TIGHT_SPACING)
                            ))
                            .height(300)
                            .into()
                        ),
                ]
                .align_x(Center)
                .padding(PAGE_PADDING)
                .spacing(FORM_SPACING)
                .width(FillPortion(1))
                .height(Fill),
                space().width(100),
                column![
                    row![
                        text_input(&fl!("search-and-enter"), &self.search)
                            .on_input(ModrinthMsg::SearchInput)
                            .on_submit(ModrinthMsg::Search),
                        pick_list(
                            PAGE_OPTIONS,
                            Some(self.show_amount),
                            ModrinthMsg::ShowAmount
                        ),
                    ]
                    .spacing(2),
                    scrollable(
                        self.list
                            .as_ref()
                            .map(|list| {
                                list.iter()
                                    .fold(
                                        Column::new().width(Fill).spacing(FORM_SPACING),
                                        |mut col, hit| {
                                            let color = hit.color.map(|numb| {
                                                let r = (numb >> 16) as u8;
                                                let g = (numb >> 8) as u8;
                                                let b = numb as u8;
                                                Color::from_rgb8(r, g, b)
                                            });

                                            let content_column = row![
                                                self.icon_cache.get(&hit.icon_url).map(|handle| {
                                                    image(handle)
                                                        .height(64)
                                                        .width(64)
                                                        .content_fit(ContentFit::Cover)
                                                }),
                                                column![
                                                    text(&hit.title).size(SUB_TITLE_SIZE),
                                                    text(&hit.description).size(12.0),
                                                    space::vertical(),
                                                    row![
                                                        crate::icons::download(),
                                                        text(fmt_downloads(hit.downloads)),
                                                        space().width(15),
                                                        category_info.map(|available_categories| {
                                                            hit.categories.iter().take(3).fold(
                                                                Row::new().spacing(TIGHT_SPACING),
                                                                |mut col, category| {
                                                                    let Some(found_category) =
                                                                        available_categories
                                                                            .iter()
                                                                            .find(|a| {
                                                                                &a.name == category
                                                                            })
                                                                    else {
                                                                        return col;
                                                                    };

                                                                    col = col.push(
                                                                        construct_category_content(
                                                                            found_category,
                                                                            96.0,
                                                                        ),
                                                                    );

                                                                    col
                                                                },
                                                            )
                                                        })
                                                    ]
                                                    .width(Fill)
                                                    .height(20)
                                                    .align_y(Center)
                                                    .spacing(TIGHT_SPACING)
                                                ]
                                                .padding([10, 5])
                                                .spacing(TIGHT_SPACING)
                                            ]
                                            .spacing(TIGHT_SPACING);

                                            col = col.push(
                                                container(content_column)
                                                    .width(Fill)
                                                    .height(200)
                                                    .style(move |theme: &Theme| {
                                                        if let Some(col) = color {
                                                            let palette = theme.palette();

                                                            container::background(
                                                                Background::Color(col.mix(
                                                                    palette.background.weak.color,
                                                                    0.6,
                                                                )),
                                                            )
                                                        } else {
                                                            container::primary(theme)
                                                        }
                                                    }),
                                            );

                                            col
                                        },
                                    )
                                    .push(center(
                                        row![
                                            button(crate::icons::arrow_left()).on_press_maybe(
                                                (self.page != 1)
                                                    .then(|| ModrinthMsg::Page(self.page - 1))
                                            ),
                                            text(format!(
                                                "{}..{}",
                                                self.page,
                                                self.total_pages.unwrap_or(0)
                                            )),
                                            button(crate::icons::arrow_right()).on_press_maybe(
                                                (self.page != self.total_pages.unwrap_or(0))
                                                    .then(|| ModrinthMsg::Page(self.page + 1))
                                            )
                                        ]
                                        .align_y(Center)
                                        .spacing(FORM_SPACING),
                                    ))
                                    .into()
                            })
                            .unwrap_or(Element::from(center(
                                column![Linear::new(), text(fl!("loading"))]
                                    .align_x(Center)
                                    .spacing(TIGHT_SPACING)
                            )))
                    )
                    .id(self.list_scrollable_id.clone())
                    .height(Fill)
                    .width(Fill)
                ]
                .spacing(TIGHT_SPACING)
            ]
            .height(Fill)
            .width(Fill)
            .spacing(PAGE_SPACING)
        ]
        .spacing(PAGE_SPACING)
        .padding(PAGE_PADDING)
        .into()
    }
}
