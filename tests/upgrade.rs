use std::collections::BTreeMap;
use std::path::PathBuf;

use modwright::commands::upgrade::{FileChangeKind, plan_upgrade};
use modwright::props::PropsFile;
use modwright::template::owned::OwnedContent;

fn text_content(value: &str) -> OwnedContent {
    OwnedContent::Text {
        content: value.to_string(),
        executable: false,
    }
}

#[test]
fn schema_upgrade_without_local_edits_bumps_template_and_reports_clean() {
    let props = PropsFile::parse("# header\nmodwright.template=1\nmod.version=0.1.0\n");
    let build_path = PathBuf::from("build.gradle.kts");
    let mut baseline = BTreeMap::new();
    baseline.insert(build_path.clone(), text_content("line1\nold\nline3\n"));
    let mut target = BTreeMap::new();
    target.insert(build_path.clone(), text_content("line1\nnew\nline3\n"));
    let mut existing = BTreeMap::new();
    existing.insert(build_path, b"line1\nold\nline3\n".to_vec());

    let plan = plan_upgrade(1, 2, &props, &existing, Some(&baseline), &target).unwrap();
    assert!(!plan.is_noop());
    assert!(!plan.has_modified_files());
    assert_eq!(plan.changes.len(), 1);
    assert_eq!(plan.changes[0].kind, FileChangeKind::Update);
    assert!(
        plan.changes[0]
            .diff
            .as_deref()
            .unwrap()
            .contains("-old\n+new\n")
    );
    assert_eq!(
        plan.fs_plan.text_content("gradle.properties").unwrap(),
        "# header\nmodwright.template=2\nmod.version=0.1.0\n"
    );
}

#[test]
fn schema_upgrade_detects_locally_modified_file_only() {
    let props = PropsFile::parse("modwright.template=1\n");
    let clean_path = PathBuf::from("settings.gradle.kts");
    let dirty_path = PathBuf::from("build.gradle.kts");
    let mut baseline = BTreeMap::new();
    baseline.insert(clean_path.clone(), text_content("base-settings\n"));
    baseline.insert(dirty_path.clone(), text_content("base-build\n"));
    let mut target = BTreeMap::new();
    target.insert(clean_path.clone(), text_content("v2-settings\n"));
    target.insert(dirty_path.clone(), text_content("v2-build\n"));
    let mut existing = BTreeMap::new();
    existing.insert(clean_path, b"base-settings\n".to_vec());
    existing.insert(dirty_path, b"user-edited-build\n".to_vec());

    let plan = plan_upgrade(1, 2, &props, &existing, Some(&baseline), &target).unwrap();
    assert!(plan.has_modified_files());
    assert_eq!(plan.modified_paths(), vec!["build.gradle.kts"]);
}

#[test]
fn missing_owned_file_is_planned_as_create() {
    let props = PropsFile::parse("modwright.template=1\n");
    let path = PathBuf::from("settings.gradle.kts");
    let mut target = BTreeMap::new();
    target.insert(path, text_content("plugins {}\n"));
    let existing = BTreeMap::new();

    let plan = plan_upgrade(1, 1, &props, &existing, Some(&target), &target).unwrap();
    assert!(!plan.is_noop());
    assert!(!plan.has_modified_files());
    assert_eq!(plan.changes.len(), 1);
    assert_eq!(plan.changes[0].kind, FileChangeKind::Create);
    assert!(
        plan.changes[0]
            .diff
            .as_deref()
            .unwrap()
            .contains("+plugins {}")
    );
}

#[test]
fn newer_project_schema_returns_user_error() {
    let props = PropsFile::parse("modwright.template=2\n");
    let existing = BTreeMap::new();
    let target = BTreeMap::new();
    let err = plan_upgrade(2, 1, &props, &existing, None, &target).unwrap_err();
    assert_eq!(err.exit_code(), 1);
    assert!(err.to_string().contains("newer than this CLI"));
}

#[test]
fn clean_current_schema_is_noop() {
    let props = PropsFile::parse("modwright.template=1\n");
    let path = PathBuf::from("settings.gradle.kts");
    let mut target = BTreeMap::new();
    target.insert(path.clone(), text_content("plugins {}\n"));
    let mut existing = BTreeMap::new();
    existing.insert(path, b"plugins {}\n".to_vec());

    let plan = plan_upgrade(1, 1, &props, &existing, Some(&target), &target).unwrap();
    assert!(plan.is_noop());
    assert!(plan.fs_plan.paths().is_empty());
}
