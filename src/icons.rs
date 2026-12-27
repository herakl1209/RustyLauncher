use iced::{Font, Widget, font::Family, widget::text};

pub static LUCIDE_BYTES: &[u8] = include_bytes!("../assets/fonts/Lucide.ttf");
pub static LUCIDE_FONT: Font = Font {
    family: Family::Name("lucide"),
    ..Font::MONOSPACE
};

pub const DEFAULT_SIZE: f32 = 22.0;

#[derive(Clone, Copy, Debug)]
pub struct Icon {
    character: char,
    size: f32,
}

impl Icon {
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn view<Message>(self) -> impl Widget<Message> {
        text(self.character)
            .font(LUCIDE_FONT)
            .shaping(text::Shaping::Basic)
            .line_height(1.0)
            .size(self.size)
            .width(self.size)
    }

    pub fn view_secondary<Message>(self) -> impl Widget<Message> {
        text(self.character)
            .font(LUCIDE_FONT)
            .style(text::secondary)
            .shaping(text::Shaping::Basic)
            .line_height(1.0)
            .size(self.size)
            .width(self.size)
    }
}

macro_rules! icon {
    ($name:ident = $icon:literal) => {
        pub const fn $name() -> Icon {
            Icon {
                character: char::from_u32($icon).unwrap(),
                size: DEFAULT_SIZE,
            }
        }
    };
}

// https://unpkg.com/lucide-static@latest/font/codepoints.json
icon!(coffee = 57494);
icon!(info = 57593);
icon!(profiles = 58623);
icon!(play = 57660);
icon!(delete = 57741);
icon!(plus = 57661);
icon!(settings = 57925);
icon!(appearance = 58087);
icon!(user = 57759);
icon!(mods = 57641);
icon!(resourcepacks = 57590);
icon!(shaderpacks = 57408);
icon!(folder = 57559);
icon!(browse = 57927);
icon!(arrow_left = 57454);
icon!(arrow_right = 57455);
icon!(arrow_double_left = 57458);
icon!(arrow_double_right = 57459);
icon!(download = 57522);
icon!(pause = 57646);
icon!(x = 57778);
icon!(star = 57718);
icon!(heart = 57586);
icon!(refresh = 57669);
icon!(image = 57590);
icon!(clear = 57518);
icon!(check = 57452);
icon!(copy_to_clipboard = 58119);
icon!(dots_vertical = 57527);
icon!(left_point = 58511);
icon!(right_point = 58512);
icon!(ai_off = 58848);
icon!(mod_x = 57962);
icon!(cube = 57441);
