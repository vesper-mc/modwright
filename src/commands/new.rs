use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::cli::NewArgs;
use crate::data::{LoadersTable, MinecraftTable, compare_mc_versions, loader_support_warnings};
use crate::error::{AppError, AppResult};
use crate::names::{
    derive_author_slug, derive_class_name, derive_mod_id, validate_java_package, validate_mod_id,
    validate_semver,
};
use crate::project::{
    DEFAULT_FABRIC_LOOM_VERSION, DEFAULT_MIXIN_VERSION, DEFAULT_MODDEV_VERSION,
    DEFAULT_STONECUTTER_VERSION, DEFAULT_VANILLAGRADLE_VERSION, Loader, ModConfig, ModSide,
};
use crate::template::render_project;
use crate::ui::Ui;

pub fn run(args: NewArgs, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let mc_table = MinecraftTable::embedded()?;
    let loaders_table = LoadersTable::embedded()?;

    let mod_name = args.name.trim().to_string();
    if mod_name.is_empty() {
        return Err(AppError::user("Mod name cannot be empty."));
    }

    let default_id = derive_mod_id(&mod_name);
    let mod_id = match args.id {
        Some(id) => id,
        None => ui.prompt_text("Mod ID", &default_id)?,
    };
    validate_mod_id(&mod_id)?;

    let git_author = git_user_name().unwrap_or_else(|| "author".to_string());
    let mod_author = match args.author {
        Some(author) => author,
        None => ui.prompt_text("Author", &git_author)?,
    };

    let author_slug = derive_author_slug(&mod_author);
    let default_group = format!("com.{author_slug}.{mod_id}");
    let mod_group = match args.group {
        Some(group) => group,
        None => ui.prompt_text("Group ID", &default_group)?,
    };
    let mod_package = args.package.unwrap_or_else(|| mod_group.clone());
    validate_java_package(&mod_group)?;
    validate_java_package(&mod_package)?;
    validate_semver(&args.version)?;

    let default_desc = format!("A Minecraft mod: {mod_name}.");
    let mod_description = match args.description {
        Some(desc) => desc,
        None => ui.prompt_text("Description", &default_desc)?,
    };
    let mod_side = match args.side {
        Some(side) => side,
        None => ui.prompt_side(ModSide::Client)?,
    };

    let mc_versions = resolve_mc_versions(args.mc, args.allow_unknown_mc, &mc_table, ui)?;
    let loaders = dedup_loaders(args.loaders.unwrap_or_else(Loader::defaults))?;
    for warning in loader_support_warnings(&loaders, &mc_versions, &loaders_table) {
        ui.warn(&warning);
    }

    let latest_mc = mc_versions
        .last()
        .cloned()
        .ok_or_else(|| AppError::user("At least one Minecraft version is required."))?;
    let target_dir = args.path.unwrap_or_else(|| PathBuf::from(&mod_id));
    ensure_target_dir_empty(&target_dir)?;

    let mod_class = derive_class_name(&mod_name);
    let config = ModConfig {
        mod_id,
        mod_name,
        mod_class,
        mod_group,
        mod_package,
        mod_version: args.version,
        mod_author,
        mod_license: args.license,
        mod_description,
        mod_side,
        kind: args.kind,
        loaders,
        mc_versions,
        mc_active: latest_mc.clone(),
        mc_vcs: latest_mc,
        version_stonecutter: DEFAULT_STONECUTTER_VERSION.to_string(),
        version_vanillagradle: DEFAULT_VANILLAGRADLE_VERSION.to_string(),
        version_mixin: DEFAULT_MIXIN_VERSION.to_string(),
        version_fabric_loom: DEFAULT_FABRIC_LOOM_VERSION.to_string(),
        version_moddev: DEFAULT_MODDEV_VERSION.to_string(),
    };

    let plan = render_project(&config, &mc_table, current_utc_year())?;
    if dry_run {
        ui.print_dry_run("Dry run — planned files in", &target_dir, &plan.describe());
        return Ok(());
    }

    if ui.is_verbose() {
        for line in plan.describe() {
            ui.verbose(&line);
        }
    }

    plan.apply(&target_dir)?;
    if !args.no_git {
        init_git_repo(&target_dir, ui);
    }

    ui.info(&format!(
        "Created {} in {}",
        config.mod_name,
        target_dir.display()
    ));
    println!();
    println!("Next steps:");
    println!("  cd {}", target_dir.display());
    println!("  ./gradlew buildAll");
    Ok(())
}

