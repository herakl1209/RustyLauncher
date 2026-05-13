use iced::{
    Element, Theme, border,
    widget::{button, container, text, tooltip},
};

pub fn rounded_tooltip<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    tooltip_text: impl text::IntoFragment<'a>,
) -> Element<'a, Message> {
    tooltip(
        content.into(),
        container(text(tooltip_text))
            .style(container::rounded_box)
            .max_width(250),
        tooltip::Position::FollowCursor,
    )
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
