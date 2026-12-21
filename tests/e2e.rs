use std::process::Command as StdCommand;

use assert_cmd::Command;
use assert_fs::prelude::*;

#[test]
#[ignore]
fn generated_universal_project_builds_all_versions() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = tmp.child("foo");

    Command::cargo_bin("modwright")
        .unwrap()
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

    let gradlew = if cfg!(windows) {
        project.child("gradlew.bat").path().to_path_buf()
    } else {
        project.child("gradlew").path().to_path_buf()
    };

    let status = StdCommand::new(&gradlew)
        .current_dir(project.path())
        .arg("buildAll")
        .status()
        .expect("failed to execute gradlew buildAll");
    assert!(status.success(), "gradlew buildAll failed with {status}");

    for ver in ["26.3", "26.4"] {
        let jar = project
            .child(format!("versions/{ver}/build/libs/foo-0.1.0+{ver}.jar"))
            .path()
            .to_path_buf();
        assert!(jar.is_file(), "expected jar missing: {}", jar.display());

        let out = StdCommand::new("jar")
            .args(["tf", &jar.to_string_lossy()])
            .output()
            .expect("failed to run jar tf");
        assert!(out.status.success());
        let listing = String::from_utf8_lossy(&out.stdout);
        for entry in [
            "fabric.mod.json",
            "META-INF/neoforge.mods.toml",
            "foo.mixins.json",
            "com/tester/foo/Foo.class",
            "com/tester/foo/mixin/InitMixin.class",
            "com/tester/foo/mixin/FooMixinPlugin.class",
        ] {
            assert!(
                listing.contains(entry),
                "jar {ver} missing {entry}:\n{listing}"
            );
        }
    }
}

#[test]
#[ignore]
fn generated_multiloader_project_builds_fabric_and_neoforge() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = tmp.child("foo");

    Command::cargo_bin("modwright")
        .unwrap()
        .current_dir(tmp.path())
        .args([
            "new",
            "Foo",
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

    let gradlew = if cfg!(windows) {
        project.child("gradlew.bat").path().to_path_buf()
    } else {
        project.child("gradlew").path().to_path_buf()
    };

    let status = StdCommand::new(&gradlew)
        .current_dir(project.path())
        .arg("buildAll")
        .status()
        .expect("failed to execute gradlew buildAll");
    assert!(status.success(), "gradlew buildAll failed with {status}");

    for ver in ["26.3", "26.4"] {
        for (loader, expected) in [
            (
                "fabric",
                [
                    "fabric.mod.json",
                    "foo.mixins.json",
                    "com/tester/foo/Foo.class",
                    "com/tester/foo/fabric/FooFabric.class",
                ],
            ),
            (
                "neoforge",
                [
                    "META-INF/neoforge.mods.toml",
                    "foo.mixins.json",
                    "com/tester/foo/Foo.class",
                    "com/tester/foo/neoforge/FooNeoForge.class",
                ],
            ),
        ] {
            let jar = project
                .child(format!(
                    "{loader}/versions/{ver}/build/libs/foo-0.1.0+{ver}-{loader}.jar"
                ))
                .path()
                .to_path_buf();
            assert!(jar.is_file(), "expected jar missing: {}", jar.display());

            let out = StdCommand::new("jar")
                .args(["tf", &jar.to_string_lossy()])
                .output()
                .expect("failed to run jar tf");
            assert!(out.status.success());
            let listing = String::from_utf8_lossy(&out.stdout);
            for entry in expected {
                assert!(
                    listing.contains(entry),
                    "jar {loader}/{ver} missing {entry}:\n{listing}"
                );
            }
        }
    }
}
