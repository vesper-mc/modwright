use std::fs;
use std::path::Path;

use assert_cmd::Command;
use assert_fs::TempDir;
use predicates::prelude::*;

fn scaffold_project(temp: &TempDir) -> std::path::PathBuf {
    Command::cargo_bin("modwright")
        .unwrap()
        .current_dir(temp.path())
        .args([
            "new",
            "Sample Mod",
            "--mc",
            "26.3,26.4",
            "--loaders",
            "fabric,neoforge",
            "--no-git",
            "-y",
        ])
        .assert()
        .success();
    temp.path().join("samplemod")
}

fn replace_in_file(path: &Path, from: &str, to: &str) {
    let content = fs::read_to_string(path).unwrap();
    assert!(
        content.contains(from),
        "missing '{from}' in {}",
        path.display()
    );
    fs::write(path, content.replace(from, to)).unwrap();
}

#[test]
fn upgrade_check_and_diff_report_changes_without_modifying_files() {
    let temp = TempDir::new().unwrap();
    let project_dir = scaffold_project(&temp);

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", project_dir.to_str().unwrap(), "upgrade", "--check"])
        .assert()
        .success()
        .stdout(predicate::str::contains("already up to date"));

    let build_file = project_dir.join("build.gradle.kts");
    let original = fs::read_to_string(&build_file).unwrap();
    let edited = format!("{original}\n// local tweak\n");
    fs::write(&build_file, &edited).unwrap();

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", project_dir.to_str().unwrap(), "upgrade", "--check"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("1 tool-owned file(s) differ"));

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", project_dir.to_str().unwrap(), "upgrade", "--diff"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--- a/build.gradle.kts"))
        .stdout(predicate::str::contains("-// local tweak"));

    assert_eq!(fs::read_to_string(&build_file).unwrap(), edited);
}

#[test]
fn upgrade_current_schema_requires_force_and_respects_dry_run() {
    let temp = TempDir::new().unwrap();
    let project_dir = scaffold_project(&temp);
    let build_file = project_dir.join("build.gradle.kts");
    let original = fs::read_to_string(&build_file).unwrap();
    let edited = format!("{original}\n// local tweak\n");
    fs::write(&build_file, &edited).unwrap();

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", project_dir.to_str().unwrap(), "upgrade"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("--force"));

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            project_dir.to_str().unwrap(),
            "--dry-run",
            "upgrade",
            "--force",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Dry run"));
    assert_eq!(fs::read_to_string(&build_file).unwrap(), edited);

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", project_dir.to_str().unwrap(), "upgrade", "--force"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Restored 1 tool-owned file(s)"));
    assert_eq!(fs::read_to_string(&build_file).unwrap(), original);
}

#[test]
fn upgrade_older_schema_protects_user_files_and_bumps_schema() {
    let temp = TempDir::new().unwrap();
    let project_dir = scaffold_project(&temp);
    let props_path = project_dir.join("gradle.properties");
    let settings_path = project_dir.join("settings.gradle.kts");
    let readme_path = project_dir.join("README.md");
    let fabric_meta_path = project_dir.join("src/main/resources/fabric.mod.json");

    replace_in_file(&props_path, "modwright.template=1", "modwright.template=0");
    let original_settings = fs::read_to_string(&settings_path).unwrap();
    let edited_settings = format!("{original_settings}\n// old template edit\n");
    fs::write(&settings_path, &edited_settings).unwrap();
    let readme_before = "custom readme\n";
    fs::write(&readme_path, readme_before).unwrap();
    let fabric_before = fs::read_to_string(&fabric_meta_path).unwrap();

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            project_dir.to_str().unwrap(),
            "--dry-run",
            "upgrade",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Dry run"))
        .stdout(predicate::str::contains("update gradle.properties"));
    assert!(
        fs::read_to_string(&props_path)
            .unwrap()
            .contains("modwright.template=0")
    );
    assert_eq!(fs::read_to_string(&settings_path).unwrap(), edited_settings);

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", project_dir.to_str().unwrap(), "upgrade"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("Confirmation required"));

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", project_dir.to_str().unwrap(), "upgrade", "--force"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Upgraded template schema v0 -> v1",
        ));

    assert_eq!(
        fs::read_to_string(&settings_path).unwrap(),
        original_settings
    );
    assert!(
        fs::read_to_string(&props_path)
            .unwrap()
            .contains("modwright.template=1")
    );
    assert_eq!(fs::read_to_string(&readme_path).unwrap(), readme_before);
    assert_eq!(
        fs::read_to_string(&fabric_meta_path).unwrap(),
        fabric_before
    );
}

#[test]
fn upgrade_rejects_newer_schema() {
    let temp = TempDir::new().unwrap();
    let project_dir = scaffold_project(&temp);
    replace_in_file(
        &project_dir.join("gradle.properties"),
        "modwright.template=1",
        "modwright.template=99",
    );

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", project_dir.to_str().unwrap(), "upgrade"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("newer than this CLI"));
}
