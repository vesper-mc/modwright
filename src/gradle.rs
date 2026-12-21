use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use crate::error::{AppError, AppResult};
use crate::project::{Loader, ModConfig, Project, ProjectKind, join_loaders};

pub fn wrapper_filename() -> &'static str {
    if cfg!(windows) {
        "gradlew.bat"
    } else {
        "gradlew"
    }
}

pub fn locate_gradlew(root: &Path) -> AppResult<PathBuf> {
    let path = root.join(wrapper_filename());
    if path.is_file() {
        Ok(path)
    } else {
        Err(AppError::env(format!(
            "Gradle wrapper '{}' not found in '{}'.",
            wrapper_filename(),
            root.display()
        )))
    }
}

pub fn build_task(
    project: &Project,
    all: bool,
    version: Option<&str>,
) -> AppResult<(String, Vec<String>)> {
    if all {
        return Ok(("buildAll".to_string(), project.config.mc_versions.clone()));
    }

    if let Some(target) = version {
        ensure_configured_version(project, target)?;
        return Ok((format!(":{target}:jar"), vec![target.to_string()]));
    }

    if project.config.mc_active.is_empty() {
        return Err(AppError::user(
            "No active Minecraft version configured in gradle.properties (mc.active is empty).",
        ));
    }

    Ok((
        "jarActive".to_string(),
        vec![project.config.mc_active.clone()],
    ))
}

pub fn run_task(
    project: &Project,
    version: Option<&str>,
    loader: Option<Loader>,
) -> AppResult<String> {
    if let Some(target) = version {
        ensure_configured_version(project, target)?;
        if target != project.config.mc_active {
            return Err(AppError::user(format!(
                "Cannot run client for inactive version '{target}' (active is '{}'). Run `modwright mc switch {target}` first.",
                project.config.mc_active
            )));
        }
    }

    if project.config.mc_active.is_empty() {
        return Err(AppError::user(
            "No active Minecraft version configured in gradle.properties (mc.active is empty).",
        ));
    }

    match project.config.kind {
        ProjectKind::Universal => {
            if loader.is_some() {
                return Err(AppError::user(
                    "The --loader flag is only valid for multiloader projects.",
                ));
            }

            Ok(format!(":{}:runClient", project.config.mc_active))
        }
        ProjectKind::Multiloader => {
            let selected = match loader {
                Some(requested) => {
                    if !project.config.loaders.contains(&requested) {
                        return Err(AppError::user(format!(
                            "Loader '{}' is not enabled in this project ({}).",
                            requested.as_str(),
                            join_loaders(&project.config.loaders, ", ")
                        )));
                    }

                    requested
                }
                None => *project.config.loaders.first().ok_or_else(|| {
                    AppError::user(
                        "No loaders configured in gradle.properties (mod.loaders is empty).",
                    )
                })?,
            };
            Ok(format!(
                ":{}:{}:runClient",
                selected.as_str(),
                project.config.mc_active
            ))
        }
    }
}

pub fn jar_filename(config: &ModConfig, mc_version: &str) -> String {
    format!("{}-{}+{mc_version}.jar", config.mod_id, config.mod_version)
}

pub fn jar_entries(config: &ModConfig, versions: &[String]) -> Vec<(PathBuf, String)> {
    let mut entries = Vec::new();
    match config.kind {
        ProjectKind::Universal => {
            for version in versions {
                let filename = jar_filename(config, version);
                let rel_path = PathBuf::from("versions")
                    .join(version)
                    .join("build")
                    .join("libs")
                    .join(&filename);
                entries.push((rel_path, filename));
            }
        }
        ProjectKind::Multiloader => {
            for version in versions {
                for loader in &config.loaders {
                    let loader_name = loader.as_str();
                    let filename = format!(
                        "{}-{}+{version}-{loader_name}.jar",
                        config.mod_id, config.mod_version
                    );
                    let rel_path = PathBuf::from(loader_name)
                        .join("versions")
                        .join(version)
                        .join("build")
                        .join("libs")
                        .join(&filename);
                    entries.push((rel_path, filename));
                }
            }
        }
    }

    entries
}

pub fn collect_jars(
    root: &Path,
    config: &ModConfig,
    versions: &[String],
) -> AppResult<Vec<PathBuf>> {
    let entries = jar_entries(config, versions);
    let mut sources = Vec::with_capacity(entries.len());
    for (rel_path, filename) in entries {
        let source = root.join(rel_path);
        if !source.is_file() {
            return Err(AppError::env(format!(
                "Expected jar not found: '{}'.",
                source.display()
            )));
        }

        sources.push((source, filename));
    }

    let dist_dir = root.join("dist");
    fs::create_dir_all(&dist_dir).map_err(|source| AppError::io(&dist_dir, source))?;

    let mut collected = Vec::with_capacity(sources.len());
    for (source, filename) in sources {
        let dest = dist_dir.join(filename);
        fs::copy(&source, &dest).map_err(|err| AppError::io(&dest, err))?;
        collected.push(dest);
    }

    Ok(collected)
}

pub fn run_gradle(root: &Path, args: &[&str]) -> AppResult<()> {
    let gradlew = locate_gradlew(root)?;
    let mut attempts = 0u32;
    let status = loop {
        match Command::new(&gradlew).current_dir(root).args(args).status() {
            Ok(status) => break status,
            Err(err) if err.kind() == io::ErrorKind::ExecutableFileBusy && attempts < 10 => {
                attempts += 1;
                thread::sleep(Duration::from_millis(10 * u64::from(attempts)));
            }
            Err(err) => {
                return Err(AppError::env(format!(
                    "Failed to execute '{}': {err}",
                    gradlew.display()
                )));
            }
        }
    };
    if !status.success() {
        let code = status
            .code()
            .and_then(|value| u8::try_from(value).ok())
            .unwrap_or(1);
        return Err(AppError::subprocess(wrapper_filename(), code));
    }

    Ok(())
}

fn ensure_configured_version(project: &Project, target: &str) -> AppResult<()> {
    if project
        .config
        .mc_versions
        .iter()
        .any(|version| version == target)
    {
        Ok(())
    } else {
        Err(AppError::user(format!(
            "Minecraft version '{target}' is not in mc.versions ({}).",
            project.config.mc_versions.join(", ")
        )))
    }
}
