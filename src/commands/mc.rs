use std::fs;
use std::path::Path;

use crate::cli::{McAddArgs, McArgs, McCommand, McRemoveArgs, McSwitchArgs};
use crate::data::{LoadersTable, MinecraftTable, compare_mc_versions, loader_support_warnings};
use crate::error::{AppError, AppResult};
use crate::fsops::FsPlan;
use crate::project::{Project, ProjectKind, replace_stonecutter_active};
use crate::props::PropsFile;
use crate::template::render_version_props;
use crate::ui::Ui;

pub fn run(args: McArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    match args.command {
        McCommand::Add(add_args) => add(add_args, dir, dry_run, ui),
        McCommand::Remove(remove_args) => remove(remove_args, dir, dry_run, ui),
        McCommand::List => list(dir),
        McCommand::Switch(switch_args) => switch(&switch_args, dir, dry_run, ui),
    }
}

fn add(args: McAddArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let mut project = Project::load(dir)?;
    let mc_table = MinecraftTable::embedded()?;
    let loaders_table = LoadersTable::embedded()?;

    let mut to_add = Vec::new();
    for raw in args.versions {
        let version = raw.trim().to_string();
        if version.is_empty() {
            return Err(AppError::user("Minecraft version cannot be empty."));
        }

        if project
            .config
            .mc_versions
            .iter()
            .any(|existing| existing == &version)
        {
            return Err(AppError::user(format!(
                "Minecraft version '{version}' is already configured."
            )));
        }

        if !to_add.iter().any(|existing| existing == &version) {
            to_add.push(version);
        }
    }

    let mut version_infos = Vec::with_capacity(to_add.len());
    for version in &to_add {
        let info = match mc_table.get(version) {
            Some(info) => info.clone(),
            None if args.allow_unknown_mc => {
                ui.warn(&format!(
                    "Minecraft version '{version}' is not in the embedded table; using fallback defaults."
                ));
                mc_table.fallback_for(version)
            }
            None => {
                return Err(AppError::user(format!(
                    "Unknown Minecraft version '{version}'. Pass --allow-unknown-mc to add it with fallback defaults."
                )));
            }
        };
        version_infos.push((version.as_str(), info));
    }

    for warning in loader_support_warnings(&project.config.loaders, &to_add, &loaders_table) {
        ui.warn(&warning);
    }

    let mut merged = project.config.mc_versions.clone();
    merged.extend(to_add.iter().cloned());
    merged.sort_by(|a, b| compare_mc_versions(a, b));
    merged.dedup();
    project.props.set("mc.versions", merged.join(","));

    let mut plan = FsPlan::new();
    plan.update_text("gradle.properties", project.props.render());
    for (version, info) in &version_infos {
        let rendered = render_version_props(info, project.config.kind)?;
        plan.add_text(
            format!("versions/{version}/gradle.properties"),
            rendered,
            false,
        );
    }

    if dry_run {
        ui.print_dry_run(
            "Dry run — planned changes in",
            &project.root,
            &plan.describe(),
        );
        return Ok(());
    }

    if ui.is_verbose() {
        for line in plan.describe() {
            ui.verbose(&line);
        }
    }

    plan.apply(&project.root)?;
    ui.info(&format!(
        "Added Minecraft version(s): {}",
        to_add.join(", ")
    ));
    Ok(())
}

