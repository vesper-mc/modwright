use std::fs;
use std::path::Path;

use crate::cli::{MixinAddArgs, MixinArgs, MixinCommand};
use crate::error::{AppError, AppResult};
use crate::fsops::FsPlan;
use crate::mixins_json::{MixinSide, add_mixin};
use crate::names::{normalize_mixin_name, package_to_path, validate_java_fqcn};
use crate::project::Project;
use crate::template::render_mixin_class;
use crate::ui::Ui;

pub fn run(args: MixinArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    match args.command {
        MixinCommand::Add(add_args) => add(&add_args, dir, dry_run, ui),
    }
}

fn add(args: &MixinAddArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let project = Project::load(dir)?;
    let mixin_name = normalize_mixin_name(&args.name)?;
    let target_fqcn = args.target.trim();
    let target_simple = validate_java_fqcn(target_fqcn)?;
    let side = resolve_side(args, &project);

    let pkg_path = package_to_path(&project.config.mod_package);
    let java_rel = format!("common/src/main/java/{pkg_path}/mixin/{mixin_name}.java");
    let json_rel = format!(
        "common/src/main/resources/{}.mixins.json",
        project.config.mod_id
    );
    if project.root.join(&java_rel).exists() {
        return Err(AppError::user(format!(
            "Mixin class already exists: '{java_rel}'."
        )));
    }

    let json_path = project.root.join(&json_rel);
    let json_content = fs::read_to_string(&json_path).map_err(|err| {
        AppError::user(format!("Failed to read '{}': {err}", json_path.display()))
    })?;
    let updated_json = add_mixin(&json_content, &mixin_name, side)?;
    let rendered_java =
        render_mixin_class(&project.config, &mixin_name, target_fqcn, target_simple)?;

    let mut plan = FsPlan::new();
    plan.add_text(java_rel, rendered_java, false);
    plan.update_text(json_rel, updated_json);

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
        "Added mixin {mixin_name} targeting {target_fqcn} ({})",
        side.as_json_key()
    ));
    Ok(())
}

fn resolve_side(args: &MixinAddArgs, project: &Project) -> MixinSide {
    if args.client {
        MixinSide::Client
    } else if args.server {
        MixinSide::Server
    } else if args.common {
        MixinSide::Common
    } else {
        MixinSide::from_mod_side(project.config.mod_side)
    }
}
