mod circular;
mod easing;
mod linear;
pub mod list;

use iced::Element;
use list::List;

pub use circular::Circular;
pub use linear::Linear;

pub fn list<'a, T, Message, Theme, Renderer>(
    content: &'a list::Content<T>,
    view_item: impl Fn(usize, &'a T) -> Element<'a, Message, Theme, Renderer> + 'a,
) -> List<'a, T, Message, Theme, Renderer> {
    List::new(content, view_item)
}
