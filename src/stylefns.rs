use iced::{
    Alignment::Center,
    Background, Border, Color, Element,
    Length::{Fill, Shrink},
    Shadow, Theme, border, color,
    widget::{button, column, container, radio, row, text, text_input},
};
use sweeten::widget::progress_bar;

use crate::utils::{FORM_SPACING, PAGE_PADDING, SMOL_TEXT_SIZE, TIGHT_SPACING};

pub fn quick_tooltip<'a, Message: 'a>(
    tooltip_text: impl text::IntoFragment<'a>,
) -> Element<'a, Message> {
    container(text(tooltip_text))
        .style(container::rounded_box)
        .max_width(250)
        .into()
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
        .style(|theme: &Theme| {
            let palette = theme.palette();
            container::background(Background::Color(palette.background.weakest.color))
        })
        .padding(PAGE_PADDING)
        .width(200)
        .into()
}

pub fn progress_bar_style(theme: &Theme) -> progress_bar::Style {
    let mut style = progress_bar::primary(theme);
    style.border = border::rounded(6.0);
    style
}

pub fn inverted_radio(theme: &Theme, status: radio::Status) -> radio::Style {
    let palette = theme.palette();
    let default_style = radio::default(theme, status);
    radio::Style {
        background: Background::Color(match status {
            radio::Status::Active { is_selected } => {
                if is_selected {
                    palette.primary.base.color
                } else {
                    Color::TRANSPARENT
                }
            }
            radio::Status::Hovered { is_selected } => {
                if is_selected {
                    palette.primary.weak.color
                } else {
                    palette.primary.strong.color
                }
            }
        }),
        dot_color: color!(0x111111),
        ..default_style
    }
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
            background: Some(Background::Color(palette.background.weakest.color)),
            border: Border {
                color: palette.background.weaker.color,
                width: 2.0,
                radius: border::radius(4.0),
            },
            shadow: Shadow::default(),
            snap: false,
        }
    })
}
