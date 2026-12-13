use fs_err::File;
use std::path::PathBuf;
use zip::ZipArchive;

use crate::{
    error::Error,
    loaders::{fabric_quilt, forge_neoforge},
    modrinth::ModrinthProjectType,
};

#[derive(Debug, Clone)]
pub struct Content {
    pub name: String,
    pub path: PathBuf,
    pub icon_path: Option<String>, // direct path from the ZIP/Folder
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContentType {
    Mod,
    Resourcepack,
    Shaderpack,
}

impl ContentType {
    pub const CORRESPONDING_FOLDERS: &'static [(Self, &'static str)] = &[
        (ContentType::Mod, "mods"),
        (ContentType::Resourcepack, "resourcepacks"),
        (ContentType::Shaderpack, "shaderpacks"),
    ];

    pub fn to_modrinth(&self) -> ModrinthProjectType {
        match self {
            ContentType::Mod => ModrinthProjectType::Mod,
            ContentType::Resourcepack => ModrinthProjectType::Resourcepack,
            ContentType::Shaderpack => ModrinthProjectType::Shader,
        }
    }
}

enum LoaderLike {
    Fabric,
    Forge,
}

// Some loaders are missing here, because their formats are identical to one of these
const CORRESPONDING_LOADER_META_PATHS: [(LoaderLike, &str); 4] = [
    (LoaderLike::Fabric, "fabric.mod.json"),
    (LoaderLike::Forge, "META-INF/neoforge.mods.toml"),
    (LoaderLike::Forge, "META-INF/mods.toml"),
    (LoaderLike::Forge, "mcmod.info"),
];

pub fn scan_mod(path: PathBuf) -> Result<Vec<Content>, Error> {
    if path.extension().is_none_or(|ext| ext != "jar") {
        return Err(Error::Whatever(
            "mod file extension isn't set/isn't a jar".into(),
        ));
    };

    let file = File::open(&path)?;
    let mut archive = ZipArchive::new(file)?;

    let Some((loader_like, name)) = CORRESPONDING_LOADER_META_PATHS
        .into_iter()
        .find(|(_, name)| archive.index_for_name(&name).is_some())
    else {
        return Err(Error::Whatever(
            "no supported modloader metadata found".into(),
        ));
    };

    let mut metadata = archive.by_name(name)?;
    let metadata = std::io::read_to_string(&mut metadata)?;

    Ok(match loader_like {
        LoaderLike::Fabric => {
            // either fabric or fabric-based (quilt)

            let metadata: fabric_quilt::Mod = serde_json::from_str(&metadata)?;

            let icon_path = match metadata.icon {
                fabric_quilt::Icon::Single(path) => Some(path),
                fabric_quilt::Icon::Multiple(paths) => paths
                    .get("32")
                    .or_else(|| paths.get("64"))
                    .or_else(|| paths.get("16"))
                    .or_else(|| paths.values().next())
                    .cloned(),
            };

            vec![Content {
                name: metadata.name.unwrap_or(metadata.id),
                path,
                icon_path,
            }]
        }
        LoaderLike::Forge => {
            // either forge or neoforge

            if name != "mcmod.info" {
                let full_metadata: forge_neoforge::ModData = toml::from_str(&metadata)?;

                full_metadata
                    .mods
                    .into_iter()
                    .map(|metadata| Content {
                        name: metadata.display_name.unwrap_or(metadata.mod_id),
                        path: path.clone(),
                        icon_path: metadata.logo_file,
                    })
                    .collect()
            } else {
                // legacy format

                let full_metadata: forge_neoforge::LegacyModData = serde_json::from_str(&metadata)?;

                full_metadata
                    .0
                    .into_iter()
                    .map(|metadata| Content {
                        name: metadata.name.unwrap_or(metadata.mod_id),
                        path: path.clone(),
                        icon_path: metadata.logo_file,
                    })
                    .collect()
            }
        }
    })
}

const PACK_PNG: &str = "pack.png";

pub fn scan_resourcepack(path: PathBuf) -> Result<Content, Error> {
    let name = path
        .file_stem()
        .map_or_else(|| path.to_string_lossy(), |s| s.to_string_lossy())
        .to_string();

    let icon_path = if path.is_dir() {
        path.join(PACK_PNG).exists().then_some(PACK_PNG.to_string())
    } else {
        if path.extension().is_none_or(|ext| ext != "zip") {
            return Err(Error::Whatever(
                "resourcepack's extension isn't set/resourcepack isn't a dir nor a zip".into(),
            ));
        };

        let file = File::open(&path)?;
        let archive = ZipArchive::new(file)?;

        archive
            .index_for_name(PACK_PNG)
            .is_some()
            .then_some(PACK_PNG.to_string())
    };

    Ok(Content {
        name,
        path,
        icon_path,
    })
}

pub fn scan_shaderpack(path: PathBuf) -> Result<Content, Error> {
    if path.extension().is_some_and(|ext| ext != "zip") {
        return Err(Error::Whatever(
            "shaderpack's extension isn't zip and it isn't a folder".into(),
        ));
    };

    let name = path
        .file_stem()
        .map_or_else(|| path.to_string_lossy(), |s| s.to_string_lossy())
        .to_string();

    Ok(Content {
        name,
        path,
        icon_path: None,
    })
}
