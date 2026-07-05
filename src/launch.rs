use memchr::memmem;
use regex::Regex;
use tokio_util::codec::{BytesCodec, FramedRead};

use crate::{
    accounts::{Account, AccountType},
    error::Localizable,
    fl,
    handlers::logging,
    instances::{Instance, LinuxSettings, Loader, MINECRAFT_DIR},
    jarva::JavaInstall,
    moyang,
};
use iced::{
    futures::{StreamExt, channel::oneshot, pin_mut, stream},
    task::{Sipper, sipper},
};
use snafu::prelude::*;
use std::{
    borrow::Cow,
    path::{Path, PathBuf},
    process::Stdio,
    sync::LazyLock,
};
use tokio::process::{ChildStderr, ChildStdout};

static OS_INFO: LazyLock<os_info::Info> = LazyLock::new(os_info::get);

// Use these flags I took from Mojang's own version manifest, as they are designed for the client, not the server.
const G1GC_FLAGS: [&str; 6] = [
    "-XX:+UnlockExperimentalVMOptions",
    "-XX:+UseG1GC",
    "-XX:G1NewSizePercent=20",
    "-XX:G1ReservePercent=20",
    "-XX:MaxGCPauseMillis=50",
    "-XX:G1HeapRegionSize=32M",
];

const GENERATIONAL_ZGC: [&str; 2] = ["-XX:+UseZGC", "-XX:+ZGenerational"];

const ZGC: [&str; 1] = ["-XX:+UseZGC"];

const MINECRAFT_DEFAULT_MAIN_CLASS: &str = "net.minecraft.client.main.Main";

#[derive(Debug, Snafu)]
pub enum LaunchError {
    #[snafu(display("{}", source.localize()))]
    IoError { source: std::io::Error },
    #[snafu(display("{}", source.localize()))]
    ZipError { source: zip::result::ZipError },
    #[snafu(display("{}", fl!("join-paths-error", error = source.to_string())))]
    JoinPathsError { source: std::env::JoinPathsError },
    #[snafu(whatever, display("{message}"))]
    Whatever { message: String },
}

pub type LaunchResult<T, E = LaunchError> = Result<T, E>;

fn matches_rules(rules: &[moyang::Rule], has_custom_resolution: bool) -> bool {
    if rules.is_empty() {
        return true;
    };

    // Check all rules, set a bool and break upon mismatch
    let mut passed = true;
    for rule in rules.iter() {
        let feature_check = if let Some(features) = rule.features.as_ref() {
            // I will eventually add more of these feature checks, but for now there's only one. Skip rules containing anything else
            let resolution_check = features
                .has_custom_resolution
                .is_none_or(|v| v == has_custom_resolution);

            // Check all remaining values, skip if they are present!
            let remaining_check = features.is_demo_user.is_none()
                && features.is_quick_play_singleplayer.is_none()
                && features.is_quick_play_multiplayer.is_none()
                && features.is_quick_play_realms.is_none()
                && features.has_quick_plays_support.is_none();

            resolution_check && remaining_check
        } else {
            true
        };

        let os_check = if let Some(os) = rule.os.as_ref() {
            let os_match = os.name.as_ref().is_none_or(|name| {
                name == std::env::consts::OS || (name == "osx" && cfg!(target_os = "macos"))
            });

            let arch_match = os
                .arch
                .as_ref()
                .is_none_or(|arch| arch == std::env::consts::ARCH);

            let os_version = OS_INFO.version();

            let version_match = if let Some(version_regex) = os.version.as_ref() {
                // Using to_string here is efficient enough, as this regex thing is really old and used rarely
                Regex::new(&version_regex)
                    .map(|r| r.is_match(&os_version.to_string()))
                    .unwrap_or(false)
            } else if let Some(version_range) = os.version_range.as_ref() {
                // os_info::Version derives Eq and Ord, which means we get easy comparison. and the from_string method makes it even easier
                let min_match = version_range.min.as_ref().is_none_or(|min| {
                    let min_version = os_info::Version::from_string(min);

                    *os_version >= min_version
                });

                let max_match = version_range.max.as_ref().is_none_or(|max| {
                    let max_version = os_info::Version::from_string(max);

                    *os_version <= max_version
                });

                min_match && max_match
            } else {
                true
            };

            os_match && arch_match && version_match
        } else {
            true
        };

        let rule_passed = feature_check && os_check;

        match rule.action {
            moyang::RuleAction::Allow if !rule_passed => {
                passed = false;
                break;
            }
            moyang::RuleAction::Disallow if rule_passed => {
                passed = false;
                break;
            }
            _ => {}
        }
    }

    passed
}

