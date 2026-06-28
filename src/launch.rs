// We're launching

#[cfg(target_os = "linux")]
use crate::instances::LinuxSettings;
use crate::{handlers::logging, instances::MINECRAFT_DIR, moyang::maven_to_path};
use iced::{
    Task,
    futures::{StreamExt, pin_mut, stream::select},
    task::sipper,
    window,
};
use memchr::memmem;
use tokio_util::codec::{BytesCodec, FramedRead};

use crate::{
    Message,
    accounts::base::{Account, AccountType},
    instances::Instance,
    jarva::JavaInstall,
    moyang::{self, Argument, ArgumentValue, Rule, RuleAction, VersionDetail},
};
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::LazyLock,
};

fn get_os_version() -> String {
    let info = os_info::get();
    info.version().to_string()
}

fn parse_version(v: &str) -> Vec<u32> {
    v.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

fn cmp_version(a: &[u32], b: &[u32]) -> std::cmp::Ordering {
    let len = a.len().max(b.len());
    for i in 0..len {
        match a
            .get(i)
            .copied()
            .unwrap_or(0)
            .cmp(&b.get(i).copied().unwrap_or(0))
        {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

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
                // version check!
                let version_ok = match (&os.version, &os.version_range) {
                    (Some(pattern), _) => regex::Regex::new(pattern)
                        .map(|re| re.is_match(&get_os_version()))
                        .unwrap_or(false),
                    (None, Some(range)) => {
                        let actual = parse_version(&get_os_version());
                        let min_ok = range.min.as_deref().is_none_or(|m| {
                            cmp_version(&actual, &parse_version(m)) != std::cmp::Ordering::Less
                        });
                        let max_ok = range.max.as_deref().is_none_or(|m| {
                            cmp_version(&actual, &parse_version(m)) != std::cmp::Ordering::Greater
                        });
                        min_ok && max_ok
                    }
                    (None, None) => true,
                };

                name_ok && arch_ok && version_ok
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
            Argument::DefaultValue { value } => match value {
                ArgumentValue::Single(s) => vec![s.clone()],
                ArgumentValue::Multiple(v) => v.clone(),
            },
            Argument::Unknown(_) => vec![],
        })
        .filter(|s| {
            let lowercase = s.to_lowercase();
            !lowercase.starts_with("-xmx") && !lowercase.starts_with("-xms") // Skip memory args, these will be set by the launcher.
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

fn apply_authlib(final_jvm_args: &mut Vec<String>, data_path: &Path, authlib: &str) {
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

fn build_launch_config(
    detail: &VersionDetail,
    instance: &Instance,
    account: &Account,
    java: &JavaInstall,
    data_path: &Path,
) -> anyhow::Result<LaunchConfig> {
    let game_dir = instance.path.join(MINECRAFT_DIR);
    let authlib = match account.kind {
        AccountType::Msa => "",
        AccountType::Ely => "ely.by",
        AccountType::Offline => "",
    };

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
        ("${user_type}", "mojang"), // just put mojang here, everything uses mojang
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

    let (jvm_args, mut game_args, default_jvm_args): (
        Vec<String>,
        Vec<String>,
        Option<Vec<String>>,
    ) = if let Some(ref arguments) = detail.arguments {
        let jvm = collect_args(&arguments.jvm)
            .iter()
            .map(|a| substitute(a, &vars))
            .collect();
        let game = collect_args(&arguments.game)
            .iter()
            .map(|a| substitute(a, &vars))
            .collect();
        let default_args = if let Some(ref default_args) = arguments.default_user_jvm {
            Some(
                collect_args(&default_args)
                    .iter()
                    .map(|a| substitute(a, &vars))
                    .collect(),
            )
        } else {
            None
        };
        (jvm, game, default_args)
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
        (jvm, game, None)
    } else {
        anyhow::bail!("version has neither arguments nor minecraftArguments")
    };

    if !instance.settings.game_args.is_empty() {
        let extra_args: Vec<String> = instance
            .settings
            .game_args
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();

        game_args.extend(extra_args);
    }

    if instance.settings.window_settings.enabled {
        game_args.extend(vec![
            "--width".to_string(),
            instance.settings.window_settings.width.to_string(),
            "--height".to_string(),
            instance.settings.window_settings.height.to_string(),
        ])
    }

    // add memory args
    let mut final_jvm_args = vec![
        format!("-Xmx{}M", instance.settings.java_settings.max_mb),
        format!("-Xms{}M", instance.settings.java_settings.min_mb),
    ];

    if !instance.settings.java_settings.custom_args.is_empty() {
        let normalized = instance
            .settings
            .java_settings
            .custom_args
            .clone()
            .replace("\n", " ");

        for arg in normalized.split_whitespace() {
            final_jvm_args.push(arg.to_string());
        }
    }

    if !authlib.is_empty() {
        apply_authlib(&mut final_jvm_args, data_path, authlib);
    }

    // Load optimized defaults
    if instance.settings.java_settings.optimized_defaults {
        if let Some(optimized_defaults) = default_jvm_args {
            final_jvm_args.extend(optimized_defaults);
        } else {
            // fallback to custom flags. i hope this is fine...

            let flags: &[&str] = match java.major {
                8..=16 => &AIKAR_FLAGS,
                17..=20 | 24.. => &ZGC,
                21..=23 => &GENERATIONAL_ZGC,
                _ => &[],
            };

            final_jvm_args.extend(flags.iter().map(|s| s.to_string()));
        }
    }

    final_jvm_args.extend(jvm_args);

    // logging
    if let Some(ref log_config) = detail.logging
        && let Some(ref client) = log_config.client
    {
        final_jvm_args.push(format!(
            "-Dlog4j.configurationFile={}",
            data_path
                .join("log4j_config")
                .join(&client.file.id)
                .to_string_lossy()
        ));
    }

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

#[derive(Debug)]
enum InternalLog {
    Stdout(String),
    Stderr(String),
}

pub fn build_command(
    java_bin: PathBuf,
    jvm_args: Vec<String>,
    main_class: String,
    game_args: Vec<String>,
    game_dir: PathBuf,
    #[cfg(target_os = "linux")] linux_settings: &LinuxSettings,
) -> tokio::process::Command {
    #[cfg(target_os = "linux")]
    {
        if linux_settings.gamemode {
            // start here

            let mut cmd = tokio::process::Command::new("gamemoderun");

            if linux_settings.mangohud {
                cmd.arg("mangohud");
            }

            cmd.arg(java_bin)
                .args(jvm_args)
                .arg(main_class)
                .args(game_args)
                .current_dir(game_dir);
            return cmd;
        }

        if linux_settings.mangohud {
            let mut cmd = tokio::process::Command::new("mangohud");
            cmd.arg(java_bin)
                .args(jvm_args)
                .arg(main_class)
                .args(game_args)
                .current_dir(game_dir);
            return cmd;
        }
    };

    let mut cmd = tokio::process::Command::new(java_bin);
    cmd.args(jvm_args)
        .arg(main_class)
        .args(game_args)
        .current_dir(game_dir);

    cmd
}

pub fn launch(
    detail: &VersionDetail,
    instance: &Instance,
    account: &Account,
    java: &JavaInstall,
    data_path: &Path,
) -> anyhow::Result<tokio::process::Child> {
    let config = build_launch_config(detail, instance, account, java, data_path)?;

    let mut cmd = build_command(
        config.java_bin,
        config.jvm_args,
        config.main_class,
        config.game_args,
        config.game_dir,
        #[cfg(target_os = "linux")]
        &instance.settings.linux_settings,
    );
    cmd.stdout(Stdio::null()).stderr(Stdio::null());

    Ok(cmd.spawn()?)
}

static LOG_END_FINDER: LazyLock<memmem::Finder> =
    LazyLock::new(|| memmem::Finder::new("</log4j:Event>"));

pub fn llaunch(
    detail: &VersionDetail,
    instance: &Instance,
    account: &Account,
    java: &JavaInstall,
    data_path: &Path,
    window_id: window::Id,
) -> anyhow::Result<(tokio::process::Child, Task<Message>)> {
    let config = build_launch_config(detail, instance, account, java, data_path)?;

    let mut cmd = build_command(
        config.java_bin,
        config.jvm_args,
        config.main_class,
        config.game_args,
        config.game_dir,
        #[cfg(target_os = "linux")]
        &instance.settings.linux_settings,
    );

    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;

    let stderr = child.stderr.take().unwrap();
    let stdout = child.stdout.take().unwrap();

    let legacy = detail.logging.is_none();

    let sip = sipper(move |mut output| async move {
        let stdout_stream = FramedRead::new(stdout, BytesCodec::new()).filter_map(|l| async move {
            match l {
                Ok(bytes) => {
                    let s = String::from_utf8_lossy(&bytes).into_owned();
                    Some(InternalLog::Stdout(s))
                }
                Err(e) => {
                    spdlog::error!("failed to get log from stdout: {:?}", e);
                    None
                }
            }
        });
        let stderr_stream = FramedRead::new(stderr, BytesCodec::new()).filter_map(|l| async move {
            match l {
                Ok(bytes) => {
                    let s = String::from_utf8_lossy(&bytes).into_owned();
                    Some(InternalLog::Stderr(s))
                }
                Err(e) => {
                    spdlog::error!("failed to get log from stderr: {:?}", e);
                    None
                }
            }
        });

        let stream = select(stdout_stream, stderr_stream);
        pin_mut!(stream);

        let mut xml_buffer = String::with_capacity(16384);

        while let Some(line) = stream.next().await {
            if legacy {
                let line_content = match line {
                    InternalLog::Stderr(l) | InternalLog::Stdout(l) => l,
                }; // the thing where it came from doesn't matter much here; old minecraft was incredibly chatty in stderr

                let kind = logging::parse_legacy_line(&line_content);

                output
                    .send(logging::LogLine {
                        line: line_content,
                        kind,
                        timestamp_str: String::new(),
                        thread: String::new(),
                    })
                    .await;
            } else {
                // Modern log4j, great :)
                match line {
                    InternalLog::Stderr(l) => {
                        // immediately assume this is an error. usually, VERY unexpected crashes are printed here
                        output
                            .send(logging::LogLine {
                                line: l,
                                kind: logging::LogKind::Error,
                                timestamp_str: String::new(),
                                thread: String::new(),
                            })
                            .await;
                    }
                    InternalLog::Stdout(l) => {
                        xml_buffer.push_str(&l);
                        xml_buffer.push('\n');

                        if let Some(end) = LOG_END_FINDER.find(xml_buffer.as_bytes()) {
                            let event_len = end + "</log4j:Event>".len();

                            if let Some(parsed) = logging::parse_logs(&xml_buffer) {
                                output.send(parsed).await;
                            }

                            xml_buffer.drain(..event_len);
                        }
                    }
                }
            }
        }

        ()
    });

    let task = Task::sip(
        sip,
        move |line| Message::Logging {
            window: window_id,
            event: logging::Event::Line(line),
        },
        move |_| Message::Logging {
            window: window_id,
            event: logging::Event::Stopped,
        },
    );

    Ok((child, task))
}
