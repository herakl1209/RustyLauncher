use crate::error::Error;

pub enum Loadable<T> {
    NotAsked,
    Loading,
    Failed(Error),
    Loaded(T),
}

impl<T> Loadable<T> {
    pub fn not_asked(&self) -> bool {
        matches!(&self, Loadable::NotAsked)
    }

    pub fn is_loading(&self) -> bool {
        matches!(&self, Loadable::Loading)
    }

    pub fn error(&self) -> Option<&Error> {
        if let Loadable::Failed(e) = self {
            Some(e)
        } else {
            None
        }
    }

    pub fn maybe_get(&self) -> Option<&T> {
        if let Loadable::Loaded(v) = self {
            Some(v)
        } else {
            None
        }
    }

    pub fn maybe_get_mut(&mut self) -> Option<&mut T> {
        if let Loadable::Loaded(v) = self {
            Some(v)
        } else {
            None
        }
    }
}