fn replace_placeholders(replacements: &[(&str, Cow<'_, str>)], arg: &str) -> String {
    let mut result = arg.to_string();

    for (key, value) in replacements.iter() {
        result = result.replace(key, value.as_ref());
    }

    result
}

fn collect_arguments(args: &[moyang::Argument], has_custom_resolution: bool) -> Vec<String> {
    args.iter()
        .flat_map(|arg| match arg {
            moyang::Argument::Plain(value) => vec![value.clone()],
            moyang::Argument::Conditional { rules, value }
                if matches_rules(&rules, has_custom_resolution) =>
            {
                match value {
                    moyang::ArgumentValue::Single(value) => vec![value.clone()],
                    moyang::ArgumentValue::Multiple(value_list) => value_list.clone(),
                }
            }
            moyang::Argument::DefaultValue { value } => match value {
                moyang::ArgumentValue::Single(value) => vec![value.clone()],
                moyang::ArgumentValue::Multiple(value_list) => value_list.clone(),
            },
            moyang::Argument::Unknown(v) => {
                spdlog::warn!("found unknown launch argument: {:?}", v);
                vec![]
            }
            _ => vec![],
        })
        .filter(|a| !(a.starts_with("-Xms") || a.starts_with("-Xmx"))) // filter out appended args
        .collect()
}

fn extract_natives(
    libraries: &[moyang::Library],
    library_path: &Path,
    natives_path: &Path,
) -> LaunchResult<()> {
    std::fs::create_dir_all(natives_path).context(IoSnafu)?;

    let os_classifier = if cfg!(target_os = "macos") {
        "osx"
    } else {
        std::env::consts::OS
    };

    let arch_bits = if cfg!(target_pointer_width = "64") {
        "64"
    } else {
        "32"
    };

    for library in libraries.iter() {
        let Some(natives) = library.natives.as_ref() else {
            continue;
        };

        let Some(classifier_key) = natives.get(os_classifier) else {
            continue;
        };

        let classifier_key = classifier_key.replace("${arch}", arch_bits);

        let Some(jar_path) = library
            .downloads
            .as_ref()
            .and_then(|downloads| downloads.classifiers.as_ref()?.get(&classifier_key))
            .map(|n| library_path.join(&n.path))
        else {
            continue;
        };

        let excludes = library
            .extract
            .as_ref()
            .map(|e| e.exclude.clone())
            .unwrap_or_default();

        let jar_file = std::fs::File::open(jar_path).context(IoSnafu)?;
        let mut archive = zip::ZipArchive::new(jar_file).context(ZipSnafu)?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).context(ZipSnafu)?;
            let name = file.name().to_string();

            if file.is_dir() || excludes.contains(&name) {
                continue;
            };

            let out_path = natives_path.join(&name);
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent).context(IoSnafu)?;
            };

            std::io::copy(
                &mut file,
                &mut std::fs::File::create(&out_path).context(IoSnafu)?,
            )
            .context(IoSnafu)?;
        }
    }

    Ok(())
}

#[derive(Debug)]
pub struct LaunchArgs {
    pub game_args: Vec<String>,
    pub jvm_args: Vec<String>,
    pub main_class: String,
    pub game_path: PathBuf,
    pub java_bin: PathBuf,
    pub linux_settings: Option<LinuxSettings>,
    pub legacy_logging: bool,
}

