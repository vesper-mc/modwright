use std::path::Path;

use crate::cli::{BuildArgs, RunArgs};
use crate::error::AppResult;
use crate::fsops::display_rel_path;
use crate::gradle::{self, wrapper_filename};
use crate::project::Project;
use crate::ui::Ui;

pub fn run_build(args: &BuildArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let project = Project::load(dir)?;
    let (task, versions) = gradle::build_task(&project, args.all, args.version.as_deref())?;
    if dry_run {
        let mut lines = vec![format!("run {} {task}", wrapper_filename())];
        if args.collect {
            for (rel_path, filename) in gradle::jar_entries(&project.config, &versions) {
                let source = display_rel_path(&rel_path);
                lines.push(format!("copy {source} -> dist/{filename}"));
            }
        }

        ui.print_dry_run("Dry run — planned actions in", &project.root, &lines);
        return Ok(());
    }

    ui.verbose(&format!("running {} {task}", wrapper_filename()));
    gradle::run_gradle(&project.root, &[task.as_str()])?;
    if args.collect {
        let collected = gradle::collect_jars(&project.root, &project.config, &versions)?;
        for dest in collected {
            let name = dest
                .file_name()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_else(|| dest.display().to_string());
            ui.info(&format!("Collected dist/{name}"));
        }
    }

    Ok(())
}

pub fn run_client(args: &RunArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let project = Project::load(dir)?;
    let task = gradle::run_task(&project, args.version.as_deref(), args.loader)?;
    if dry_run {
        let lines = vec![format!("run {} {task}", wrapper_filename())];
        ui.print_dry_run("Dry run — planned actions in", &project.root, &lines);
        return Ok(());
    }

    ui.verbose(&format!("running {} {task}", wrapper_filename()));
    gradle::run_gradle(&project.root, &[task.as_str()])
}

pub fn run_clean(dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let project = Project::load(dir)?;
    if dry_run {
        let lines = vec![format!("run {} clean", wrapper_filename())];
        ui.print_dry_run("Dry run — planned actions in", &project.root, &lines);
        return Ok(());
    }

    ui.verbose(&format!("running {} clean", wrapper_filename()));
    gradle::run_gradle(&project.root, &["clean"])
}
