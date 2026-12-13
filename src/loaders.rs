use crate::{error::Error, loadable::Loadable, profiles::Loader};

pub mod fabric_quilt;
pub mod forge_neoforge;

pub struct Cache {
    pub fabric: Loadable<fabric_quilt::FabricCache>,
    pub quilt: Loadable<fabric_quilt::FabricCache>,
    pub neoforge: Loadable<forge_neoforge::ForgeCache>,
    pub forge: Loadable<forge_neoforge::ForgeCache>,
    pub ornithe: Loadable<fabric_quilt::FabricCache>,
}

impl Cache {
    pub fn new() -> Self {
        Self {
            fabric: Loadable::NotAsked,
            quilt: Loadable::NotAsked,
            neoforge: Loadable::NotAsked,
            forge: Loadable::NotAsked,
            ornithe: Loadable::NotAsked,
        }
    }

    pub fn loader_versions(&self, loader: &Loader, version: &str) -> Option<&Vec<String>> {
        match loader {
            Loader::Fabric => self.fabric.maybe_get().map(|c| &c.loader_versions),
            Loader::Quilt => self.quilt.maybe_get().map(|c| &c.loader_versions),
            Loader::NeoForge => self.neoforge.maybe_get().and_then(|c| c.get(version)),
            Loader::Forge => self.forge.maybe_get().and_then(|c| c.get(version)),
            Loader::Ornithe => self.ornithe.maybe_get().map(|c| &c.loader_versions),
            Loader::Vanilla => None,
        }
    }

    pub fn supports_game_version(&self, loader: &Loader, version: &str) -> bool {
        match loader {
            Loader::Fabric => self
                .fabric
                .maybe_get()
                .is_some_and(|c| c.game_versions.contains(version)),
            Loader::Quilt => self
                .quilt
                .maybe_get()
                .is_some_and(|c| c.game_versions.contains(version)),
            Loader::NeoForge => self
                .neoforge
                .maybe_get()
                .is_some_and(|c| c.contains_key(version)),
            Loader::Forge => self
                .forge
                .maybe_get()
                .is_some_and(|c| c.contains_key(version)),
            Loader::Ornithe => self
                .ornithe
                .maybe_get()
                .is_some_and(|c| c.game_versions.contains(version)),
            Loader::Vanilla => true,
        }
    }

    pub fn recommended_loader_version(&self, loader: &Loader, version: &str) -> Option<String> {
        match loader {
            Loader::Fabric => self
                .fabric
                .maybe_get()
                .and_then(|c| c.loader_versions.first().cloned()),
            Loader::Quilt => self
                .quilt
                .maybe_get()
                .and_then(|c| c.loader_versions.first().cloned()),
            Loader::NeoForge => self
                .neoforge
                .maybe_get()
                .and_then(|c| c.get(version)?.first().cloned()),
            Loader::Forge => self
                .forge
                .maybe_get()
                .and_then(|c| c.get(version)?.first().cloned()),
            Loader::Ornithe => self
                .ornithe
                .maybe_get()
                .and_then(|c| c.loader_versions.first().cloned()),
            Loader::Vanilla => None,
        }
    }

    pub fn not_asked(&self, loader: &Loader) -> bool {
        match loader {
            Loader::Fabric => self.fabric.not_asked(),
            Loader::Quilt => self.quilt.not_asked(),
            Loader::NeoForge => self.neoforge.not_asked(),
            Loader::Forge => self.forge.not_asked(),
            Loader::Ornithe => self.ornithe.not_asked(),
            Loader::Vanilla => false,
        }
    }

    pub fn is_unloaded(&self, loader: &Loader) -> bool {
        match loader {
            Loader::Fabric => self.fabric.is_loading() || self.fabric.not_asked(),
            Loader::Quilt => self.quilt.is_loading() || self.quilt.not_asked(),
            Loader::NeoForge => self.neoforge.is_loading() || self.neoforge.not_asked(),
            Loader::Forge => self.forge.is_loading() || self.forge.not_asked(),
            Loader::Ornithe => self.ornithe.is_loading() || self.ornithe.not_asked(),
            Loader::Vanilla => false,
        }
    }

    pub fn error(&self, loader: &Loader) -> Option<&Error> {
        match loader {
            Loader::Fabric => self.fabric.error(),
            Loader::Quilt => self.quilt.error(),
            Loader::NeoForge => self.neoforge.error(),
            Loader::Forge => self.forge.error(),
            Loader::Ornithe => self.ornithe.error(),
            Loader::Vanilla => None,
        }
    }
}