pub fn build_launch_args(
    detail: &moyang::VersionDetail,
    chosen_account: &Account,
    inst: &Instance,
    java: &JavaInstall,
    data_path: &Path,
) -> LaunchResult<LaunchArgs> {
    let game_path = inst.path.join(MINECRAFT_DIR);

    let classpath_separator = if cfg!(windows) { ";" } else { ":" };

    let library_path = data_path.join("libraries");

    let client_classpath = data_path.join(format!(
        "versions/{}/{}.jar",
        inst.metadata.version, inst.metadata.version
    ));

    let mut classpath: Vec<PathBuf> = vec![client_classpath];

    // add the libraries to the classpath
    classpath.extend(
        detail
            .libraries
            .iter()
            .filter(|lib| lib.natives.is_none())
            .filter(|lib| {
                lib.rules
                    .as_ref()
                    .is_none_or(|r| matches_rules(r, inst.settings.window_settings.enabled))
            })
            .map(|lib| {
                if let Some(artifact) = lib
                    .downloads
                    .as_ref()
                    .and_then(|downloads| downloads.artifact.as_ref())
                {
                    library_path.join(&artifact.path)
                } else {
                    library_path.join(moyang::maven_to_path(&lib.name))
                }
            }),
    );

    let asset_index = detail
        .asset_index
        .as_ref()
        .map(|v| v.id.as_str())
        .unwrap_or("legacy");

    let assets_path = data_path.join("assets");
    let natives_path = game_path.join("natives");

    let Ok(constructed_classpath) = std::env::join_paths(classpath)
        .context(JoinPathsSnafu)?
        .into_string()
    else {
        whatever!(
            "failed to turn classpath joined paths into string. this is a really spooky error that shouldn't happen"
        );
    };

    let mut replacement_vars: Vec<(&str, Cow<'_, str>)> = vec![
        ("${classpath}", Cow::Borrowed(&constructed_classpath)),
        ("${auth_player_name}", Cow::Borrowed(&chosen_account.name)),
        ("${version_name}", Cow::Borrowed(&inst.metadata.version)),
        ("${game_directory}", game_path.to_string_lossy()),
        ("${assets_root}", assets_path.to_string_lossy()),
        ("${assets_index_name}", asset_index.into()),
        ("${natives_directory}", natives_path.to_string_lossy()),
        ("${auth_uuid}", Cow::Borrowed(&chosen_account.uuid)),
        (
            "${auth_access_token}",
            chosen_account
                .token
                .as_ref()
                .map(|t| t.access_token.as_str())
                .unwrap_or("0")
                .into(),
        ),
        (
            "${version_type}",
            detail
                .version_type
                .map(moyang::VersionType::as_str)
                .unwrap_or("release")
                .into(),
        ),
        ("${launcher_name}", "RustyLauncher".into()), // Launcher version is ignored by the game, so it isn't included here.
        // Legacy arguments
        ("${user_properties}", "{}".into()),
    ];

    // I really don't know how much these condition checks save, but I guess it's more explicit and nicer
    if inst.settings.window_settings.enabled {
        replacement_vars.extend([
            (
                "${resolution_width}",
                inst.settings.window_settings.width.to_string().into(),
            ),
            (
                "${resolution_height}",
                inst.settings.window_settings.height.to_string().into(),
            ),
        ]);
    }

    if matches!(
        inst.metadata.install.loader(),
        Loader::Forge | Loader::NeoForge
    ) {
        replacement_vars.extend([
            ("${library_directory}", library_path.to_string_lossy()),
            ("${classpath_separator}", classpath_separator.into()),
        ]);
    };

    // Collect all JVM/game/default JVM arguments. Give jvm its own vec early to add custom args
    let mut jvm_args: Vec<String> = vec![
        format!("-Xms{}M", inst.settings.java_settings.min_mb),
        format!("-Xmx{}M", inst.settings.java_settings.max_mb),
    ];

    let (mut game_args, default_jvm_args): (Vec<String>, Option<Vec<String>>) =
        if let Some(arguments) = detail.arguments.as_ref() {
            let game: Vec<String> =
                collect_arguments(&arguments.game, inst.settings.window_settings.enabled)
                    .iter()
                    .map(|a| replace_placeholders(&replacement_vars, a))
                    .collect();
            jvm_args.extend(
                collect_arguments(&arguments.jvm, inst.settings.window_settings.enabled)
                    .iter()
                    .map(|a| replace_placeholders(&replacement_vars, a)),
            );
            let default_jvm: Option<Vec<String>> =
                arguments.default_user_jvm.as_ref().map(|default| {
                    collect_arguments(&default, inst.settings.window_settings.enabled)
                        .iter()
                        .map(|a| replace_placeholders(&replacement_vars, a))
                        .collect()
                });

            (game, default_jvm)
        } else if let Some(legacy_arguments) = detail.minecraft_arguments.as_ref() {
            jvm_args.extend([
                format!(
                    "-Djava.library.path={}",
                    natives_path.to_string_lossy().as_ref()
                ),
                String::from("-cp"),
                constructed_classpath.clone(),
            ]);

            let game: Vec<String> = legacy_arguments
                .split_whitespace()
                .map(|a| replace_placeholders(&replacement_vars, a))
                .collect();
            (game, None)
        } else {
            whatever!("detail has no arguments nor minecraftArguments.")
        };

    // Add more to the JVM args according to user settings and the version detail
    if inst.settings.java_settings.optimized_defaults {
        if let Some(default_jvm_args) = default_jvm_args {
            jvm_args.extend(default_jvm_args);
        } else {
            // use prebuilt args
            let gc_args: &[&str] = match java.major {
                8..=16 => &G1GC_FLAGS,
                21..=23 => &GENERATIONAL_ZGC,
                17..=20 | 24.. => &ZGC,
                _ => &[],
            };

            jvm_args.extend(gc_args.iter().map(|s| s.to_string()));
        }
    }

    if let Some(logging) = detail.logging.as_ref()
        && let Some(client) = logging.client.as_ref()
    {
        // properly handle the provided command here instead of hardcoding a value

        let path = data_path.join(format!("log4j_config/{}", &client.file.id));
        let command = client
            .argument
            .replace("${path}", path.to_string_lossy().as_ref());

        jvm_args.extend([command]);
    }

    // Apply authlib-injector if user's account is Ely.by
    if chosen_account.kind == AccountType::Ely {
        let agent_path =
            library_path.join(moyang::maven_to_path("moe.yushi:authlibinjector:0.0.0"));

        jvm_args.push(format!(
            "-javaagent:{}={}",
            agent_path.to_string_lossy(),
            "ely.by"
        ))
    }

    // Extend JVM & game args with user's custom args
    if !inst.settings.java_settings.custom_args.trim().is_empty() {
        let replaced = inst.settings.java_settings.custom_args.replace('\n', " ");

        jvm_args.extend(replaced.split_whitespace().map(|s| s.to_string()))
    }

    if !inst.settings.game_args.trim().is_empty() {
        let replaced = inst.settings.game_args.replace('\n', " ");

        game_args.extend(replaced.split_whitespace().map(|s| s.to_string()))
    }

    let main_class = detail
        .main_class
        .as_deref()
        .unwrap_or(MINECRAFT_DEFAULT_MAIN_CLASS)
        .to_owned();

    if !natives_path.exists() {
        extract_natives(&detail.libraries, &library_path, &natives_path)?;
    };

    Ok(LaunchArgs {
        game_args,
        jvm_args,
        main_class,
        game_path,
        java_bin: java.java_bin.clone(),
        linux_settings: inst.settings.linux_settings.clone(),
        legacy_logging: detail.logging.is_none(),
    })
}

