// Use custom Ely.by authlib patches rather than relying on authlib-injector.
// This allows users to see Ely.by's skins rather than Mojang's on servers.
#![allow(dead_code)] // TEMP
use crate::{
    download_streamer::{Batch, BatchLabel, DownloadEntry},
    moyang::maven_to_path,
};
use anyhow::Context;
use std::path::Path;

const ELY_AUTHLIB_URL: &str = "https://files.pineconemc.ru/maven/by/ely/authlib";
const ELY_MAVEN_VERSIONS_URL: &str =
    "https://maven.ely.by/releases/by/ely/authlib/maven-metadata.xml";

pub async fn fetch_ely_authlib(version: &str, data_path: &Path) -> Option<Batch> {
    let maven_tree_str = reqwest::get(ELY_MAVEN_VERSIONS_URL)
        .await
        .context("failed to get Ely.by authlib patches maven")
        .ok()?
        .error_for_status()
        .context("failed to get Ely.by authlib patches maven")
        .ok()?
        .text()
        .await
        .context("failed to get Ely.by authlib patches maven text")
        .ok()?;

    let tree = roxmltree::Document::parse(&maven_tree_str)
        .context("failed to parse Ely.by authlib patches maven")
        .ok()?;

    let mut highest_ver_found: Option<i8> = None;
    let supposed_version_start = format!("{version}-ely.");

    for node in tree
        .descendants()
        .filter(|n| n.tag_name().name() == "version")
    {
        let Some(text) = node.text() else { continue };

        if !text.starts_with(&supposed_version_start) {
            continue;
        };

        let Some(stripped) = text.strip_prefix(&supposed_version_start) else {
            continue;
        };

        if let Ok(parsed) = stripped.parse::<i8>() {
            if highest_ver_found.map_or(true, |v| parsed > v) {
                highest_ver_found = Some(parsed)
            }
        }
    }

    let Some(patch_number) = highest_ver_found else {
        return None;
    };

    let real_version = format!("{version}-ely.{patch_number}");

    Some(Batch {
        label: BatchLabel::Injector,
        entries: vec![DownloadEntry {
            url: format!("{ELY_AUTHLIB_URL}/{real_version}/authlib-{real_version}.jar"),
            path: data_path
                .join("libraries")
                .join(maven_to_path(&format!("by.ely:authlib:{real_version}"))),
            checksum: None,
            size: None,
            extract_to: None,
            executable: false,
        }],
        max_parallel: 1,
    })
}
