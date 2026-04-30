// We're launching

use crate::{fl, handlers::logging, moyang::maven_to_path};
use iced::{
    Task,
    futures::{self, SinkExt},
    stream::try_channel,
    window,
};
use iced_toaster::error_toast;
use tokio::io::AsyncBufReadExt;

use crate::{
    App, Message,
    accounts::base::{Account, AccountType},
    instances::Instance,
    jarva::JavaInstall,
    moyang::{self, Argument, ArgumentValue, Rule, RuleAction, VersionDetail},
    types::{PipeEvent, UniversalLogging},
};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
};

fn evaluate_rules(rules: &[Rule]) -> bool {
    if rules.is_empty() {
        return true;
    };

    let mut result = false;
    for rule in rules {
        if rule.features.is_some() {
            continue;
        }

        let os_matches = match &rule.os {
            None => true,
            Some(os) => {
                let name_ok = os.name.as_deref().is_none_or(|n| {
                    n == std::env::consts::OS || (n == "osx" && cfg!(target_os = "macos"))
                });
                let arch_ok = os.arch.as_deref().is_none_or(|a| {
                    a == std::env::consts::ARCH || (a == "x86" && cfg!(target_pointer_width = "32"))
                });
                name_ok && arch_ok
            }
        };

        match rule.action {
            RuleAction::Allow if os_matches => result = true,
            RuleAction::Disallow if os_matches => result = false,
            _ => {}
        }
    }
    result
}

fn collect_args(args: &[Argument]) -> Vec<String> {
    args.iter()
        .flat_map(|arg| match arg {
            Argument::Plain(s) => vec![s.clone()],
            Argument::Conditional { rules, value } => {
                if evaluate_rules(rules) {
                    match value {
                        ArgumentValue::Single(s) => vec![s.clone()],
                        ArgumentValue::Multiple(v) => v.clone(),
                    }
                } else {
                    vec![]
                }
            }
            Argument::Unknown(_) => vec![],
        })
        .collect()
}

fn build_classpath(detail: &VersionDetail, data_path: &Path, game_version: &str) -> String {
    let sep = if cfg!(windows) { ";" } else { ":" };

    let mut seen = std::collections::HashSet::new();
    let mut paths: Vec<String> = detail
        .libraries
        .iter()
        .filter(|lib| lib.natives.is_none()) // natives aren't on the classpath
        .filter(|lib| lib.rules.as_ref().is_none_or(|r| evaluate_rules(r)))
        .map(|lib| {
            if let Some(art) = lib.downloads.as_ref().and_then(|d| d.artifact.as_ref()) {
                data_path.join("libraries").join(&art.path)
            } else {
                // legacy maven fallback
                data_path
                    .join("libraries")
                    .join(moyang::maven_to_path(&lib.name))
            }
            .to_string_lossy()
            .into_owned()
        })
        .filter(|p| seen.insert(p.clone()))
        .collect();

    let versions = data_path.join("versions");

    let client = versions
        .join(game_version)
        .join(format!("{game_version}.jar"));

    paths.push(client.to_string_lossy().into_owned());
    paths.join(sep)
}

fn extract_natives(
    detail: &VersionDetail,
    data_path: &Path,
    natives_dir: &Path,
) -> anyhow::Result<()> {
    std::fs::create_dir_all(natives_dir)?;

    let native_os_key = if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "osx"
    };
    let arch_bits = if cfg!(target_pointer_width = "64") {
        "64"
    } else {
        "32"
    };

    for lib in &detail.libraries {
        let Some(ref natives) = lib.natives else {
            continue;
        };
        let Some(key) = natives.get(native_os_key) else {
            continue;
        };
        let key = key.replace("${arch}", arch_bits);

        let jar_path = lib
            .downloads
            .as_ref()
            .and_then(|d| d.classifiers.as_ref())
            .and_then(|c| c.get(&key))
            .map(|art| data_path.join("libraries").join(&art.path));
        let Some(jar_path) = jar_path else { continue };

        let excludes: Vec<&str> = lib
            .extract
            .as_ref()
            .map(|e| e.exclude.iter().map(|s| s.as_str()).collect())
            .unwrap_or_default();

        let mut archive = zip::ZipArchive::new(std::fs::File::open(&jar_path)?)?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let name = entry.name().to_string();
            if entry.is_dir() || excludes.iter().any(|ex| name.starts_with(ex)) {
                continue;
            }
            let out_path = natives_dir.join(&name);
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::io::copy(&mut entry, &mut std::fs::File::create(&out_path)?)?;
        }
    }
    Ok(())
}