#[cfg(target_os = "linux")]
fn build_launch_command(args: LaunchArgs) -> tokio::process::Command {
    let Some(linux_settings) = args.linux_settings else {
        let mut command = tokio::process::Command::new(args.java_bin);

        command
            .current_dir(args.game_path)
            .args(args.jvm_args)
            .arg(args.main_class)
            .args(args.game_args);
        return command;
    };

    let mut wrapped_command = if linux_settings.gamemode {
        let mut command = tokio::process::Command::new("gamemoderun");

        if linux_settings.mangohud {
            command.args(["mangohud", "--dlsym"]);
        };

        command.arg(&args.java_bin);

        command
    } else if linux_settings.mangohud {
        let mut command = tokio::process::Command::new("mangohud");
        command.arg("--dlsym");
        command.arg(&args.java_bin);

        command
    } else {
        tokio::process::Command::new(&args.java_bin)
    };

    wrapped_command
        .current_dir(args.game_path)
        .args(args.jvm_args)
        .arg(args.main_class)
        .args(args.game_args);
    wrapped_command
}

#[cfg(not(target_os = "linux"))]
fn build_launch_command(args: LaunchArgs) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(args.java_bin);

    command
        .current_dir(args.game_path)
        .args(args.jvm_args)
        .arg(args.main_class)
        .args(args.game_args);
    command
}

#[derive(Debug, Clone)]
pub enum LaunchMessage {
    Log(logging::LogLine),
}

