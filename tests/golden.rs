use std::fs;

use assert_cmd::Command;
use assert_fs::prelude::*;
use predicates::prelude::*;

fn modwright() -> Command {
    Command::cargo_bin("modwright").unwrap()
}

#[test]
fn universal_resolutionmod_parity_and_extension_point() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = tmp.child("resolutionmod");

    modwright()
        .current_dir(tmp.path())
        .args([
            "new",
            "Resolution Mod",
            "--id",
            "resolutionmod",
            "--group",
            "com.resolutionmod",
            "--mc",
            "26.3,26.4",
            "--loaders",
            "fabric,neoforge,quilt,forge",
            "--side",
            "client",
            "--author",
            "nova",
            "-y",
            "--no-git",
        ])
        .assert()
        .success();

    let settings = fs::read_to_string(project.child("settings.gradle.kts").path()).unwrap();
    assert!(settings.contains("providers.gradleProperty(\"mc.versions\")"));
    assert!(settings.contains("providers.gradleProperty(\"mc.vcs\")"));
    assert!(settings.contains("listOf(\"common\")"));

    let stonecutter = fs::read_to_string(project.child("stonecutter.gradle.kts").path()).unwrap();
    assert!(stonecutter.contains("stonecutter active \"26.4\""));
    for task in ["jarActive", "jarAll", "buildAll"] {
        assert!(stonecutter.contains(&format!("tasks.register(\"{task}\")")));
    }

    let root_build = fs::read_to_string(project.child("build.gradle.kts").path()).unwrap();
    assert!(root_build.contains("project.findProperty(\"mc.next\")"));
    assert!(root_build.contains("project.findProperty(\"mc.java\")"));
    assert!(root_build.contains("tasks.processResources"));
    assert!(root_build.contains("\"MixinConfigs\" to \"$modId.mixins.json\""));
    for metadata in [
        "fabric.mod.json",
        "quilt.mod.json",
        "META-INF/neoforge.mods.toml",
        "META-INF/mods.toml",
    ] {
        assert!(root_build.contains(metadata));
        let path = project.child(format!("src/main/resources/{metadata}"));
        path.assert(predicate::path::is_file());
        let content = fs::read_to_string(path.path()).unwrap();
        assert!(!content.to_ascii_lowercase().contains("sodium"));
    }

    let common_build = fs::read_to_string(project.child("common/build.gradle.kts").path()).unwrap();
    assert!(common_build.contains("common/mod.gradle.kts"));
    assert!(common_build.contains("apply(from = userScript)"));
    assert!(!common_build.to_ascii_lowercase().contains("sodium"));

    project
        .child("common/src/main/resources/resolutionmod.mixins.json")
        .assert(predicate::path::is_file());
    project
        .child("common/src/main/java/com/resolutionmod/ResolutionMod.java")
        .assert(predicate::path::is_file());
    project
        .child("common/src/main/java/com/resolutionmod/mixin/ResolutionModMixinPlugin.java")
        .assert(predicate::path::is_file());
    project
        .child("common/src/main/java/com/resolutionmod/mixin/InitMixin.java")
        .assert(predicate::path::is_file());

    let user_script = project.child("common/mod.gradle.kts");
    let user_script_content = "// user-owned extension\n";
    user_script.write_str(user_script_content).unwrap();

    modwright()
        .current_dir(project.path())
        .arg("doctor")
        .assert()
        .success();

    modwright()
        .current_dir(project.path())
        .args(["upgrade", "--check"])
        .assert()
        .success()
        .stdout(predicate::str::contains("up to date"));

    assert_eq!(
        fs::read_to_string(user_script.path()).unwrap(),
        user_script_content
    );
}
