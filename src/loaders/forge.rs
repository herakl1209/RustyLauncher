use iced::futures;
use iced::stream::try_channel;
use iced::{Task, futures::SinkExt};
use std::process::Stdio;
use std::{collections::HashMap, path::PathBuf};
use tokio::io::AsyncBufReadExt;
use tokio::process::Command;

use anyhow::Context;
use serde::Deserialize;

use crate::Message;
use crate::moyang::VersionDetail;
use crate::types::Log4R;
use crate::{
    downloads::{Batch, BatchLabel, DownloadEntry},
    jarva::JavaInstall,
};

#[derive(Deserialize, Debug)]
struct ForgeManifest {
    pub promos: HashMap<String, String>,
}

const FORGE_URL: &str =
    "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

pub async fn fetch_latest_stable(game_version: &str) -> anyhow::Result<Batch> {
    let promotions: ForgeManifest = reqwest::get(FORGE_URL)
        .await
        .context("failed to fetch forge promotions")?
        .error_for_status()
        .context("failed to fetch forge promotions")?
        .json()
        .await
        .context("failed to turn forge promotions into JSON")?;

    if let Some(version) = promotions.promos.get(&format!("{game_version}-latest")) {
        let modern = format!(
            "https://maven.minecraftforge.net/net/minecraftforge/forge/{game_version}-{version}/forge-{game_version}-{version}-installer.jar"
        );

        let legacy = format!(
            "https://maven.minecraftforge.net/net/minecraftforge/forge/{game_version}-{version}/forge-{game_version}-{version}-{game_version}-installer.jar"
        );

        // send a little request to check if it exists, as version format changed sometimes
        let response = reqwest::Client::new().head(&modern).send().await?;

        let url = if response.status().is_success() {
            modern
        } else {
            legacy
        };

        Ok(Batch {
            label: BatchLabel::Libraries,
            entries: vec![DownloadEntry {
                url,
                path: std::env::temp_dir().join(format!("forge-{game_version}-{version}.jar")),
                checksum: None,
                size: None,
                extract_to: None,
            }],
            max_parallel: 1,
        })
    } else {
        anyhow::bail!("no latest version found for your version :(")
    }
}

// pub async fn patch(patcher: PathBuf, java: JavaInstall, data_path: PathBuf) -> anyhow::Result<()> {
//     let status = Command::new(&java.java_bin)
//         .arg("-jar")
//         .arg(&patcher)
//         .arg("--installClient")
//         .arg(&data_path)
//         .status()
//         .await
//         .context("failed to launch Forge installer")?;

//     match status.code() {
//         Some(0) => Ok(()),
//         Some(code) => anyhow::bail!("forge installer exited with code {code}"),
//         None => anyhow::bail!("forge installer was killed"),
//     }
// }

pub fn patch_stream(
    inst_version: String,
    javas: Option<Vec<JavaInstall>>,
    data_path: PathBuf,
) -> Task<Message> {
    Task::stream(try_channel::<Log4R, anyhow::Error>(
        1,
        |mut sender: futures::channel::mpsc::Sender<Log4R>| async move {
            let installer_path = std::fs::read_dir(std::env::temp_dir())?
                .filter_map(|e| e.ok())
                .filter_map(|e| {
                    let name = e.file_name().into_string().ok()?;
                    name.starts_with(&format!("forge-{}-", &inst_version))
                        .then_some(e.path())
                })
                .next()
                .context("forge installer not found in temp dir")?;

            if !installer_path.exists() {
                anyhow::bail!("forge installer not found at {}", installer_path.display()); // temporary
            }

            let forge_version = installer_path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_prefix(&format!("forge-{}-", &inst_version)))
                .context("couldn't parse forge version")?
                .to_string();

            let detail_path = data_path
                .join("versions")
                .join(&inst_version)
                .join(format!("{}.json", &inst_version));
            let detail_content =
                std::fs::read_to_string(&detail_path).context("failed to read version detail")?;
            let detail: VersionDetail = serde_json::from_str(&detail_content)
                .context("failed to parse version detail into JSON")?;

            let needed_jvm = detail.java_version.map(|j| j.major_version).unwrap_or(8);

            let java = javas
                .and_then(|c| c.iter().find(|j| j.major == needed_jvm).cloned())
                .context("no suitable java found for forge, required: {needed_jvm}")?;

            let mut child = Command::new(&java.java_bin)
                .arg("-jar")
                .arg(&installer_path)
                .arg("--installClient")
                .arg(&data_path)
                .current_dir(std::env::temp_dir()) // to dump logs
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;

            let stdout = child.stdout.take().unwrap();
            let mut lines = tokio::io::BufReader::new(stdout).lines();

            let stderr = child.stderr.take().unwrap();
            let mut err_lines = tokio::io::BufReader::new(stderr).lines();

            while let Some(line) = lines.next_line().await? {
                sender.send(Log4R::Forging(line)).await.ok();
            }

            while let Some(line) = err_lines.next_line().await? {
                sender.send(Log4R::Forging(line)).await.ok();
            }

            let status = child.wait().await?;
            if !status.success() {
                anyhow::bail!("forge exited with code {}", status.code().unwrap_or(-1))
            }
            sender.send(Log4R::ForgingEnd(forge_version)).await.ok();

            Ok(())
        },
    ))
    .map(|result| match result {
        Ok(progress) => Message::Logger(progress),
        Err(e) => Message::Logger(Log4R::ForgingError(e.to_string())),
    })
}

pub async fn get_versions() -> anyhow::Result<Vec<String>> {
    let promotions: ForgeManifest = reqwest::get(FORGE_URL)
        .await
        .context("failed to fetch forge promotions")?
        .error_for_status()
        .context("failed to fetch forge promotions")?
        .json()
        .await
        .context("failed to turn forge promotions into JSON")?;

    let versions: Vec<String> = promotions
        .promos
        .keys()
        .filter_map(|key| key.split_once('-').map(|(ver, _)| ver.to_string()))
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();

    Ok(versions)
}