fn substitute(arg: &str, vars: &[(&str, &str)]) -> String {
    let mut result = arg.to_string();
    for (key, val) in vars {
        result = result.replace(key, val);
    }
    result
}

const AIKAR_FLAGS: [&str; 16] = [
    "-XX:+UseG1GC",
    "-XX:+ParallelRefProcEnabled",
    "-XX:MaxGCPauseMillis=200",
    "-XX:+UnlockExperimentalVMOptions",
    "-XX:+DisableExplicitGC",
    "-XX:G1NewSizePercent=30",
    "-XX:G1MaxNewSizePercent=40",
    "-XX:G1HeapRegionSize=8M",
    "-XX:G1ReservePercent=20",
    "-XX:G1MixedGCCountTarget=4",
    "-XX:InitiatingHeapOccupancyPercent=15",
    "-XX:G1MixedGCLiveThresholdPercent=90",
    "-XX:G1RSetUpdatingPauseTimePercent=5",
    "-XX:SurvivorRatio=32",
    "-XX:+PerfDisableSharedMem",
    "-XX:MaxTenuringThreshold=1",
];

const GENERATIONAL_ZGC: [&str; 2] = ["-XX:+UseZGC", "-XX:+ZGenerational"];

const ZGC: [&str; 1] = ["-XX:+UseZGC"];

struct LaunchConfig {
    jvm_args: Vec<String>,
    main_class: String,
    game_args: Vec<String>,
    game_dir: PathBuf,
    java_bin: PathBuf,
}

fn build_launch_config(
    detail: &VersionDetail,
    instance: &Instance,
    account: &Account,
    java: &JavaInstall,
    data_path: &Path,
) -> anyhow::Result<LaunchConfig> {
    let game_dir = instance.path.join(".minecraft");
    let classpath = build_classpath(detail, data_path, &instance.metadata.version);
    let assets_dir = data_path.join("assets");
    let asset_index = detail
        .asset_index
        .as_ref()
        .map(|a| a.id.as_str())
        .unwrap_or("legacy");

    let token = account
        .token
        .as_ref()
        .map(|t| t.access_token.as_str())
        .unwrap_or("0");

    let (user_type, authlib) = match account.kind {
        AccountType::Msa => ("msa", String::new()),
        AccountType::Ely => ("msa", "ely.by".into()),
        AccountType::Offline => ("mojang", String::new()), // bypass multiplayer restrictions
    };

    let natives_dir = game_dir.join("natives");

    let library_directory = data_path.join("libraries").to_string_lossy().into_owned();
    let classpath_separator = if cfg!(windows) { ";" } else { ":" };

    let vars = [
        ("${auth_player_name}", account.name.as_str()),
        ("${version_name}", &instance.metadata.version),
        ("${game_directory}", game_dir.to_str().unwrap_or(".")),
        ("${assets_root}", assets_dir.to_str().unwrap_or(".")),
        ("${assets_index_name}", asset_index),
        ("${auth_uuid}", account.uuid.as_str()),
        ("${auth_access_token}", token),
        ("${user_type}", user_type),
        ("${version_type}", "release"),
        ("${natives_directory}", natives_dir.to_str().unwrap_or(".")),
        ("${launcher_name}", "RustyLauncher"),
        ("${launcher_version}", "1.0"),
        ("${classpath}", &classpath),
        ("${user_properties}", "{}"), // 1.7.10
        // forge bs
        ("${library_directory}", library_directory.as_str()),
        ("${classpath_separator}", classpath_separator),
    ];

    let (jvm_args, game_args): (Vec<String>, Vec<String>) =
        if let Some(ref arguments) = detail.arguments {
            let jvm = collect_args(&arguments.jvm)
                .iter()
                .map(|a| substitute(a, &vars))
                .collect();
            let game = collect_args(&arguments.game)
                .iter()
                .map(|a| substitute(a, &vars))
                .collect();
            (jvm, game)
        } else if let Some(ref legacy) = detail.minecraft_arguments {
            let jvm = vec![
                format!("-Djava.library.path={}", game_dir.join("natives").display()),
                "-cp".to_string(),
                classpath.clone(),
            ];
            let game = legacy
                .split_whitespace()
                .map(|a| substitute(a, &vars))
                .collect();
            (jvm, game)
        } else {
            anyhow::bail!("version has neither arguments nor minecraftArguments")
        };

    // add memory args
    let mut final_jvm_args = vec![
        format!("-Xmx{}M", instance.settings.java_settings.max_mb),
        format!("-Xms{}M", instance.settings.java_settings.min_mb),
    ];

    if !authlib.is_empty() {
        let agent = data_path
            .join("libraries")
            .join(maven_to_path("moe.yushi:authlibinjector:0.0.0"));
        if agent.exists() {
            final_jvm_args.extend(vec![format!(
                "-javaagent:{}={}",
                agent.to_string_lossy(),
                authlib
            )])
        }
    }

    // Load optimized defaults
    if instance.settings.java_settings.optimized_defaults {
        let flags: &[&str] = match java.major {
            8..=16 => &AIKAR_FLAGS,
            17..=20 | 24.. => &ZGC,
            21..=23 => &GENERATIONAL_ZGC,
            _ => &[],
        };

        final_jvm_args.extend(flags.iter().map(|s| s.to_string()));
    }

    final_jvm_args.extend(jvm_args);

    let main_class = detail
        .main_class
        .as_deref()
        .unwrap_or("net.minecraft.client.main.Main");

    extract_natives(detail, data_path, &natives_dir)?;

    Ok(LaunchConfig {
        jvm_args: final_jvm_args,
        main_class: main_class.into(),
        game_args,
        game_dir,
        java_bin: java.java_bin.clone(),
    })
}