enum LogStream {
    Stdout(String),
    Stderr(String),
}

static LOG_END_FINDER: LazyLock<memmem::Finder> =
    LazyLock::new(|| memmem::Finder::new("</log4j:Event>"));

async fn log_stream(
    output: &mut sipper::Sender<LaunchMessage>,
    stdout: ChildStdout,
    stderr: ChildStderr,
    legacy_logging: bool,
) {
    // the logging code remains as its mostly good enough

    let stdout_stream = FramedRead::new(stdout, BytesCodec::new()).filter_map(|l| async move {
        match l {
            Ok(bytes) => {
                let s = String::from_utf8_lossy(&bytes).into_owned();
                Some(LogStream::Stdout(s))
            }
            Err(e) => {
                spdlog::warn!("failed to get log from stdout: {:?}", e);
                None
            }
        }
    });

    let stderr_stream = FramedRead::new(stderr, BytesCodec::new()).filter_map(|l| async move {
        match l {
            Ok(bytes) => {
                let s = String::from_utf8_lossy(&bytes).into_owned();
                Some(LogStream::Stderr(s))
            }
            Err(e) => {
                spdlog::warn!("failed to get log from stderr: {:?}", e);
                None
            }
        }
    });

    let log_stream = stream::select(stdout_stream, stderr_stream);
    pin_mut!(log_stream);

    let mut xml_buffer = String::with_capacity(16384);

    while let Some(log) = log_stream.next().await {
        if legacy_logging {
            let log_content = match log {
                LogStream::Stdout(l) | LogStream::Stderr(l) => l,
            }; // Old minecraft used stderr alot

            let kind = logging::parse_legacy_line(&log_content);

            output
                .send(LaunchMessage::Log(logging::LogLine {
                    line: log_content,
                    kind,
                    timestamp_str: String::new(),
                    thread: String::new(),
                }))
                .await;
        } else {
            // Modern log4j with xml

            match log {
                LogStream::Stderr(log_content) => {
                    output
                        .send(LaunchMessage::Log(logging::LogLine {
                            line: log_content,
                            kind: logging::LogKind::Stderr,
                            timestamp_str: String::new(),
                            thread: String::new(),
                        }))
                        .await;
                }
                LogStream::Stdout(log_content) => {
                    xml_buffer.push_str(&log_content);
                    xml_buffer.push('\n');

                    if let Some(end) = LOG_END_FINDER.find(xml_buffer.as_bytes()) {
                        let event_len = end + "</log4j:Event>".len();

                        if let Some(parsed_log) = logging::parse_logs(&xml_buffer) {
                            output.send(LaunchMessage::Log(parsed_log)).await;
                        }

                        xml_buffer.drain(..event_len);
                    }
                }
            }
        }
    }
}

pub fn launch(
    args: LaunchArgs,
    logging_enabled: bool,
    receiver: oneshot::Receiver<()>,
) -> LaunchResult<impl Sipper<(), LaunchMessage>> {
    let legacy_logging = args.legacy_logging;

    let mut command = build_launch_command(args);

    if !logging_enabled {
        command.stdout(Stdio::null());
        command.stderr(Stdio::null());
    } else {
        command.stdout(Stdio::piped());
        command.stderr(Stdio::piped());
    };

    let mut child = command.spawn().context(IoSnafu)?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    Ok(sipper(move |output| async move {
        tokio::select! {
            _ = async {
                if logging_enabled && let Some(stdout) = stdout && let Some(stderr) = stderr {
                    let mut output2 = output.clone();

                    log_stream(&mut output2, stdout, stderr, legacy_logging).await;
                } else {
                    match child.wait().await {
                        Ok(_) => {},
                        Err(e) => {
                            spdlog::error!("failed to wait till instance exit: {:?}", e);
                        }
                    }
                }
            } => {
                spdlog::info!("instance finished working safely :)")
            }
            msg = receiver => {
                match msg {
                    Ok(_) => {
                        match child.kill().await {
                            Ok(_) => {
                                spdlog::info!("successfully killed instance!")
                            }
                            Err(e) => {
                                spdlog::error!("failed to kill instance. error: {:?}", e);
                            }
                        }
                    },
                    Err(e) => {
                        spdlog::error!("error while receiving oneshot messages: {:?}", e);
                    }
                }
            }
        }
    }))
}
