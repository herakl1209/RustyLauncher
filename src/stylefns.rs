use iced::{
    Background, Border, Center, Element, Fill, Shadow, Shrink, Theme, border,
    theme::palette,
    widget::{button, column, container, row, text, text_input},
};
use sweeten::widget::progress_bar;

use crate::{
    DEFAULT_FONT_MEDIUM,
    utils::{
        FORM_SPACING, PAGE_PADDING, PAGE_TITLE_SIZE, SECTION_HEADER_SIZE, SMOL_TEXT_SIZE,
        TIGHT_SPACING,
    },
};

pub fn weakest_container(t: &Theme) -> container::Style {
    let palette = t.palette();
    container::background(Background::Color(palette.background.weakest.color))
}

pub fn button_with_radius(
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

fn styled_button(pair: palette::Pair) -> button::Style {
    button::Style {
        background: Some(Background::Color(pair.color)),
        text_color: pair.text,
        border: border::rounded(2),
        ..button::Style::default()
    }
}

fn disabled_button(style: button::Style) -> button::Style {
    button::Style {
        background: style
            .background
            .map(|background| background.scale_alpha(0.5)),
        text_color: style.text_color.scale_alpha(0.5),
        ..style
    }
}

pub fn weak_button(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.palette();
    let base = styled_button(palette.background.weak);

    match status {
        button::Status::Active | button::Status::Pressed => base,
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(palette.background.neutral.color)),
            ..base
        },
        button::Status::Disabled => disabled_button(base),
    }
}

pub fn weakest_button(theme: &Theme, status: button::Status) -> button::Style {
    let palette = theme.palette();
    let base = styled_button(palette.background.weakest);

    match status {
        button::Status::Active | button::Status::Pressed => base,
        button::Status::Hovered => button::Style {
            background: Some(Background::Color(palette.background.weaker.color)),
            ..base
        },
        button::Status::Disabled => disabled_button(base),
    }
}

pub fn text_input_with_radius(
    f: impl Fn(&Theme, text_input::Status) -> text_input::Style,
    r: impl Into<border::Radius>,
) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    let r = r.into();
    move |t, s| {
        let mut style = f(t, s);
        style.border.radius = r;
        style
    }
}

fn sidebar_button_style(theme: &Theme, status: button::Status, is_active: bool) -> button::Style {
    let palette = theme.palette();
    let mut style = button::text(theme, status);

    style.border = border::rounded(2);

    if is_active {
        style.background = Some(Background::Color(palette.background.weaker.color));
        style.text_color = palette.background.weaker.text;
        return style;
    }

    match status {
        button::Status::Hovered | button::Status::Pressed => {
            style.background = Some(Background::Color(palette.background.weaker.color));
            style.text_color = palette.background.weaker.text;
        }
        _ => {}
    }

    style
}

pub fn sidebar_button<'a, Message: 'a>(
    icon: crate::icons::Icon,
    label: impl text::IntoFragment<'a>,
    is_active: bool,
) -> button::Button<'a, Message> {
    button(
        row![
            icon,
            text(label)
                .ellipsis(text::Ellipsis::End)
                .width(Fill)
                .center()
        ]
        .spacing(FORM_SPACING)
        .align_y(Center)
        .width(Fill)
        .height(Fill),
    )
    .width(Fill)
    .height(Shrink)
    .style(move |theme: &Theme, status: button::Status| {
        sidebar_button_style(theme, status, is_active)
    })
}

pub fn sidebar<'a, Message: 'a>(elements: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(elements.into())
        .padding(PAGE_PADDING)
        .width(200)
        .style(weakest_container)
        .into()
}

pub fn progress_bar_style(theme: &Theme) -> progress_bar::Style {
    let mut style = progress_bar::primary(theme);
    style.border = border::rounded(6.0);
    style
}

pub fn settings_row<'a, Message>(
    title: String,
    action: impl Into<Element<'a, Message>>,
) -> Element<'a, Message>
where
    Message: 'a + Clone,
{
    row![text(title).width(Fill), action.into()]
        .align_y(Center)
        .into()
}

pub fn settings_with_info<'a, Message>(
    setting: impl Into<Element<'a, Message>>,
    info_text: String,
) -> Element<'a, Message>
where
    Message: 'a + Clone,
{
    column![
        setting.into(),
        text(info_text).size(SMOL_TEXT_SIZE).style(text::secondary)
    ]
    .spacing(TIGHT_SPACING)
    .into()
}

// this isnt exactly a "stylefn", but rather a helper function to style dialog without any headaches from the caller's site
pub fn dialog<'a, Message>(
    is_open: bool,
    base: impl Into<Element<'a, Message>>,
    content: impl Into<Element<'a, Message>>,
) -> iced_dialog::Dialog<'a, Message>
where
    Message: 'a + Clone,
{
    iced_dialog::dialog(is_open, base, content).container_style(|theme: &Theme| {
        let palette = theme.palette();

        container::Style {
            text_color: None,
            background: Some(Background::Color(palette.background.base.color)),
            border: Border {
                color: palette.background.neutral.color,
                width: 1.0,
                radius: border::radius(4.0),
            },
            shadow: Shadow::default(),
            snap: false,
        }
    })
}

pub fn page_title<'a, Message>(title: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    text(title)
        .size(PAGE_TITLE_SIZE)
        .font(DEFAULT_FONT_MEDIUM)
        .into()
}

pub fn section_title<'a, Message>(title: impl text::IntoFragment<'a>) -> Element<'a, Message> {
    text(title)
        .size(SECTION_HEADER_SIZE)
        .font(DEFAULT_FONT_MEDIUM)
        .into()
}