fn remove(args: McRemoveArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let mut project = Project::load(dir)?;

    let mut to_remove = Vec::new();
    for raw in args.versions {
        let version = raw.trim().to_string();
        if version.is_empty() {
            return Err(AppError::user("Minecraft version cannot be empty."));
        }

        if !project
            .config
            .mc_versions
            .iter()
            .any(|existing| existing == &version)
        {
            return Err(AppError::user(format!(
                "Minecraft version '{version}' is not configured in this project."
            )));
        }

        if !to_remove.iter().any(|existing| existing == &version) {
            to_remove.push(version);
        }
    }

    let remaining: Vec<&str> = project
        .config
        .mc_versions
        .iter()
        .filter(|version| !to_remove.contains(version))
        .map(String::as_str)
        .collect();
    if remaining.is_empty() && !args.force {
        return Err(AppError::user(
            "Cannot remove the last remaining Minecraft version without --force.",
        ));
    }

    let removing_active = to_remove
        .iter()
        .any(|version| version == &project.config.mc_active);
    if removing_active && !args.force {
        return Err(AppError::user(format!(
            "Cannot remove the active Minecraft version '{}' without --force. Switch first with `modwright mc switch <ver>`.",
            project.config.mc_active
        )));
    }

    let mut plan = FsPlan::new();
    project.props.set("mc.versions", remaining.join(","));

    if removing_active {
        if let Some(&new_active) = remaining.last() {
            project.props.set("mc.active", new_active);
            let sc_path = project.root.join("stonecutter.gradle.kts");
            let sc_content = fs::read_to_string(&sc_path).map_err(|err| {
                AppError::user(format!("Failed to read '{}': {err}", sc_path.display()))
            })?;
            let updated_sc = replace_stonecutter_active(&sc_content, new_active)?;
            plan.update_text("stonecutter.gradle.kts", updated_sc);
        } else {
            project.props.set("mc.active", "");
        }
    }

    let removing_vcs = to_remove
        .iter()
        .any(|version| version == &project.config.mc_vcs);
    if removing_vcs {
        project
            .props
            .set("mc.vcs", remaining.last().copied().unwrap_or_default());
    }

    plan.update_text("gradle.properties", project.props.render());
    for version in &to_remove {
        if project.root.join("versions").join(version).exists() {
            plan.delete_dir(format!("versions/{version}"));
        }
    }

    if dry_run {
        ui.print_dry_run(
            "Dry run — planned changes in",
            &project.root,
            &plan.describe(),
        );
        return Ok(());
    }

    if !args.force {
        let prompt = format!(
            "Remove Minecraft version(s) {} and delete their versions/ directories?",
            to_remove.join(", ")
        );
        if !ui.confirm(&prompt, false)? {
            println!("Aborted.");
            return Ok(());
        }
    }

    if ui.is_verbose() {
        for line in plan.describe() {
            ui.verbose(&line);
        }
    }

    plan.apply(&project.root)?;
    ui.info(&format!(
        "Removed Minecraft version(s): {}",
        to_remove.join(", ")
    ));
    Ok(())
}

fn list(dir: Option<&Path>) -> AppResult<()> {
    let project = Project::load(dir)?;
    let mc_table = MinecraftTable::embedded()?;
    for version in &project.config.mc_versions {
        let is_active = version == &project.config.mc_active;
        let is_vcs = version == &project.config.mc_vcs;
        let marker = if is_active { "*" } else { " " };
        let mut tags = Vec::new();
        if is_active {
            tags.push("active");
        }

        if is_vcs {
            tags.push("vcs");
        }

        if tags.is_empty() {
            println!("{marker} {version}");
        } else {
            println!("{marker} {version} ({})", tags.join(", "));
        }

        let ver_props_path = project
            .root
            .join("versions")
            .join(version)
            .join("gradle.properties");
        if !ver_props_path.is_file() {
            println!("    (missing versions/{version}/gradle.properties)");
            continue;
        }

        let Ok(content) = fs::read_to_string(&ver_props_path) else {
            println!("    (unreadable versions/{version}/gradle.properties)");
            continue;
        };
        let props = PropsFile::parse(&content);
        if let Some(info) = mc_table.get(version) {
            let java = info.java.to_string();
            let defaults = [
                ("mc.next", info.next.as_str()),
                ("mc.java", java.as_str()),
                ("mc.mixin_compat", info.mixin_compat.as_str()),
                ("loader.fabric.min", info.fabric_loader_min.as_str()),
                ("loader.quilt.min", info.quilt_loader_min.as_str()),
            ];
            for (key, expected) in defaults {
                if let Some(actual) = props.get(key)
                    && actual != expected
                {
                    println!("    override: {key}={actual} (default {expected})");
                }
            }

            if project.config.kind == ProjectKind::Multiloader
                && let Some(actual) = props.get("loader.neoforge.version")
                && actual != info.neoforge
            {
                println!(
                    "    override: loader.neoforge.version={actual} (default {})",
                    info.neoforge
                );
            }
        }
    }

    Ok(())
}

fn switch(args: &McSwitchArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let mut project = Project::load(dir)?;
    let target = args.version.trim();
    if !project
        .config
        .mc_versions
        .iter()
        .any(|version| version == target)
    {
        return Err(AppError::user(format!(
            "Minecraft version '{target}' is not in mc.versions ({}). Add it first with `modwright mc add {target}`.",
            project.config.mc_versions.join(", ")
        )));
    }

    let sc_path = project.root.join("stonecutter.gradle.kts");
    let sc_content = fs::read_to_string(&sc_path)
        .map_err(|err| AppError::user(format!("Failed to read '{}': {err}", sc_path.display())))?;
    let updated_sc = replace_stonecutter_active(&sc_content, target)?;
    project.props.set("mc.active", target);

    let mut plan = FsPlan::new();
    plan.update_text("stonecutter.gradle.kts", updated_sc);
    plan.update_text("gradle.properties", project.props.render());
    if dry_run {
        ui.print_dry_run(
            "Dry run — planned changes in",
            &project.root,
            &plan.describe(),
        );
        return Ok(());
    }

    if ui.is_verbose() {
        for line in plan.describe() {
            ui.verbose(&line);
        }
    }

    plan.apply(&project.root)?;
    ui.info(&format!("Switched active Minecraft version to {target}"));
    Ok(())
}
