use iced::{
    Element, Font,
    font::Family,
    padding,
    widget::{container, text, text_input},
};

pub static LUCIDE_BYTES: &[u8] = include_bytes!("../assets/fonts/Lucide.ttf");
pub static LUCIDE_FONT: Font = Font {
    family: Family::Name("lucide"),
    ..Font::MONOSPACE
};

#[derive(Clone, Copy, Debug)]
pub struct Icon {
    character: char,
    size: f32,
    offset: f32,
}

impl Icon {
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl<'a, Message: 'a> From<Icon> for Element<'a, Message> {
    fn from(value: Icon) -> Self {
        container(
            text(value.character)
                .font(LUCIDE_FONT)
                .shaping(text::Shaping::Basic)
                .line_height(1.0)
                .size(value.size)
                .width(value.size)
                .center(),
        )
        .padding(padding::top(value.offset * value.size).bottom(-value.offset * value.size))
        .into()
    }
}

macro_rules! icon {
    ($name:ident = $icon:literal) => {
        icon!($name = $icon + 0.05);
    };
    ($name:ident = $icon:literal + $offset:literal) => {
        pub const fn $name() -> Icon {
            Icon {
                character: char::from_u32($icon).unwrap(),
                size: 20.8,
                offset: $offset,
            }
        }
    };
}

pub const SEARCH_TEXT_INPUT_ICON: text_input::Icon<Font> = text_input::Icon {
    font: LUCIDE_FONT,
    code_point: char::from_u32(57681).unwrap(),
    size: Some(iced::Pixels(20.8)),
    spacing: 10.0,
    side: text_input::Side::Left,
};

// https://unpkg.com/lucide-static@latest/font/codepoints.json
icon!(coffee = 57494);
icon!(info = 57593);
icon!(instances = 58623);
icon!(play = 57660);
icon!(delete = 57741);
icon!(plus = 57661);
icon!(settings = 58123);
icon!(user = 57759);
icon!(offline = 57775);
icon!(question = 57474);
icon!(shaderpacks = 58780);
icon!(mods = 57641);
icon!(resourcepacks = 57590);
icon!(folder = 57559);
icon!(arrow_up = 57456);
icon!(arrow_down = 57453);
icon!(arrow_left = 57454);
icon!(arrow_right = 57455);
icon!(download = 57522);
icon!(clipboard = 57893);
icon!(back = 57454);
icon!(pause = 57646);
icon!(search_x = 58541);
