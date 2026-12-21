use std::fs;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

fn modwright() -> Command {
    Command::cargo_bin("modwright").unwrap()
}

#[test]
fn multiloader_full_lifecycle() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = tmp.child("samplemod");

    modwright()
        .current_dir(tmp.path())
        .args([
            "new",
            "Sample Mod",
            "--kind",
            "multiloader",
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

    project
        .child("fabric/build.gradle.kts")
        .assert(predicate::path::is_file());
    project
        .child("fabric/src/main/resources/fabric.mod.json")
        .assert(predicate::path::is_file());
    project
        .child("neoforge/build.gradle.kts")
        .assert(predicate::path::is_file());
    project
        .child("neoforge/src/main/resources/META-INF/neoforge.mods.toml")
        .assert(predicate::path::is_file());
    project
        .child("src/main/resources/fabric.mod.json")
        .assert(predicate::path::missing());

    modwright()
        .current_dir(project.path())
        .args(["loader", "add", "quilt"])
        .assert()
        .success();
    project
        .child("quilt/build.gradle.kts")
        .assert(predicate::path::is_file());
    project
        .child("quilt/src/main/resources/quilt.mod.json")
        .assert(predicate::path::is_file());

    modwright()
        .current_dir(project.path())
        .args(["loader", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "quilt/src/main/resources/quilt.mod.json",
        ));

    modwright()
        .current_dir(project.path())
        .args(["loader", "remove", "neoforge", "--force"])
        .assert()
        .success();
    project.child("neoforge").assert(predicate::path::missing());

    modwright()
        .current_dir(project.path())
        .args(["mc", "add", "26.4.1"])
        .assert()
        .success();
    project
        .child("versions/26.4.1/gradle.properties")
        .assert(predicate::str::contains(
            "loader.neoforge.version=26.4.1.4-beta",
        ));

    modwright()
        .current_dir(project.path())
        .args([
            "mixin",
            "add",
            "GameRenderer",
            "--target",
            "net.minecraft.client.renderer.GameRenderer",
        ])
        .assert()
        .success();
    project
        .child("common/src/main/java/com/tester/samplemod/mixin/GameRendererMixin.java")
        .assert(predicate::path::is_file());
    project
        .child("common/src/main/resources/samplemod.mixins.json")
        .assert(predicate::str::contains("GameRendererMixin"));

    modwright()
        .current_dir(project.path())
        .arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Loader subprojects and metadata files are present",
        ));

    modwright()
        .current_dir(project.path())
        .args(["upgrade", "--check"])
        .assert()
        .success();

    let fabric_build = project.child("fabric/build.gradle.kts");
    fs::write(fabric_build.path(), "// locally edited\n").unwrap();
    modwright()
        .current_dir(project.path())
        .args(["upgrade", "--check"])
        .assert()
        .failure();
    modwright()
        .current_dir(project.path())
        .args(["upgrade", "--force"])
        .assert()
        .success();
    fabric_build.assert(predicate::str::contains("net.fabricmc.fabric-loom"));
}

#[cfg(unix)]
#[test]
fn multiloader_build_collect_and_run_loader_with_stub_gradlew() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = assert_fs::TempDir::new().unwrap();
    let project = tmp.child("mlmod");

    modwright()
        .current_dir(tmp.path())
        .args([
            "new",
            "ML Mod",
            "--id",
            "mlmod",
            "--kind",
            "multiloader",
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

    let gradlew = project.child("gradlew");
    gradlew
        .write_str(
            "#!/bin/sh\necho \"$@\" > last_args.txt\n\
             for ver in 26.3 26.4; do\n\
               for loader in fabric neoforge; do\n\
                 mkdir -p \"$loader/versions/$ver/build/libs\"\n\
                 printf \"%s-%s\" \"$loader\" \"$ver\" > \"$loader/versions/$ver/build/libs/mlmod-0.1.0+$ver-$loader.jar\"\n\
               done\n\
             done\n",
        )
        .unwrap();
    let mut perms = fs::metadata(gradlew.path()).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(gradlew.path(), perms).unwrap();

    modwright()
        .current_dir(project.path())
        .args(["build", "--all", "--collect"])
        .assert()
        .success();
    for ver in ["26.3", "26.4"] {
        for loader in ["fabric", "neoforge"] {
            project
                .child(format!("dist/mlmod-0.1.0+{ver}-{loader}.jar"))
                .assert(predicate::path::is_file());
        }
    }

    modwright()
        .current_dir(project.path())
        .args(["run", "--loader", "neoforge"])
        .assert()
        .success();
    project
        .child("last_args.txt")
        .assert(predicate::str::contains(":neoforge:26.4:runClient"));
}
