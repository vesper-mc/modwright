use std::fs;
use std::process::Command as StdCommand;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

fn modwright() -> Command {
    Command::cargo_bin("modwright").unwrap()
}

fn scaffold_sample(tmp: &assert_fs::TempDir) -> assert_fs::fixture::ChildPath {
    modwright()
        .current_dir(tmp.path())
        .args([
            "new",
            "Sample Mod",
            "--mc",
            "26.3,26.4",
            "--author",
            "tester",
            "-y",
            "--no-git",
        ])
        .assert()
        .success();
    tmp.child("samplemod")
}

#[test]
fn phase2_full_maintenance_workflow() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let proj = scaffold_sample(&tmp);

    modwright()
        .current_dir(proj.path())
        .args(["mc", "add", "26.4.1"])
        .assert()
        .success();
    proj.child("versions/26.4.1/gradle.properties")
        .assert(predicate::path::is_file());
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mc.versions=26.3,26.4,26.4.1"));

    modwright()
        .current_dir(proj.path())
        .args(["mc", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("* 26.4 (active, vcs)"))
        .stdout(predicate::str::contains("  26.4.1"));

    modwright()
        .current_dir(proj.path())
        .args(["mc", "switch", "26.4.1"])
        .assert()
        .success();
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mc.active=26.4.1"));
    let sc = fs::read_to_string(proj.child("stonecutter.gradle.kts").path()).unwrap();
    assert!(sc.contains(r#"stonecutter active "26.4.1""#));

    modwright()
        .current_dir(proj.path())
        .args(["mc", "remove", "26.3", "-y"])
        .assert()
        .success();
    proj.child("versions/26.3")
        .assert(predicate::path::missing());
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mc.versions=26.4,26.4.1"));

    modwright()
        .current_dir(proj.path())
        .args(["loader", "add", "quilt"])
        .assert()
        .success();
    proj.child("src/main/resources/quilt.mod.json")
        .assert(predicate::path::is_file());
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mod.loaders=fabric,neoforge,quilt"));

    modwright()
        .current_dir(proj.path())
        .args(["loader", "remove", "neoforge", "-y"])
        .assert()
        .success();
    proj.child("src/main/resources/META-INF/neoforge.mods.toml")
        .assert(predicate::path::missing());
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mod.loaders=fabric,quilt"));

    modwright()
        .current_dir(proj.path())
        .args(["loader", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("[x] Fabric"))
        .stdout(predicate::str::contains("[x] Quilt"))
        .stdout(predicate::str::contains("[ ] NeoForge"));

    modwright()
        .current_dir(proj.path())
        .args(["bump", "minor"])
        .assert()
        .success();
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mod.version=0.2.0"));

    modwright()
        .current_dir(proj.path())
        .args(["bump", "2.0.0"])
        .assert()
        .success();
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mod.version=2.0.0"));
}

#[test]
fn dry_run_leaves_project_untouched() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let proj = scaffold_sample(&tmp);
    let orig_props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    let orig_sc = fs::read_to_string(proj.child("stonecutter.gradle.kts").path()).unwrap();

    for args in [
        vec!["--dry-run", "mc", "add", "26.4.1"],
        vec!["--dry-run", "mc", "remove", "26.3", "-y"],
        vec!["--dry-run", "mc", "switch", "26.3"],
        vec!["--dry-run", "bump", "major"],
        vec!["--dry-run", "loader", "add", "quilt"],
        vec!["--dry-run", "loader", "remove", "neoforge", "-y"],
    ] {
        modwright()
            .current_dir(proj.path())
            .args(&args)
            .assert()
            .success()
            .stdout(predicate::str::contains("Dry run"));
    }

    assert_eq!(
        fs::read_to_string(proj.child("gradle.properties").path()).unwrap(),
        orig_props
    );
    assert_eq!(
        fs::read_to_string(proj.child("stonecutter.gradle.kts").path()).unwrap(),
        orig_sc
    );
    proj.child("versions/26.4.1")
        .assert(predicate::path::missing());
    proj.child("versions/26.3")
        .assert(predicate::path::is_dir());
    proj.child("src/main/resources/quilt.mod.json")
        .assert(predicate::path::missing());
    proj.child("src/main/resources/META-INF/neoforge.mods.toml")
        .assert(predicate::path::is_file());
}

#[test]
fn safety_guards_for_mc_and_loader() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let proj = scaffold_sample(&tmp);

    modwright()
        .current_dir(proj.path())
        .args(["mc", "add", "26.4"])
        .assert()
        .failure()
        .code(1);

    modwright()
        .current_dir(proj.path())
        .args(["mc", "add", "99.9"])
        .assert()
        .failure()
        .code(1);

    modwright()
        .current_dir(proj.path())
        .args(["mc", "add", "99.9", "--allow-unknown-mc"])
        .assert()
        .success();

    modwright()
        .current_dir(proj.path())
        .args(["mc", "switch", "1.20.1"])
        .assert()
        .failure()
        .code(1);

    modwright()
        .current_dir(proj.path())
        .args(["mc", "remove", "26.4", "-y"])
        .assert()
        .failure()
        .code(1);

    modwright()
        .current_dir(proj.path())
        .args(["mc", "remove", "26.4", "--force"])
        .assert()
        .success();
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mc.active=99.9"));
    assert!(props.contains("mc.vcs=99.9"));
    let sc = fs::read_to_string(proj.child("stonecutter.gradle.kts").path()).unwrap();
    assert!(sc.contains(r#"stonecutter active "99.9""#));

    modwright()
        .current_dir(proj.path())
        .args(["loader", "remove", "fabric", "-y"])
        .assert()
        .success();
    modwright()
        .current_dir(proj.path())
        .args(["loader", "remove", "neoforge", "-y"])
        .assert()
        .failure()
        .code(1);
}

#[test]
fn bump_tag_creates_git_tag() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let proj = scaffold_sample(&tmp);

    let git = |args: &[&str]| {
        let status = StdCommand::new("git")
            .args(args)
            .current_dir(proj.path())
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    };
    git(&["init"]);
    git(&["config", "user.name", "Test User"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["add", "."]);
    git(&["commit", "-m", "init"]);

    modwright()
        .current_dir(proj.path())
        .args(["bump", "patch", "--tag"])
        .assert()
        .success();

    let tags = StdCommand::new("git")
        .args(["tag", "--list"])
        .current_dir(proj.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8(tags.stdout).unwrap();
    assert!(stdout.lines().any(|line| line == "v0.1.1"));
}

#[test]
fn dir_flag_and_upward_discovery_work() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let proj = scaffold_sample(&tmp);

    modwright()
        .current_dir(tmp.path())
        .args(["--dir", proj.path().to_str().unwrap(), "mc", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("26.4"));

    modwright()
        .current_dir(proj.child("common").path())
        .args(["bump", "patch"])
        .assert()
        .success();
    let props = fs::read_to_string(proj.child("gradle.properties").path()).unwrap();
    assert!(props.contains("mod.version=0.1.1"));
}

#[test]
fn doctor_reports_healthy_project_and_missing_files_and_missing_jdk() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let proj = scaffold_sample(&tmp);

    modwright()
        .current_dir(proj.path())
        .arg("doctor")
        .assert()
        .success();

    modwright()
        .current_dir(proj.path())
        .env("PATH", "")
        .env_remove("JAVA_HOME")
        .arg("doctor")
        .assert()
        .failure()
        .code(2);

    fs::remove_file(proj.child("versions/26.3/gradle.properties").path()).unwrap();
    modwright()
        .current_dir(proj.path())
        .arg("doctor")
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("project issue"));
}
