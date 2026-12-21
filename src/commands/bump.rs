use std::path::Path;
use std::process::Command;

use semver::Version;

use crate::cli::BumpArgs;
use crate::error::{AppError, AppResult};
use crate::fsops::FsPlan;
use crate::names::validate_semver;
use crate::project::Project;
use crate::ui::Ui;

pub fn run(args: &BumpArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let mut project = Project::load(dir)?;
    let current = validate_semver(&project.config.mod_version)?;
    let next = compute_next_version(&current, &args.target)?;
    project.props.set("mod.version", next.to_string());

    let mut plan = FsPlan::new();
    plan.update_text("gradle.properties", project.props.render());
    if dry_run {
        let mut lines = plan.describe();
        if args.tag {
            lines.push(format!("git tag v{next}"));
        }

        ui.print_dry_run("Dry run — planned changes in", &project.root, &lines);
        return Ok(());
    }

    if ui.is_verbose() {
        for line in plan.describe() {
            ui.verbose(&line);
        }
    }

    plan.apply(&project.root)?;
    if args.tag {
        let tag_name = format!("v{next}");
        let output = Command::new("git")
            .args(["tag", &tag_name])
            .current_dir(&project.root)
            .output()
            .map_err(|err| AppError::env(format!("Failed to run git: {err}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(AppError::user(format!(
                "Bumped version to {next}, but `git tag {tag_name}` failed: {stderr}"
            )));
        }
    }

    ui.info(&format!("Bumped version: {current} -> {next}"));
    Ok(())
}

pub fn compute_next_version(current: &Version, target: &str) -> AppResult<Version> {
    match target.trim() {
        "patch" => Ok(Version::new(
            current.major,
            current.minor,
            current.patch + 1,
        )),
        "minor" => Ok(Version::new(current.major, current.minor + 1, 0)),
        "major" => Ok(Version::new(current.major + 1, 0, 0)),
        explicit => validate_semver(explicit),
    }
}
