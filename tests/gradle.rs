use std::fs;
use std::path::PathBuf;

use assert_fs::prelude::*;
use modwright::gradle::{
    build_task, collect_jars, jar_entries, jar_filename, locate_gradlew, run_gradle, run_task,
    wrapper_filename,
};
use modwright::project::{Loader, Project};
use modwright::props::PropsFile;

fn sample_project(root: PathBuf) -> Project {
    let raw = "\
modwright.template=1
modwright.kind=universal
mod.id=samplemod
mod.name=SampleMod
mod.group=com.example.samplemod
mod.package=com.example.samplemod
mod.version=0.2.0
mod.author=nova
mod.license=MIT
mod.description=desc
mod.side=client
mod.loaders=fabric,neoforge
mc.versions=26.3,26.4
mc.active=26.4
mc.vcs=26.4
version.stonecutter=0.9.6
version.vanillagradle=0.3.2
version.mixin=0.8.7
";
    Project::from_props(root, PropsFile::parse(raw)).unwrap()
}

#[test]
fn computes_build_and_run_tasks() {
    let project = sample_project(PathBuf::from("/tmp/sample"));
    assert_eq!(
        build_task(&project, false, None).unwrap(),
        ("jarActive".to_string(), vec!["26.4".to_string()])
    );
    assert_eq!(
        build_task(&project, true, None).unwrap(),
        (
            "buildAll".to_string(),
            vec!["26.3".to_string(), "26.4".to_string()]
        )
    );
    assert_eq!(
        build_task(&project, false, Some("26.3")).unwrap(),
        (":26.3:jar".to_string(), vec!["26.3".to_string()])
    );
    assert!(build_task(&project, false, Some("26.9")).is_err());

    assert_eq!(run_task(&project, None, None).unwrap(), ":26.4:runClient");
    assert_eq!(
        run_task(&project, Some("26.4"), None).unwrap(),
        ":26.4:runClient"
    );
    assert!(run_task(&project, Some("26.3"), None).is_err());
    assert!(run_task(&project, Some("26.9"), None).is_err());
    assert!(run_task(&project, None, Some(Loader::Fabric)).is_err());
}

#[test]
fn multiloader_tasks_and_jar_collection() {
    let raw = "\
modwright.template=1
modwright.kind=multiloader
mod.id=samplemod
mod.name=SampleMod
mod.group=com.example.samplemod
mod.package=com.example.samplemod
mod.version=0.2.0
mod.author=nova
mod.license=MIT
mod.description=desc
mod.side=client
mod.loaders=fabric,neoforge
mc.versions=26.3,26.4
mc.active=26.4
mc.vcs=26.4
version.stonecutter=0.9.6
version.vanillagradle=0.3.2
version.mixin=0.8.7
version.fabric_loom=1.15.5
version.moddev=2.0.151
";
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = Project::from_props(tmp.path().to_path_buf(), PropsFile::parse(raw)).unwrap();

    assert_eq!(
        run_task(&project, None, None).unwrap(),
        ":fabric:26.4:runClient"
    );
    assert_eq!(
        run_task(&project, Some("26.4"), Some(Loader::Neoforge)).unwrap(),
        ":neoforge:26.4:runClient"
    );
    assert!(run_task(&project, None, Some(Loader::Quilt)).is_err());

    let entries = jar_entries(&project.config, &["26.3".to_string(), "26.4".to_string()]);
    assert_eq!(entries.len(), 4);
    assert_eq!(entries[0].1, "samplemod-0.2.0+26.3-fabric.jar");
    assert_eq!(entries[1].1, "samplemod-0.2.0+26.3-neoforge.jar");
    assert_eq!(entries[2].1, "samplemod-0.2.0+26.4-fabric.jar");
    assert_eq!(entries[3].1, "samplemod-0.2.0+26.4-neoforge.jar");

    for (rel_path, filename) in &entries {
        let full = tmp.path().join(rel_path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(&full, filename.as_bytes()).unwrap();
    }

    let collected = collect_jars(
        tmp.path(),
        &project.config,
        &["26.3".to_string(), "26.4".to_string()],
    )
    .unwrap();
    assert_eq!(collected.len(), 4);
    for (_, filename) in &entries {
        assert_eq!(
            fs::read_to_string(tmp.path().join("dist").join(filename)).unwrap(),
            *filename
        );
    }
}

#[test]
fn locates_gradlew_and_collects_jars() {
    let tmp = assert_fs::TempDir::new().unwrap();
    let project = sample_project(tmp.path().to_path_buf());
    assert!(locate_gradlew(tmp.path()).is_err());

    let wrapper = tmp.child(wrapper_filename());
    wrapper.write_str("stub").unwrap();
    assert_eq!(
        locate_gradlew(tmp.path()).unwrap(),
        tmp.path().join(wrapper_filename())
    );

    assert_eq!(
        jar_filename(&project.config, "26.4"),
        "samplemod-0.2.0+26.4.jar"
    );
    let entries = jar_entries(&project.config, &["26.4".to_string()]);
    let src_26_4 = tmp.path().join(&entries[0].0);
    fs::create_dir_all(src_26_4.parent().unwrap()).unwrap();
    fs::write(&src_26_4, b"jar-26.4").unwrap();

    let copied = collect_jars(tmp.path(), &project.config, &["26.4".to_string()]).unwrap();
    assert_eq!(copied.len(), 1);
    assert_eq!(fs::read(&copied[0]).unwrap(), b"jar-26.4");
    assert!(collect_jars(tmp.path(), &project.config, &["26.3".to_string()]).is_err());
}

#[cfg(unix)]
#[test]
fn run_gradle_executes_wrapper_and_forwards_exit_code() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = assert_fs::TempDir::new().unwrap();
    let script = tmp.child("gradlew");
    script
        .write_str("#!/bin/sh\necho \"$@\" > args.txt\nif [ \"$1\" = \"fail\" ]; then exit 7; fi\n")
        .unwrap();
    let mut perms = fs::metadata(script.path()).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(script.path(), perms).unwrap();

    run_gradle(tmp.path(), &["buildAll"]).unwrap();
    assert_eq!(
        fs::read_to_string(tmp.path().join("args.txt")).unwrap(),
        "buildAll\n"
    );

    let err = run_gradle(tmp.path(), &["fail"]).unwrap_err();
    assert_eq!(err.exit_code(), 7);
}
