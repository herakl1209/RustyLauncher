use iced::{
    Alignment::Center,
    Background, Element, Font,
    Length::{Fill, Shrink},
    Theme, border, font,
    widget::{button, container, row, text},
};

use crate::utils::{FORM_SPACING, PAGE_PADDING};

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

fn sidebar_button_style(theme: &Theme, status: button::Status, is_active: bool) -> button::Style {
    let palette = theme.palette();
    let mut style = button::text(theme, status);

    style.border = border::rounded(2);

    if is_active {
        style.background = Some(Background::Color(palette.background.neutral.color));
        style.text_color = palette.primary.base.color;
        return style;
    }

    match status {
        button::Status::Hovered | button::Status::Pressed => {
            style.background = Some(Background::Color(palette.background.neutral.color));
            style.text_color = palette.primary.base.color;
        }
        _ => {}
    }

    style
}

// pub const INTER_BOLD: Font = Font {
//     family: Family::Name("Inter"),
//     weight: font::Weight::Bold,
//     ..Font::DEFAULT
// };
pub const BOLD_FONT: Font = Font::DEFAULT.weight(font::Weight::Bold);

pub fn sidebar_button<'a, Message: 'a>(
    icon: crate::icons::Icon,
    label: impl text::IntoFragment<'a>,
    is_active: bool,
) -> button::Button<'a, Message> {
    button(
        row![
            icon,
            text(label)
                .font(if is_active { BOLD_FONT } else { Font::DEFAULT })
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
            container::background(Background::Color(palette.background.weaker.color))
        })
        .padding(PAGE_PADDING)
        .width(200)
        .into()
}
