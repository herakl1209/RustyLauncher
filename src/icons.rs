use std::sync::LazyLock;

use iced::{
    Element, Font,
    font::Family,
    padding,
    widget::{container, svg, text, text_input},
};

pub static PHOSPHOR_BYTES: &[u8] = include_bytes!("../assets/fonts/Phosphor.ttf");
pub static PHOSPHOR_FONT: Font = Font {
    family: Family::Name("Phosphor"),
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
                .font(PHOSPHOR_FONT)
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

macro_rules! input_icon {
    ($name:ident = $icon:literal) => {
        pub const fn $name() -> text_input::Icon<Font> {
            text_input::Icon {
                font: PHOSPHOR_FONT,
                code_point: char::from_u32($icon).unwrap(),
                size: Some(iced::Pixels(20.8)),
                spacing: 10.0,
                side: text_input::Side::Left,
            }
        }
    };
}

// https://phosphoricons.com/
icon!(coffee = 0xE1C2);
icon!(info = 0xE2CE);
icon!(instances = 0xE464);
icon!(play = 0xE3D0);
icon!(delete = 0xE4A8);
icon!(plus = 0xE3D4);
icon!(settings = 0xE22A);
icon!(customization = 0xE6F0);
icon!(user = 0xE4D6);
icon!(question = 0xE608);
icon!(mods = 0xE390);
icon!(resourcepacks = 0xEAA2);
icon!(shaderpacks = 0xE00A);
icon!(folder = 0xE256);
icon!(arrow_up = 0xE13C);
icon!(arrow_down = 0xE136);
icon!(arrow_left = 0xE138);
icon!(arrow_right = 0xE13A);
icon!(download = 0xE20C);
icon!(clipboard = 0xE198);
icon!(pause = 0xE39E);
icon!(search_x = 0xE30E);
icon!(x = 0xE4F6);
icon!(star = 0xE46A);
icon!(heart = 0xE2A8);
icon!(refresh = 0xE038);
icon!(image = 0xE2CC);
input_icon!(search_input = 0xE30C);

pub static FABRIC_SVG: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(r#"<svg xmlns="http://www.w3.org/2000/svg" xml:space="preserve" fill-rule="evenodd" stroke-linecap="round" stroke-linejoin="round" clip-rule="evenodd" viewBox="0 0 24 24">
  <path fill="none" d="M0 0h24v24H0z"/>
  <path fill="none" stroke="currentColor" stroke-width="23" d="m820 761-85.6-87.6c-4.6-4.7-10.4-9.6-25.9 1-19.9 13.6-8.4 21.9-5.2 25.4 8.2 9 84.1 89 97.2 104 2.5 2.8-20.3-22.5-6.5-39.7 5.4-7 18-12 26-3 6.5 7.3 10.7 18-3.4 29.7-24.7 20.4-102 82.4-127 103-12.5 10.3-28.5 2.3-35.8-6-7.5-8.9-30.6-34.6-51.3-58.2-5.5-6.3-4.1-19.6 2.3-25 35-30.3 91.9-73.8 111.9-90.8" transform="matrix(.08671 0 0 .0867 -49.8 -56)"/>
</svg>"#.as_bytes())
});

pub static QUILT_SVG: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(r##"<svg xmlns:xlink="http://www.w3.org/1999/xlink" xml:space="preserve" fill-rule="evenodd" stroke-linecap="round" stroke-linejoin="round" stroke-miterlimit="2" clip-rule="evenodd" viewBox="0 0 24 24">
  <defs>
    <path id="quilt" fill="none" stroke="currentColor" stroke-width="65.6" d="M442.5 233.9c0-6.4-5.2-11.6-11.6-11.6h-197c-6.4 0-11.6 5.2-11.6 11.6v197c0 6.4 5.2 11.6 11.6 11.6h197c6.4 0 11.6-5.2 11.6-11.7v-197Z"></path>
  </defs>
  <path fill="none" d="M0 0h24v24H0z"></path>
  <use xlink:href="#quilt" stroke-width="65.6" transform="matrix(.03053 0 0 .03046 -3.2 -3.2)"></use>
  <use xlink:href="#quilt" stroke-width="65.6" transform="matrix(.03053 0 0 .03046 -3.2 7)"></use>
  <use xlink:href="#quilt" stroke-width="65.6" transform="matrix(.03053 0 0 .03046 6.9 -3.2)"></use>
  <path fill="none" stroke="currentColor" stroke-width="70.4" d="M442.5 234.8c0-7-5.6-12.5-12.5-12.5H234.7c-6.8 0-12.4 5.6-12.4 12.5V430c0 6.9 5.6 12.5 12.4 12.5H430c6.9 0 12.5-5.6 12.5-12.5V234.8Z" transform="rotate(45 3.5 24) scale(.02843 .02835)"></path>
</svg>"##.as_bytes())
});

pub static NEOFORGE_SVG: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(r#"<svg enable-background="new 0 0 24 24" version="1.1" viewBox="0 0 24 24" xml:space="preserve" xmlns="http://www.w3.org/2000/svg"><g fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2"><path d="m12 19.2v2m0-2v2"/><path d="m8.4 1.3c0.5 1.5 0.7 3 0.1 4.6-0.2 0.5-0.9 1.5-1.6 1.5m8.7-6.1c-0.5 1.5-0.7 3-0.1 4.6 0.2 0.6 0.9 1.5 1.6 1.5"/><path d="m3.6 15.8h-1.7m18.5 0h1.7"/><path d="m3.2 12.1h-1.7m19.3 0h1.8"/><path d="m8.1 12.7v1.6m7.8-1.6v1.6"/><path d="m10.8 18h1.2m0 1.2-1.2-1.2m2.4 0h-1.2m0 1.2 1.2-1.2"/><path d="m4 9.7c-0.5 1.2-0.8 2.4-0.8 3.7 0 3.1 2.9 6.3 5.3 8.2 0.9 0.7 2.2 1.1 3.4 1.1m0.1-17.8c-1.1 0-2.1 0.2-3.2 0.7m11.2 4.1c0.5 1.2 0.8 2.4 0.8 3.7 0 3.1-2.9 6.3-5.3 8.2-0.9 0.7-2.2 1.1-3.4 1.1m-0.1-17.8c1.1 0 2.1 0.2 3.2 0.7"/><path d="m4 9.7c-0.2-1.8-0.3-3.7 0.5-5.5s2.2-2.6 3.9-3m11.6 8.5c0.2-1.9 0.3-3.7-0.5-5.5s-2.2-2.6-3.9-3"/><path d="m12 21.2-2.4 0.4m2.4-0.4 2.4 0.4"/></g></svg>"#.as_bytes())
});

pub static FORGE_SVG: LazyLock<svg::Handle> = LazyLock::new(|| {
    svg::Handle::from_memory(r#"<svg xml:space="preserve" fill-rule="evenodd" stroke-linecap="round" stroke-linejoin="round" stroke-miterlimit="1.5" clip-rule="evenodd" viewBox="0 0 24 24">
  <path fill="none" d="M0 0h24v24H0z"></path>
  <path fill="none" stroke="currentColor" stroke-width="2" d="M2 7.5h8v-2h12v2s-7 3.4-7 6 3.1 3.1 3.1 3.1l.9 3.9H5l1-4.1s3.8.1 4-2.9c.2-2.7-6.5-.7-8-6Z"></path>
</svg>"#.as_bytes())
});