pub fn launch(
    detail: &VersionDetail,
    instance: &Instance,
    account: &Account,
    java: &JavaInstall,
    data_path: &Path,
) -> anyhow::Result<tokio::process::Child> {
    let config = build_launch_config(detail, instance, account, java, data_path)?;

    let mut cmd = tokio::process::Command::new(&config.java_bin);
    cmd.args(&config.jvm_args)
        .arg(&config.main_class)
        .args(&config.game_args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .current_dir(&config.game_dir);

    Ok(cmd.spawn()?)
}

pub fn launch_stream(
    detail: &VersionDetail,
    instance: &Instance,
    account: &Account,
    java: &JavaInstall,
    data_path: &Path,
    window_id: window::Id,
) -> anyhow::Result<(tokio::process::Child, Task<Message>)> {
    let config = build_launch_config(detail, instance, account, java, data_path)?;

    let mut child = tokio::process::Command::new(&java.java_bin)
        .args(&config.jvm_args)
        .arg(&config.main_class)
        .args(&config.game_args)
        .current_dir(&config.game_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stderr = child.stderr.take().unwrap();
    let stdout = child.stdout.take().unwrap();

    let stream = Task::stream(try_channel::<PipeEvent, anyhow::Error>(
        1,
        |mut sender: futures::channel::mpsc::Sender<PipeEvent>| async move {
            let mut sender2 = sender.clone();
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let kind = if line.contains("/WARN]") {
                        logging::LogKind::Warn
                    } else if line.contains("/ERROR]") {
                        logging::LogKind::Error
                    } else {
                        logging::LogKind::Normal
                    };

                    sender2
                        .send(PipeEvent::Line(logging::LogLine { line, kind }))
                        .await
                        .ok();
                }
            });

            let mut lines = tokio::io::BufReader::new(stderr).lines();
            while let Some(line) = lines.next_line().await? {
                let kind = if line.contains("/WARN]") {
                    logging::LogKind::Warn
                } else if line.contains("/ERROR]") {
                    logging::LogKind::Error
                } else {
                    logging::LogKind::Normal
                };

                sender
                    .send(PipeEvent::Line(logging::LogLine { line, kind }))
                    .await
                    .ok();
            }

            sender.send(PipeEvent::End).await.ok();
            Ok(())
        },
    ))
    .map(move |r| match r {
        // Ok(log) => match log {
        //     PipeEvent::Line(line) => Message::Logger(Log4R::Push(line)),
        //     PipeEvent::End(m) => Message::MinecraftLogging(UniversalLogging::End(m)),
        // },
        // Err(err) => Message::MinecraftLogging(UniversalLogging::Error(format!("{err:#}"))),
        Ok(log) => match log {
            PipeEvent::Line(line) => Message::Logging {
                window: window_id,
                event: logging::Event::Line(line),
            },
            PipeEvent::End => Message::Logging {
                window: window_id,
                event: logging::Event::Close,
            },
        },
        Err(e) => {
            tracing::error!(?e, "launch code failed?");
            Message::Logging {
                window: window_id,
                event: logging::Event::Close,
            }
        }
    });

    Ok((child, stream))
}

impl App {
    pub(crate) fn handle_logging_minecraft(&mut self, msg: UniversalLogging) -> Task<Message> {
        match msg {
            UniversalLogging::Error(err) => {
                tracing::error!(?err, "unexpected error in minecraft launch code");
                self.toaster.push(error_toast!(fl!(
                    "inst-launch-toast-internalerr",
                    error = err
                )));
                return self.close_log_window();
            }
            UniversalLogging::End(_) => {}
        }
        self.close_log_window()
    }
}
