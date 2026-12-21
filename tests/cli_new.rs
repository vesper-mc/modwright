use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

fn modwright() -> Command {
    Command::cargo_bin("modwright").unwrap()
}

#[test]
fn new_creates_universal_project() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = tmp.child("foo");

    modwright()
        .current_dir(tmp.path())
        .args([
            "new",
            "Foo",
            "--mc",
            "26.3,26.4",
            "--author",
            "tester",
            "-y",
            "--no-git",
        ])
        .assert()
        .success();

    project
        .child("gradle.properties")
        .assert(predicate::path::is_file());
    project
        .child("settings.gradle.kts")
        .assert(predicate::path::is_file());
    project
        .child("stonecutter.gradle.kts")
        .assert(predicate::path::is_file());
    project
        .child("build.gradle.kts")
        .assert(predicate::path::is_file());
    project
        .child("common/build.gradle.kts")
        .assert(predicate::path::is_file());
    project
        .child("versions/26.3/gradle.properties")
        .assert(predicate::path::is_file());
    project
        .child("versions/26.4/gradle.properties")
        .assert(predicate::path::is_file());
    project
        .child("src/main/resources/fabric.mod.json")
        .assert(predicate::path::is_file());
    project
        .child("src/main/resources/META-INF/neoforge.mods.toml")
        .assert(predicate::path::is_file());
    project
        .child("common/src/main/java/com/tester/foo/Foo.java")
        .assert(predicate::path::is_file());
    project
        .child("common/src/main/java/com/tester/foo/mixin/InitMixin.java")
        .assert(predicate::path::is_file());
    project
        .child("common/src/main/resources/foo.mixins.json")
        .assert(predicate::path::is_file());
    project.child("gradlew").assert(predicate::path::is_file());
    project.child("LICENSE").assert(predicate::path::is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(project.child("gradlew").path())
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(mode & 0o111, 0, "gradlew must be executable");
    }
}

#[test]
fn dry_run_writes_nothing() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = tmp.child("foo");

    modwright()
        .current_dir(tmp.path())
        .args(["--dry-run", "new", "Foo", "--mc", "26.4", "-y", "--no-git"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Dry run"));

    project.assert(predicate::path::missing());
}

#[test]
fn refuses_non_empty_directory() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = tmp.child("foo");
    project.child("existing.txt").write_str("hello").unwrap();

    modwright()
        .current_dir(tmp.path())
        .args(["new", "Foo", "-y", "--no-git"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("not empty"));
}

#[test]
fn rejects_invalid_inputs() {
    let tmp = assert_fs::TempDir::new().unwrap();

    modwright()
        .current_dir(tmp.path())
        .args(["new", "Foo", "--id", "BadID", "-y", "--no-git"])
        .assert()
        .failure()
        .code(1);

    modwright()
        .current_dir(tmp.path())
        .args(["new", "Foo", "--package", "com.class.foo", "-y", "--no-git"])
        .assert()
        .failure()
        .code(1);

    modwright()
        .current_dir(tmp.path())
        .args(["new", "Foo", "--mc", "99.9", "-y", "--no-git"])
        .assert()
        .failure()
        .code(1);
}
