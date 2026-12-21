use std::path::Path;

use crate::cli::{LoaderAddArgs, LoaderArgs, LoaderCommand, LoaderRemoveArgs};
use crate::data::{LoadersTable, MinecraftTable, SupportStatus, loader_support_warnings};
use crate::error::{AppError, AppResult};
use crate::fsops::FsPlan;
use crate::project::{Loader, Project, ProjectKind, join_loaders};
use crate::template::kinds::loader_metadata_file;
use crate::template::{render_loader_metadata, render_loader_subproject};
use crate::ui::Ui;

pub fn run(args: LoaderArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    match args.command {
        LoaderCommand::Add(add_args) => add(add_args, dir, dry_run, ui),
        LoaderCommand::Remove(remove_args) => remove(remove_args, dir, dry_run, ui),
        LoaderCommand::List => list(dir),
    }
}

fn add(args: LoaderAddArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let mut project = Project::load(dir)?;
    let mc_table = MinecraftTable::embedded()?;
    let loaders_table = LoadersTable::embedded()?;

    let mut to_add = Vec::new();
    for loader in args.loaders {
        if project.config.loaders.contains(&loader) {
            return Err(AppError::user(format!(
                "Loader '{}' is already enabled in this project.",
                loader.as_str()
            )));
        }

        if !to_add.contains(&loader) {
            to_add.push(loader);
        }
    }

    for warning in loader_support_warnings(&to_add, &project.config.mc_versions, &loaders_table) {
        ui.warn(&warning);
    }

    project.config.loaders.extend(to_add.iter().copied());
    project
        .props
        .set("mod.loaders", join_loaders(&project.config.loaders, ","));

    let mut plan = FsPlan::new();
    plan.update_text("gradle.properties", project.props.render());
    for loader in &to_add {
        match project.config.kind {
            ProjectKind::Universal => {
                let (dest, content) = render_loader_metadata(&project.config, *loader, &mc_table)?;
                plan.add_text(dest, content, false);
            }
            ProjectKind::Multiloader => {
                render_loader_subproject(&project.config, *loader, &mc_table, &mut plan)?;
            }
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

    if ui.is_verbose() {
        for line in plan.describe() {
            ui.verbose(&line);
        }
    }

    plan.apply(&project.root)?;
    ui.info(&format!("Added loader(s): {}", join_loaders(&to_add, ", ")));
    Ok(())
}

fn remove(args: LoaderRemoveArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let mut project = Project::load(dir)?;

    let mut to_remove = Vec::new();
    for loader in args.loaders {
        if !project.config.loaders.contains(&loader) {
            return Err(AppError::user(format!(
                "Loader '{}' is not enabled in this project.",
                loader.as_str()
            )));
        }

        if !to_remove.contains(&loader) {
            to_remove.push(loader);
        }
    }

    let remaining: Vec<Loader> = project
        .config
        .loaders
        .iter()
        .copied()
        .filter(|loader| !to_remove.contains(loader))
        .collect();
    if remaining.is_empty() && !args.force {
        return Err(AppError::user(
            "Cannot remove the last remaining loader without --force.",
        ));
    }

    project
        .props
        .set("mod.loaders", join_loaders(&remaining, ","));

    let mut plan = FsPlan::new();
    plan.update_text("gradle.properties", project.props.render());
    for loader in &to_remove {
        match project.config.kind {
            ProjectKind::Universal => {
                let dest = loader_metadata_file(ProjectKind::Universal, *loader).dest;
                if project.root.join(dest).exists() {
                    plan.delete_file(dest);
                }
            }
            ProjectKind::Multiloader => {
                let dir_name = loader.as_str();
                if project.root.join(dir_name).exists() {
                    plan.delete_dir(dir_name);
                }
            }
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

    let names = join_loaders(&to_remove, ", ");
    if !args.force {
        let prompt = match project.config.kind {
            ProjectKind::Universal => {
                format!("Remove loader(s) {names} and delete their metadata files?")
            }
            ProjectKind::Multiloader => {
                format!("Remove loader(s) {names} and delete their subproject directories?")
            }
        };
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
    ui.info(&format!("Removed loader(s): {names}"));
    Ok(())
}

fn list(dir: Option<&Path>) -> AppResult<()> {
    let project = Project::load(dir)?;
    let loaders_table = LoadersTable::embedded()?;
    let active_mc = &project.config.mc_active;
    for &loader in Loader::ALL {
        let enabled = project.config.loaders.contains(&loader);
        let mark = if enabled { "[x]" } else { "[ ]" };
        let meta = loader_metadata_file(project.config.kind, loader).dest;
        let info = loaders_table.get(loader);
        let display = info.map_or_else(|| loader.as_str(), |item| item.display_name.as_str());
        let support_label = info
            .and_then(|item| item.support.get(active_mc))
            .map_or_else(
                || format!("unknown on {active_mc}"),
                |support| match support.status {
                    SupportStatus::Supported => format!("supported on {active_mc}"),
                    SupportStatus::Experimental => format!("experimental on {active_mc}"),
                    SupportStatus::Unsupported => format!("unsupported on {active_mc}"),
                },
            );
        let missing_tag = if enabled && !project.root.join(meta).is_file() {
            " [missing]"
        } else {
            ""
        };
        println!("{mark} {display:<10} {meta}{missing_tag}  ({support_label})");
    }

    Ok(())
}
