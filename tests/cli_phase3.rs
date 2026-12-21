use std::fs;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

fn scaffold_sample(tmp: &assert_fs::TempDir) -> assert_fs::fixture::ChildPath {
    Command::cargo_bin("modwright")
        .unwrap()
        .current_dir(tmp.path())
        .args([
            "new",
            "SampleMod",
            "--mc",
            "26.3,26.4",
            "--loaders",
            "fabric,neoforge",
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
fn mixin_add_creates_class_updates_json_and_respects_dry_run() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = scaffold_sample(&tmp);

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "--dry-run",
            "mixin",
            "add",
            "GameRenderer",
            "--target",
            "net.minecraft.client.renderer.GameRenderer",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("GameRendererMixin.java"));
    assert!(
        !project
            .child("common/src/main/java/com/tester/samplemod/mixin/GameRendererMixin.java")
            .path()
            .exists()
    );

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "mixin",
            "add",
            "GameRenderer",
            "--target",
            "net.minecraft.client.renderer.GameRenderer",
        ])
        .assert()
        .success();
    let mixin_java = fs::read_to_string(
        project
            .child("common/src/main/java/com/tester/samplemod/mixin/GameRendererMixin.java")
            .path(),
    )
    .unwrap();
    assert!(mixin_java.contains("@Mixin(GameRenderer.class)"));
    assert!(mixin_java.contains("public abstract class GameRendererMixin"));

    let mixins_json = fs::read_to_string(
        project
            .child("common/src/main/resources/samplemod.mixins.json")
            .path(),
    )
    .unwrap();
    assert!(mixins_json.contains("\"InitMixin\""));
    assert!(mixins_json.contains("\"GameRendererMixin\""));

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "mixin",
            "add",
            "LevelTick",
            "--target",
            "net.minecraft.server.level.ServerLevel",
            "--server",
        ])
        .assert()
        .success();
    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "mixin",
            "add",
            "EntityMixin",
            "--target",
            "net.minecraft.world.entity.Entity",
            "--common",
        ])
        .assert()
        .success();
    let updated_json = fs::read_to_string(
        project
            .child("common/src/main/resources/samplemod.mixins.json")
            .path(),
    )
    .unwrap();
    assert!(updated_json.contains("\"server\": [\n    \"LevelTickMixin\"\n  ]"));
    assert!(updated_json.contains("\"mixins\": [\n    \"EntityMixin\"\n  ]"));

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "mixin",
            "add",
            "GameRendererMixin",
            "--target",
            "net.minecraft.client.renderer.GameRenderer",
        ])
        .assert()
        .code(1);
    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "mixin",
            "add",
            "BadTarget",
            "--target",
            "GameRenderer",
        ])
        .assert()
        .code(1);
}

#[test]
fn build_run_clean_dry_run_and_completions() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = scaffold_sample(&tmp);

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "--dry-run",
            "build",
            "--all",
            "--collect",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("buildAll"))
        .stdout(predicate::str::contains("dist/samplemod-0.1.0+26.3.jar"))
        .stdout(predicate::str::contains("dist/samplemod-0.1.0+26.4.jar"));

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "--dry-run",
            "run",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(":26.4:runClient"));

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "--dry-run",
            "clean",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("clean"));

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["completions", "bash"])
        .assert()
        .success()
        .stdout(predicate::str::contains("modwright"));
}

#[cfg(unix)]
#[test]
fn build_collect_and_exit_code_forwarding_with_stub_gradlew() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = assert_fs::TempDir::new().unwrap();
    let project = scaffold_sample(&tmp);
    let gradlew = project.child("gradlew");
    gradlew
        .write_str(
            "#!/bin/sh\n\
             echo \"$@\" > gradle_args.txt\n\
             if [ \"$1\" = \"clean\" ]; then exit 5; fi\n\
             mkdir -p versions/26.3/build/libs versions/26.4/build/libs\n\
             echo jar263 > versions/26.3/build/libs/samplemod-0.1.0+26.3.jar\n\
             echo jar264 > versions/26.4/build/libs/samplemod-0.1.0+26.4.jar\n",
        )
        .unwrap();
    let mut perms = fs::metadata(gradlew.path()).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(gradlew.path(), perms).unwrap();

    Command::cargo_bin("modwright")
        .unwrap()
        .args([
            "--dir",
            &project.path().to_string_lossy(),
            "build",
            "--all",
            "--collect",
        ])
        .assert()
        .success();
    assert_eq!(
        fs::read_to_string(project.child("gradle_args.txt").path()).unwrap(),
        "buildAll\n"
    );
    assert_eq!(
        fs::read_to_string(project.child("dist/samplemod-0.1.0+26.3.jar").path()).unwrap(),
        "jar263\n"
    );
    assert_eq!(
        fs::read_to_string(project.child("dist/samplemod-0.1.0+26.4.jar").path()).unwrap(),
        "jar264\n"
    );

    Command::cargo_bin("modwright")
        .unwrap()
        .args(["--dir", &project.path().to_string_lossy(), "clean"])
        .assert()
        .code(5);
}