fn resolve_mc_versions(
    requested: Option<Vec<String>>,
    allow_unknown: bool,
    mc_table: &MinecraftTable,
    ui: &Ui,
) -> AppResult<Vec<String>> {
    let mut versions = match requested {
        Some(list) if !list.is_empty() => list
            .into_iter()
            .map(|version| version.trim().to_string())
            .filter(|version| !version.is_empty())
            .collect::<Vec<_>>(),
        _ => mc_table.default_versions.clone(),
    };
    if versions.is_empty() {
        return Err(AppError::user(
            "At least one Minecraft version is required.",
        ));
    }

    versions.sort_by(|a, b| compare_mc_versions(a, b));
    versions.dedup();
    for version in &versions {
        if mc_table.get(version).is_none() {
            if allow_unknown {
                ui.warn(&format!(
                    "Minecraft version '{version}' is not in the embedded table; using fallback defaults."
                ));
            } else {
                return Err(AppError::user(format!(
                    "Unknown Minecraft version '{version}'. Pass --allow-unknown-mc to scaffold with fallback defaults."
                )));
            }
        }
    }

    Ok(versions)
}

fn dedup_loaders(loaders: Vec<Loader>) -> AppResult<Vec<Loader>> {
    if loaders.is_empty() {
        return Err(AppError::user("At least one loader must be selected."));
    }

    let mut deduped = Vec::new();
    for loader in loaders {
        if !deduped.contains(&loader) {
            deduped.push(loader);
        }
    }

    Ok(deduped)
}

fn ensure_target_dir_empty(dir: &Path) -> AppResult<()> {
    if !dir.exists() {
        return Ok(());
    }

    if !dir.is_dir() {
        return Err(AppError::user(format!(
            "Target path '{}' exists and is not a directory.",
            dir.display()
        )));
    }

    let mut entries = fs::read_dir(dir).map_err(|err| {
        AppError::user(format!(
            "Cannot read target directory '{}': {err}",
            dir.display()
        ))
    })?;
    if entries.next().is_some() {
        return Err(AppError::user(format!(
            "Target directory '{}' is not empty. Choose an empty directory or pass --path.",
            dir.display()
        )));
    }

    Ok(())
}

fn git_user_name() -> Option<String> {
    let output = Command::new("git")
        .args(["config", "user.name"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }

    let name = String::from_utf8(output.stdout).ok()?.trim().to_string();
    if name.is_empty() { None } else { Some(name) }
}

fn init_git_repo(dir: &Path, ui: &Ui) {
    let init = Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(dir)
        .output();
    if !matches!(init, Ok(ref output) if output.status.success()) {
        let fallback = Command::new("git").arg("init").current_dir(dir).output();
        if !matches!(fallback, Ok(ref output) if output.status.success()) {
            ui.warn("Could not initialize git repository (is git installed?).");
            return;
        }
    }

    let add = Command::new("git")
        .args(["add", "."])
        .current_dir(dir)
        .output();
    if !matches!(add, Ok(ref output) if output.status.success()) {
        ui.warn("Initialized git repository, but `git add .` failed.");
        return;
    }

    let commit = Command::new("git")
        .args(["commit", "-m", "Initial commit (scaffolded by modwright)"])
        .current_dir(dir)
        .output();
    if !matches!(commit, Ok(ref output) if output.status.success()) {
        ui.warn(
            "Initialized git repository, but initial commit failed (check git user.name/user.email).",
        );
    }
}

fn current_utc_year() -> u32 {
    let Ok(elapsed) = SystemTime::now().duration_since(UNIX_EPOCH) else {
        return 2026;
    };
    let days = (elapsed.as_secs() / 86_400) as i64;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let adjusted = year + i64::from(month <= 2);
    u32::try_from(adjusted).unwrap_or(2026)
}
