use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::cli::UpgradeArgs;
use crate::data::MinecraftTable;
use crate::diff::unified_diff;
use crate::error::{AppError, AppResult};
use crate::fsops::{FsPlan, display_rel_path};
use crate::project::{Project, TEMPLATE_SCHEMA_VERSION};
use crate::props::PropsFile;
use crate::template::owned::{OwnedContent, render_owned_files};
use crate::ui::Ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileChangeKind {
    Create,
    Update,
    BinaryUpdate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFileChange {
    pub path: PathBuf,
    pub kind: FileChangeKind,
    pub locally_modified: bool,
    pub diff: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpgradePlan {
    pub current_schema: u32,
    pub target_schema: u32,
    pub changes: Vec<PlannedFileChange>,
    pub fs_plan: FsPlan,
}

impl UpgradePlan {
    pub fn is_noop(&self) -> bool {
        self.current_schema == self.target_schema && self.changes.is_empty()
    }

    pub fn has_modified_files(&self) -> bool {
        self.changes.iter().any(|change| change.locally_modified)
    }

    pub fn modified_paths(&self) -> Vec<String> {
        self.changes
            .iter()
            .filter(|change| change.locally_modified)
            .map(|change| display_rel_path(&change.path))
            .collect()
    }
}

pub fn plan_upgrade(
    current_schema: u32,
    target_schema: u32,
    props: &PropsFile,
    existing: &BTreeMap<PathBuf, Vec<u8>>,
    baseline: Option<&BTreeMap<PathBuf, OwnedContent>>,
    target: &BTreeMap<PathBuf, OwnedContent>,
) -> AppResult<UpgradePlan> {
    if current_schema > target_schema {
        return Err(AppError::user(format!(
            "Project template schema v{current_schema} is newer than this CLI (v{target_schema}). Upgrade your `modwright` CLI."
        )));
    }

    let mut changes = Vec::new();
    let mut fs_plan = FsPlan::new();

    for (rel_path, target_content) in target {
        let display_path = display_rel_path(rel_path);
        match existing.get(rel_path) {
            None => {
                let diff = target_content
                    .as_text()
                    .and_then(|text| unified_diff(&display_path, "", text, 3));
                add_target_to_plan(&mut fs_plan, rel_path, target_content);
                changes.push(PlannedFileChange {
                    path: rel_path.clone(),
                    kind: FileChangeKind::Create,
                    locally_modified: false,
                    diff,
                });
            }
            Some(disk_bytes) => {
                if matches_content(disk_bytes, target_content) {
                    continue;
                }

                let locally_modified = baseline
                    .and_then(|files| files.get(rel_path))
                    .is_none_or(|base_content| !matches_content(disk_bytes, base_content));
                let (kind, diff) = match target_content {
                    OwnedContent::Text { content, .. } => {
                        let disk_text = String::from_utf8_lossy(disk_bytes);
                        let diff = unified_diff(&display_path, &disk_text, content, 3);
                        (FileChangeKind::Update, diff)
                    }
                    OwnedContent::Binary { .. } => (FileChangeKind::BinaryUpdate, None),
                };
                add_target_to_plan(&mut fs_plan, rel_path, target_content);
                changes.push(PlannedFileChange {
                    path: rel_path.clone(),
                    kind,
                    locally_modified,
                    diff,
                });
            }
        }
    }

    if current_schema < target_schema {
        let mut updated_props = props.clone();
        updated_props.set("modwright.template", target_schema.to_string());
        fs_plan.update_text("gradle.properties", updated_props.render());
    }

    Ok(UpgradePlan {
        current_schema,
        target_schema,
        changes,
        fs_plan,
    })
}

pub fn run(args: &UpgradeArgs, dir: Option<&Path>, dry_run: bool, ui: &Ui) -> AppResult<()> {
    let project = Project::load(dir)?;
    let mc_table = MinecraftTable::embedded()?;
    if project.template_schema > TEMPLATE_SCHEMA_VERSION {
        return Err(AppError::user(format!(
            "Project template schema v{} is newer than this CLI (v{TEMPLATE_SCHEMA_VERSION}). Upgrade your `modwright` CLI.",
            project.template_schema
        )));
    }

    let target = render_owned_files(&project.config, &mc_table, TEMPLATE_SCHEMA_VERSION)?;
    let baseline = render_owned_files(&project.config, &mc_table, project.template_schema).ok();
    let existing = read_existing_files(&project.root, &target)?;
    let upgrade_plan = plan_upgrade(
        project.template_schema,
        TEMPLATE_SCHEMA_VERSION,
        &project.props,
        &existing,
        baseline.as_ref(),
        &target,
    )?;

    if args.diff {
        if upgrade_plan.is_noop() {
            ui.info(&format!(
                "Project is already up to date (template schema v{}).",
                upgrade_plan.target_schema
            ));
        } else {
            print_changes(ui, &upgrade_plan.changes);
        }

        if !args.check {
            return Ok(());
        }
    }

    if args.check {
        if upgrade_plan.is_noop() {
            ui.info(&format!(
                "Project is already up to date (template schema v{}).",
                upgrade_plan.target_schema
            ));
            return Ok(());
        }

        return Err(AppError::user(format_check_message(&upgrade_plan)));
    }

    if upgrade_plan.is_noop() {
        ui.info(&format!(
            "Project is already up to date (template schema v{}).",
            upgrade_plan.target_schema
        ));
        return Ok(());
    }

    print_changes(ui, &upgrade_plan.changes);
    if dry_run {
        ui.print_dry_run(
            "Dry run — planned changes in",
            &project.root,
            &upgrade_plan.fs_plan.describe(),
        );
        return Ok(());
    }

    if upgrade_plan.current_schema == upgrade_plan.target_schema && !args.force {
        return Err(AppError::user(format!(
            "Template schema is already v{}, but {} tool-owned file(s) differ. Run `modwright upgrade --force` to overwrite them.",
            upgrade_plan.current_schema,
            upgrade_plan.changes.len()
        )));
    }

    if upgrade_plan.has_modified_files() && !args.force {
        let modified = upgrade_plan.modified_paths().join(", ");
        ui.warn(&format!("Locally modified tool-owned file(s): {modified}"));
        let confirmed = ui.confirm("Overwrite locally modified tool-owned files?", false)?;
        if !confirmed {
            return Err(AppError::user("Upgrade cancelled."));
        }
    }

    if ui.is_verbose() {
        for line in upgrade_plan.fs_plan.describe() {
            ui.verbose(&line);
        }
    }

    upgrade_plan.fs_plan.apply(&project.root)?;
    ui.info(&format_applied_message(&upgrade_plan));
    Ok(())
}

fn read_existing_files(
    root: &Path,
    target: &BTreeMap<PathBuf, OwnedContent>,
) -> AppResult<BTreeMap<PathBuf, Vec<u8>>> {
    let mut existing = BTreeMap::new();
    for rel_path in target.keys() {
        let full_path = root.join(rel_path);
        match fs::read(&full_path) {
            Ok(bytes) => {
                existing.insert(rel_path.clone(), bytes);
            }
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(source) => return Err(AppError::io(&full_path, source)),
        }
    }

    Ok(existing)
}

fn matches_content(disk_bytes: &[u8], expected: &OwnedContent) -> bool {
    match expected {
        OwnedContent::Text { content, .. } => {
            let Ok(disk_text) = std::str::from_utf8(disk_bytes) else {
                return false;
            };
            disk_text.replace("\r\n", "\n") == content.replace("\r\n", "\n")
        }
        OwnedContent::Binary { bytes, .. } => disk_bytes == bytes.as_slice(),
    }
}

fn add_target_to_plan(fs_plan: &mut FsPlan, rel_path: &Path, content: &OwnedContent) {
    match content {
        OwnedContent::Text {
            content,
            executable,
        } => {
            fs_plan.add_text(rel_path, content.clone(), *executable);
        }
        OwnedContent::Binary { bytes, executable } => {
            fs_plan.add_binary(rel_path, bytes.clone(), *executable);
        }
    }
}

fn print_changes(ui: &Ui, changes: &[PlannedFileChange]) {
    for change in changes {
        let path = display_rel_path(&change.path);
        match (&change.kind, &change.diff) {
            (_, Some(diff)) => ui.print_diff(diff),
            (FileChangeKind::Create, None) => println!("binary file missing: {path}"),
            (FileChangeKind::BinaryUpdate, None) => println!("binary file changed: {path}"),
            (FileChangeKind::Update, None) => println!("file changed: {path}"),
        }
    }
}

fn format_check_message(plan: &UpgradePlan) -> String {
    if plan.current_schema < plan.target_schema {
        format!(
            "Upgrade available: template schema v{} -> v{} ({} tool-owned file(s) changed).",
            plan.current_schema,
            plan.target_schema,
            plan.changes.len()
        )
    } else {
        format!(
            "Template schema is v{}, but {} tool-owned file(s) differ.",
            plan.current_schema,
            plan.changes.len()
        )
    }
}

fn format_applied_message(plan: &UpgradePlan) -> String {
    if plan.current_schema < plan.target_schema {
        format!(
            "Upgraded template schema v{} -> v{} ({} tool-owned file(s) updated).",
            plan.current_schema,
            plan.target_schema,
            plan.changes.len()
        )
    } else {
        format!(
            "Restored {} tool-owned file(s) to template schema v{}.",
            plan.changes.len(),
            plan.target_schema
        )
    }
}
