// We're launching

use std::path::Path;

use anyhow::Context;

use crate::{
    accounts::base::{Account, AccountType},
    instances::Instance,
    jarva::JavaInstall,
    moyang::{self, Argument, ArgumentValue, Rule, RuleAction, VersionDetail},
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
                let name_ok = os.name.as_deref().map_or(true, |n| {
                    n == std::env::consts::OS || (n == "osx" && cfg!(target_os = "macos"))
                });
                let arch_ok = os.arch.as_deref().map_or(true, |a| {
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

fn build_classpath(detail: &VersionDetail, data_path: &Path, game_dir: &Path) -> String {
    let sep = if cfg!(windows) { ";" } else { ":" };

    let mut paths: Vec<String> = detail
        .libraries
        .iter()
        .filter(|lib| lib.natives.is_none()) // natives aren't on the classpath
        .filter(|lib| lib.rules.as_ref().map_or(true, |r| evaluate_rules(r)))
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
        .collect();

    paths.push(game_dir.join("client.jar").to_string_lossy().into_owned());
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

pub fn launch(
    detail: &VersionDetail,
    instance: &Instance,
    account: &Account,
    java: &JavaInstall,
    data_path: &Path,
) -> anyhow::Result<std::process::Child> {
    match account.kind {
        AccountType::MSA => {}
        AccountType::Ely => todo!(),
        AccountType::Offline => todo!(),
    };
    let game_dir = instance.path.join(".minecraft");
    let classpath = build_classpath(detail, data_path, &game_dir);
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
        .context("Failed to get access token from account")?;

    let natives_dir = game_dir.join("natives");

    let vars = [
        ("${auth_player_name}", account.name.as_str()),
        ("${version_name}", detail.id.as_str()),
        ("${game_directory}", game_dir.to_str().unwrap_or(".")),
        ("${assets_root}", assets_dir.to_str().unwrap_or(".")),
        ("${assets_index_name}", asset_index),
        ("${auth_uuid}", account.uuid.as_str()),
        ("${auth_access_token}", token),
        ("${user_type}", "msa"),
        ("${version_type}", "release"),
        ("${natives_directory}", natives_dir.to_str().unwrap_or(".")),
        ("${launcher_name}", "RustyLauncher"),
        ("${launcher_version}", "1.0"),
        ("${classpath}", &classpath),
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

    let main_class = detail
        .main_class
        .as_deref()
        .unwrap_or("net.minecraft.client.main.Main");

    extract_natives(detail, data_path, &natives_dir)?;

    let mut cmd = std::process::Command::new(&java.java_bin);
    cmd.args(&jvm_args)
        .arg(main_class)
        .args(&game_args)
        .current_dir(&game_dir);

    Ok(cmd.spawn()?)
}
