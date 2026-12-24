use iced::{
    Background, Border, Center, Fill,
    Length::{Fit, Shrink},
    Theme, Widget, border, color, mouse,
    theme::palette,
    time,
    widget::{column, container, mouse_area, rich_text, row, span, text, text::IntoFragment},
};
use iced_palace::widget::capsule;
use sweeten::widget::{Button, button, progress_bar};

use crate::icons::Icon;

pub const PAIR_SPACING: u32 = 4;
pub const ITEM_SPACING: u32 = 8;
pub const PAGE_SPACING: u32 = 12;

pub const SMOL_PADDING: u16 = 4;
pub const ITEM_PADDING: u16 = 12;
pub const PAGE_PADDING: u16 = 16;
pub const DIALOG_PADDING: u16 = 24;

pub const SCROLLABLE_SPACING: u32 = 4;

pub const SECONDARY_TEXT_SIZE: u32 = 12;

pub const TOOLTIP_PADDING: u16 = 4;
pub const TOOLTIP_GAP: u32 = 8;
pub const TOOLTIP_EXTRA_INFO_DELAY: time::Duration = time::Duration::from_millis(300);

pub fn weakest_container(t: &Theme) -> container::Style {
    let palette = t.palette();
    container::background(Background::Color(palette.background.weakest.color))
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
        button::Status::Focused { is_hovered } => button::Style {
            border: Border {
                color: palette.background.strong.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.background.neutral.color))
            } else {
                base.background
            },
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
        button::Status::Focused { is_hovered } => button::Style {
            border: Border {
                color: palette.background.strongest.color,
                width: 2.0,
                ..base.border
            },
            background: if is_hovered {
                Some(Background::Color(palette.background.weaker.color))
            } else {
                base.background
            },
            ..base
        },
        button::Status::Disabled => disabled_button(base),
    }
}

pub fn link_button<Message>(text: String, on_press: Message) -> impl Widget<Message>
where
    Message: 'static + Clone,
{
    capsule(move |hovered: bool| {
        mouse_area(
            rich_text![span(text.clone()).underline(hovered),]
                .on_link_click(iced::never)
                .style(text::primary),
        )
        .on_enter(capsule::Event::Set(true))
        .on_exit(capsule::Event::Set(false))
        .on_press(capsule::Event::Message(on_press.clone()))
        .interaction(mouse::Interaction::Pointer)
    })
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
        style.background = Some(Background::Color(palette.background.weaker.color));
        style.text_color = palette.background.weaker.text;
        return style;
    }

    match status {
        button::Status::Hovered | button::Status::Pressed | button::Status::Focused { .. } => {
            style.background = Some(Background::Color(palette.background.weaker.color));
            style.text_color = palette.background.weaker.text;
        }
        _ => {}
    }

    style
}

pub fn sidebar_button<'a, Message: 'a>(
    icon: Icon,
    label: impl text::IntoFragment<'a>,
    is_active: bool,
) -> Button<'a, Message, impl Widget<Message>>
where
    Message: 'a + Clone,
{
    button(
        row![
            icon.view(),
            text(label)
                .ellipsis(text::Ellipsis::End)
                .width(Fill)
                .center()
        ]
        .spacing(PAIR_SPACING)
        .align_y(Center)
        .width(Fill)
        .height(Fill),
    )
    .width(Fill)
    .height(Shrink)
    .style(move |theme: &iced::Theme, status: button::Status| {
        sidebar_button_style(theme, status, is_active)
    })
}

pub fn progress_bar_with_radius(
    f: impl Fn(&Theme) -> progress_bar::Style,
    r: impl Into<border::Radius>,
) -> impl Fn(&Theme) -> progress_bar::Style {
    let r = r.into();
    move |t| {
        let mut style = f(t);
        style.border.radius = r;
        style
    }
}

pub fn settings_row<'a, Message>(
    title: String,
    action: impl Widget<Message> + 'a,
) -> impl Widget<Message>
where
    Message: Clone,
{
    row![text(title).width(Fill), action].align_y(Center)
}

pub fn settings_with_info<'a, Message>(
    setting: impl Widget<Message> + 'a,
    info_text: String,
) -> impl Widget<Message>
where
    Message: 'a + Clone,
{
    column![
        setting,
        text(info_text)
            .size(SECONDARY_TEXT_SIZE)
            .style(text::secondary)
    ]
    .spacing(PAIR_SPACING)
}

pub fn modal_style(theme: &Theme) -> container::Style {
    let palette = theme.palette();

    container::Style {
        border: Border {
            color: palette.background.neutral.color,
            width: 1.0,
            radius: border::radius(4.0),
        },
        ..container::background(Background::Color(palette.background.base.color))
    }
}

pub fn backdrop(_: &Theme) -> container::Style {
    container::background(Background::Color(color!(0x111111).scale_alpha(0.4)))
}

pub fn page_title<'a, Message>(title: impl text::IntoFragment<'a>) -> impl Widget<Message> {
    text(title)
        .size(24)
        .wrapping(text::Wrapping::None)
        .ellipsis(text::Ellipsis::End)
}

pub fn dialog_title<'a, Message>(title: impl text::IntoFragment<'a>) -> impl Widget<Message> {
    text(title)
        .size(28)
        .wrapping(text::Wrapping::None)
        .ellipsis(text::Ellipsis::End)
}

pub fn section_title<'a, Message>(title: impl text::IntoFragment<'a>) -> impl Widget<Message> {
    text(title)
        .size(20)
        .wrapping(text::Wrapping::None)
        .ellipsis(text::Ellipsis::End)
}

pub fn split_sidebar_style(theme: &Theme) -> iced_split::Style {
    iced_split::Style {
        unfocused: iced_split::StyleSheet {
            color: iced::Color::TRANSPARENT,
            width: 1.0,
            radius: border::radius(0.0),
        },
        focused: iced_split::StyleSheet {
            color: theme.seed().primary,
            width: 4.0,
            radius: border::radius(1.0),
        },
        snap: false,
    }
}

pub fn popover_btn<'a, Message>(
    icon: Option<impl Widget<Message> + 'a>,
    txt: impl IntoFragment<'a>,
) -> Button<'a, Message, impl Widget<Message>>
where
    Message: 'a + Clone,
{
    button(
        row![
            icon,
            text(txt)
                .wrapping(text::Wrapping::WordOrGlyph)
                .ellipsis(text::Ellipsis::Middle),
        ]
        .spacing(PAIR_SPACING)
        .align_y(Center),
    )
    .style(button::text)
    .width(Fill)
    .height(Fit.max(48))
}
