use modrinth_sandbox::{
    SandboxArg, SandboxEnv, SandboxStdio,
    minecraft::{MinecraftCommand, setup_minecraft_command},
};
use regex::Regex;
use tokio_util::{
    codec::{BytesCodec, FramedRead},
    io::SyncIoBridge,
};
use which::which;
use zip::ZipArchive;

use crate::{
    ASSETS_DIR, LIBRARIES_DIR, SANDBOX_HOME_DIR, VERSIONS_DIR,
    accounts::{Account, SigninMethod},
    ely_patch::{AuthlibInjector, authlib_injector_path, ely_authlib_path},
    error::Error,
    mojang::{self, MOJANG_AUTHLIB_NAME, find_authlib_version},
    profiles::{Loader, LoaderInstall, MINECRAFT_DIR, Profile, Sandbox, UseElyPatch},
};
use fs::File;
use fs_err as fs;
use iced::{
    Task,
    futures::{StreamExt, channel::oneshot, pin_mut, stream},
    task::{Sipper, Straw, sipper},
};
use std::{
    borrow::Cow,
    io::{BufReader, PipeReader},
    path::PathBuf,
    sync::LazyLock,
};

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

pub fn matches_rules(rules: &[mojang::Rule]) -> bool {
    if rules.is_empty() {
        return true;
    };

    // Check all rules, set a bool and break upon mismatch
    let mut passed = true;
    for rule in rules.iter() {
        let feature_check = rule.features.is_none();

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
            mojang::RuleAction::Allow if !rule_passed => {
                passed = false;
                break;
            }
            mojang::RuleAction::Disallow if rule_passed => {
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

fn collect_arguments(args: &[mojang::Argument]) -> Vec<String> {
    args.into_iter()
        .flat_map(|arg| match arg {
            mojang::Argument::Plain(value) => vec![value.clone()],
            mojang::Argument::Conditional { rules, value } if matches_rules(&rules) => {
                match value {
                    mojang::ArgumentValue::Single(value) => vec![value.clone()],
                    mojang::ArgumentValue::Multiple(value_list) => value_list.clone(),
                }
            }
            mojang::Argument::DefaultValue { value } => match value {
                mojang::ArgumentValue::Single(value) => vec![value.clone()],
                mojang::ArgumentValue::Multiple(value_list) => value_list.clone(),
            },
            mojang::Argument::Unknown(v) => {
                log::warn!("found unknown launch argument: {:?}", v);
                vec![]
            }
            _ => vec![],
        })
        .filter(|a| {
            !(a.starts_with("-Xms")
                || a.starts_with("-Xmx")
                || a.starts_with("-cp")
                || a == "${classpath}")
        }) // filter out appended args
        .collect()
}

pub fn extract_natives(
    libraries: &[mojang::Library],
    natives_path: PathBuf,
) -> Task<Result<(), Error>> {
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

    let libraries_to_extract: Vec<(PathBuf, Vec<String>)> = libraries
        .iter()
        .filter_map(|library| {
            if library
                .rules
                .as_ref()
                .is_some_and(|rules| !matches_rules(rules))
            {
                return None;
            };

            let Some(natives) = library.natives.as_ref() else {
                return None;
            };

            let Some(classifier_key) = natives.get(os_classifier) else {
                return None;
            };

            let classifier_key = classifier_key.replace("${arch}", arch_bits);

            let Some(jar_path) = library
                .downloads
                .as_ref()
                .and_then(|downloads| downloads.classifiers.as_ref()?.get(&classifier_key))
                .map(|f| match f.path.as_ref() {
                    Some(path) => LIBRARIES_DIR.join(path),
                    None => LIBRARIES_DIR.join(mojang::maven_to_path(&library.name)),
                })
            else {
                return None;
            };

            let excludes = library
                .extract
                .as_ref()
                .map(|extract| extract.exclude.clone())
                .unwrap_or_default();

            Some((jar_path, excludes))
        })
        .collect();

    Task::future(async move {
        fs_err::tokio::create_dir_all(&natives_path).await?;

        tokio::task::spawn_blocking(move || -> Result<(), Error> {
            for (jar_path, excludes) in libraries_to_extract.into_iter() {
                let jar_file = BufReader::new(File::open(jar_path)?);
                let mut archive = ZipArchive::new(jar_file)?;

                for file_index in 0..archive.len() {
                    let mut file = archive.by_index(file_index)?;
                    let name = file.name()?.to_string();

                    if file.is_dir() || excludes.contains(&name) {
                        continue;
                    };

                    let extracted_path = natives_path.join(&name);

                    if let Some(parent) = extracted_path.parent() {
                        fs::create_dir_all(parent)?;
                    };

                    let mut extracted_file = File::create(&extracted_path)?;
                    std::io::copy(&mut file, &mut extracted_file)?;
                }
            }

            Ok(())
        })
        .await
        .unwrap()
    })
}

#[derive(Debug)]
pub struct LaunchArgs {
    pub game_args: Vec<String>,
    pub jvm_args: Vec<String>,
    pub classpath: Vec<PathBuf>,
    pub wrapper_args: Vec<String>,
    pub main_class: String,
    pub game_path: PathBuf,
    pub java_home: PathBuf,
    pub logging_enabled: bool,
    pub sandbox: Sandbox,
}

const FORGE_WRAPPER_MAIN_CLASS: &str = "io.github.zekerzhayard.forgewrapper.installer.Main";
pub const NATIVES_DIR: &str = "natives";

impl LaunchArgs {
    pub fn build(
        version_detail: mojang::VersionDetail,
        chosen_account: &Account,
        profile: &Profile,
        java_home: PathBuf,
        java_major: u16,
        authlib_injector: Option<AuthlibInjector>,
    ) -> Result<Self, Error> {
        let mojang::VersionDetail {
            arguments,
            minecraft_arguments,
            libraries,
            asset_index,
            main_class: set_main_class,
            tweakers,
            ..
        } = version_detail;

        let game_path = profile.path.join(MINECRAFT_DIR);

        let classpath_separator = if cfg!(windows) { ";" } else { ":" };

        let client_classpath = VERSIONS_DIR
            .join(&profile.metadata.version)
            .join(format!("{}.jar", &profile.metadata.version));

        let mut classpath: Vec<PathBuf> = vec![client_classpath];

        #[derive(PartialEq)]
        enum SkinPatchMethod {
            AuthlibPatch,
            AuthlibInjector {
                arguments: Vec<String>,
                server: String,
            },
            Skip,
        }

        let prefer_skin_patch = profile.settings.use_ely_patch == UseElyPatch::Always
            || (profile.settings.use_ely_patch == UseElyPatch::WithElyAccount
                && chosen_account.method == SigninMethod::Ely);

        let skin_patch_method = if prefer_skin_patch
            && let Some(version) = find_authlib_version(&libraries)
        {
            if LIBRARIES_DIR.join(ely_authlib_path(&version)).exists() {
                SkinPatchMethod::AuthlibPatch
            } else if let Some(AuthlibInjector {
                arguments, server, ..
            }) = authlib_injector
                && LIBRARIES_DIR.join(authlib_injector_path()).exists()
            {
                SkinPatchMethod::AuthlibInjector { arguments, server }
            } else {
                return Err(Error::Whatever("authlib patch and authlib injector don't exist as files, with Ely.by patch being preferred. this shouldn't happen".into()));
            }
        } else {
            SkinPatchMethod::Skip
        };

        // add the libraries to the classpath
        itertools::process_results(
            libraries
                .iter()
                .filter(|lib| lib.natives.is_none())
                .filter(|lib| lib.rules.as_ref().is_none_or(|r| matches_rules(r)))
                .map(|lib| {
                    if let Some(authlib_version) = lib.name.strip_prefix(MOJANG_AUTHLIB_NAME)
                        && skin_patch_method == SkinPatchMethod::AuthlibPatch
                    {
                        return Ok(LIBRARIES_DIR.join(ely_authlib_path(authlib_version)));
                    };

                    let path = if let Some(artifact_path) = lib
                        .downloads
                        .as_ref()
                        .and_then(|downloads| downloads.artifact.as_ref()?.path.as_ref())
                    {
                        LIBRARIES_DIR.join(artifact_path)
                    } else {
                        LIBRARIES_DIR.join(mojang::maven_to_path(&lib.name))
                    };

                    if !path.exists() {
                        return Err(Error::Whatever(format!(
                            "REQUIRED library doesn't exist. name: {}, path: {}",
                            lib.name,
                            path.display(),
                        )));
                    };

                    Ok(path)
                }),
            |path| classpath.extend(path),
        )?;

        let asset_index = asset_index
            .as_ref()
            .map(|v| v.id.as_str())
            .unwrap_or("legacy");

        let natives_path = game_path.join(NATIVES_DIR);

        let mut replacement_vars: Vec<(&str, Cow<'_, str>)> = vec![
            (
                "${auth_player_name}",
                Cow::Borrowed(&chosen_account.username),
            ),
            ("${version_name}", Cow::Borrowed(&profile.metadata.version)),
            ("${game_directory}", game_path.to_string_lossy()),
            ("${assets_root}", ASSETS_DIR.to_string_lossy()),
            ("${assets_index_name}", asset_index.into()),
            ("${natives_directory}", natives_path.to_string_lossy()),
            ("${auth_uuid}", Cow::Owned(chosen_account.uuid.to_string())),
            (
                "${auth_access_token}",
                chosen_account.access_token.as_deref().unwrap_or("0").into(),
            ),
            (
                "${version_type}",
                version_detail
                    .version_type
                    .map(|version_type| <&'static str>::from(version_type))
                    .unwrap_or("release")
                    .into(),
            ),
            ("${launcher_name}", "RustyLauncher".into()), // Launcher version is ignored by the game, so it isn't included here.
            // Legacy arguments
            ("${user_properties}", "{}".into()),
        ];

        if matches!(
            profile.metadata.install.loader(),
            Loader::Forge | Loader::NeoForge
        ) {
            replacement_vars.extend([
                ("${library_directory}", LIBRARIES_DIR.to_string_lossy()),
                ("${classpath_separator}", classpath_separator.into()),
            ]);
        };

        let main_class = set_main_class
            .as_deref()
            .unwrap_or(MINECRAFT_DEFAULT_MAIN_CLASS)
            .to_owned();

        let (mut game_args, mut jvm_args, default_user_jvm_args): (
            Vec<String>,
            Vec<String>,
            Option<Vec<String>>,
        ) = {
            let (mut vanilla_args, mut jvm_args, mut default_user_jvm) =
                (Vec::new(), Vec::new(), None);

            // tweakers, will be removed in a future release (or kept for backwards compatibility)
            if let Some(tweakers) = tweakers {
                vanilla_args.extend(
                    tweakers
                        .into_iter()
                        .flat_map(|tweaker| ["--tweakClass".to_string(), tweaker]),
                );
            };

            if let Some(string_arguments) = minecraft_arguments {
                vanilla_args.extend(
                    string_arguments
                        .split_whitespace()
                        .map(|arg| replace_placeholders(&replacement_vars, arg)),
                );
            };

            if let Some(arguments) = arguments {
                if vanilla_args.is_empty() {
                    // no string arguments appended

                    vanilla_args.extend(
                        collect_arguments(&arguments.game)
                            .iter()
                            .map(|arg| replace_placeholders(&replacement_vars, arg)),
                    )
                };

                jvm_args.extend(
                    collect_arguments(&arguments.jvm)
                        .iter()
                        .map(|arg| replace_placeholders(&replacement_vars, arg)),
                );

                if let Some(default_user_jvm_args) = &arguments.default_user_jvm {
                    default_user_jvm = Some(
                        collect_arguments(default_user_jvm_args)
                            .iter()
                            .map(|arg| replace_placeholders(&replacement_vars, arg))
                            .collect(),
                    )
                };
            };

            // push default args
            if jvm_args.is_empty() {
                jvm_args.push(format!("-Djava.library.path={}", natives_path.display()));
            };

            if main_class == FORGE_WRAPPER_MAIN_CLASS
                && let Some(prefix) = (match &profile.metadata.install {
                    LoaderInstall::NeoForge { version } => {
                        let standard_path = mojang::maven_to_path(&format!(
                            "net.neoforged:neoforge:{version}:installer"
                        ));

                        Some(if !LIBRARIES_DIR.join(&standard_path).exists() {
                            mojang::maven_to_path(&format!(
                                "net.neoforged:forge:{}-{version}:installer",
                                &profile.metadata.version
                            ))
                        } else {
                            standard_path
                        })
                    }
                    LoaderInstall::Forge { version } => Some(mojang::maven_to_path(&format!(
                        "net.minecraftforge:forge:{}-{version}:installer",
                        &profile.metadata.version
                    ))),
                    _ => None,
                })
            {
                jvm_args.extend([
                    format!("-Dforgewrapper.librariesDir={}", LIBRARIES_DIR.display()),
                    format!(
                        "-Dforgewrapper.installer={}",
                        LIBRARIES_DIR.join(prefix).display()
                    ),
                    format!(
                        "-Dforgewrapper.minecraft={}",
                        VERSIONS_DIR
                            .join(&profile.metadata.version)
                            .join(format!("{}.jar", &profile.metadata.version))
                            .display()
                    ),
                ])
            };

            if let SkinPatchMethod::AuthlibInjector { arguments, server } = skin_patch_method {
                log::info!("using authlib-injector fallback!");
                jvm_args.push(format!(
                    "-javaagent:{}={server}",
                    LIBRARIES_DIR.join(authlib_injector_path()).display()
                ));
                jvm_args.extend(arguments);
            }

            (vanilla_args, jvm_args, default_user_jvm)
        };

        jvm_args.extend([
            format!("-Xms{}M", profile.settings.java.min_mib),
            format!("-Xmx{}M", profile.settings.java.max_mib),
        ]);

        // Add more to the JVM args according to user settings and the version detail
        if profile.settings.java.optimized_defaults {
            if let Some(default_user_jvm_args) = default_user_jvm_args {
                jvm_args.extend(default_user_jvm_args);
            } else {
                // use prebuilt args
                let gc_args: &[&str] = match java_major {
                    8..=16 => &G1GC_FLAGS,
                    21..=23 => &GENERATIONAL_ZGC,
                    17..=20 | 24.. => &ZGC,
                    _ => &[],
                };

                jvm_args.extend(gc_args.iter().map(|s| s.to_string()));
            }
        }

        // Extend JVM & game args with user's custom args
        if !profile.settings.java.custom_args.trim().is_empty() {
            let replaced = profile.settings.java.custom_args.replace('\n', " ");

            jvm_args.extend(replaced.split_whitespace().map(|s| s.to_string()))
        }

        if !profile.settings.custom_game_args.trim().is_empty() {
            let replaced = profile.settings.custom_game_args.replace('\n', " ");

            game_args.extend(replaced.split_whitespace().map(|s| s.to_string()))
        }

        let wrapper_args = if !profile.settings.custom_wrapper_args.trim().is_empty() {
            let replaced = profile.settings.custom_wrapper_args.replace('\n', " ");

            replaced.split_whitespace().map(|s| s.to_string()).collect()
        } else {
            vec![]
        };

        Ok(Self {
            classpath,
            game_args,
            jvm_args,
            main_class,
            game_path,
            java_home,
            wrapper_args,
            logging_enabled: profile.settings.logging_enabled,
            sandbox: profile.settings.sandbox.clone(),
        })
    }

    fn build_launch_command(self) -> MinecraftCommand {
        let Self {
            java_home,
            game_args,
            jvm_args,
            main_class,
            game_path,
            classpath,
            sandbox,
            ..
        } = self;

        let mut read_only_paths = vec![LIBRARIES_DIR.to_path_buf()];
        read_only_paths.extend(sandbox.read_only_paths);

        let mut mc = MinecraftCommand::default();
        mc.jre_path = java_home;
        mc.jvm_args = jvm_args
            .into_iter()
            .map(|arg| SandboxArg::from(arg))
            .collect();
        mc.classpath = classpath;
        mc.main_class = main_class.into();
        mc.main_class_args = game_args
            .into_iter()
            .map(|arg| SandboxArg::from(arg))
            .collect();
        mc.natives_path = game_path.join(NATIVES_DIR);
        mc.assets_path = ASSETS_DIR.to_path_buf();
        mc.instance_path = game_path;
        mc.persistent_dir = sandbox.enabled.then(|| SANDBOX_HOME_DIR.to_path_buf());
        mc.read_only_paths = read_only_paths;
        mc.read_write_paths = sandbox.read_write_paths;
        mc.allow_network = sandbox.allow_network;

        mc
    }

    pub fn launch(self, receiver: oneshot::Receiver<()>) -> impl Straw<(), Message, Error> {
        let logging_enabled = self.logging_enabled;
        let sandboxing_enabled = self.sandbox.enabled;
        let wrapper_args = self.wrapper_args.clone();
        let mut command = self.build_launch_command();

        if !logging_enabled {
            command.stdout = SandboxStdio::Null;
            command.stderr = SandboxStdio::Null;
        } else {
            command.stdout = SandboxStdio::Pipe;
            command.stderr = SandboxStdio::Pipe;
        };

        sipper(async move |output| {
            let mut command = setup_minecraft_command(command).await?;

            let sandbox_env = if sandboxing_enabled {
                SandboxEnv::new().await?
            } else {
                let mut wrapper_args = wrapper_args.into_iter();

                if let Some(wrapper) = wrapper_args.next()
                    && let Ok(path) = which(&wrapper)
                {
                    let java = std::mem::replace(&mut command.executable, path);
                    let mut args: Vec<SandboxArg> = wrapper_args
                        .into_iter()
                        .map(|arg| SandboxArg::from(arg))
                        .collect();
                    args.push(java.into());
                    args.append(&mut command.args);

                    command.args = args;
                }

                SandboxEnv::noop()
            };

            let mut child = sandbox_env.spawn(command).await?;

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();

            tokio::select! {
                _ = async {
                    if logging_enabled && let Some(stdout) = stdout && let Some(stderr) = stderr {
                        let output_clone = output.clone();

                        log_stream(stdout, stderr).run(output_clone).await;
                    } else {
                        match child.wait().await {
                            Ok(_) => {},
                            Err(e) => {
                                log::error!("failed to wait till profile exit: {:?}", e);
                            }
                        }
                    }
                } => {
                    log::info!("profile exited")
                }
                msg = receiver => {
                    match msg {
                        Ok(_) => {
                            match child.kill().await {
                                Ok(_) => {
                                    log::info!("successfully killed profile!")
                                }
                                Err(e) => {
                                    log::error!("failed to kill profile. error: {:?}", e);
                                }
                            }
                        },
                        Err(e) => {
                            log::error!("error while receiving oneshot messages: {:?}", e);
                        }
                    }
                }
            };

            Ok(())
        })
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Log(String),
}

fn log_stream(stdout: PipeReader, stderr: PipeReader) -> impl Sipper<(), Message> {
    sipper(async move |mut output| {
        let async_pipe_reader = |mut pipe: PipeReader| {
            let (reader, writer) = tokio::io::duplex(64 * 1024);
            let mut writer = SyncIoBridge::new(writer);
            std::thread::spawn(move || std::io::copy(&mut pipe, &mut writer));
            reader
        };

        let stdout = async_pipe_reader(stdout);
        let stderr = async_pipe_reader(stderr);

        let stdout_stream = FramedRead::new(stdout, BytesCodec::new()).filter_map(|l| async move {
            match l {
                Ok(bytes) => {
                    let s = String::from_utf8_lossy(&bytes).into_owned();
                    Some(s)
                }
                Err(e) => {
                    log::warn!("failed to get log from stdout: {:?}", e);
                    None
                }
            }
        });

        let stderr_stream = FramedRead::new(stderr, BytesCodec::new()).filter_map(|l| async move {
            match l {
                Ok(bytes) => {
                    let s = String::from_utf8_lossy(&bytes).into_owned();
                    Some(s)
                }
                Err(e) => {
                    log::warn!("failed to get log from stderr: {:?}", e);
                    None
                }
            }
        });

        let log_stream = stream::select(stdout_stream, stderr_stream);
        pin_mut!(log_stream);

        while let Some(text) = log_stream.next().await {
            output.send(Message::Log(text)).await;
        }
    })
}
