use std::fs;
use std::path::PathBuf;

use modwright::project::{
    Loader, ModSide, Project, ProjectKind, join_loaders, parse_stonecutter_active,
    replace_stonecutter_active,
};
use modwright::props::PropsFile;

const VALID_PROPS: &str = "\
mod.id=samplemod
mod.name=Sample Mod
mod.group=com.tester.samplemod
mod.package=com.tester.samplemod
mod.version=0.1.0
mod.author=tester
mod.license=MIT
mod.description=desc
mod.side=client
modwright.template=1
modwright.kind=universal
mod.loaders=fabric,neoforge
mc.versions=26.3,26.4
mc.active=26.4
mc.vcs=26.4
version.stonecutter=0.9.6
version.vanillagradle=0.3.2
version.mixin=0.8.7
";

#[test]
fn parses_project_kind_mod_side_and_loader() {
    assert_eq!(
        "universal".parse::<ProjectKind>().unwrap(),
        ProjectKind::Universal
    );
    assert_eq!(
        "multiloader".parse::<ProjectKind>().unwrap(),
        ProjectKind::Multiloader
    );
    assert!("other".parse::<ProjectKind>().is_err());

    assert_eq!(ModSide::Client.fabric_env(), "client");
    assert_eq!(ModSide::Server.quilt_env(), "dedicated_server");
    assert_eq!(ModSide::Both.forge_side(), "BOTH");
    assert!("invalid".parse::<ModSide>().is_err());

    assert_eq!(
        join_loaders(&[Loader::Fabric, Loader::Neoforge], ","),
        "fabric,neoforge"
    );
    assert!("invalid".parse::<Loader>().is_err());
}

#[test]
fn stonecutter_active_parse_and_replace() {
    let input = "plugins {\n}\n\nstonecutter active \"26.3\"\n\nallprojects {\n}\n";
    assert_eq!(parse_stonecutter_active(input).as_deref(), Some("26.3"));
    let replaced = replace_stonecutter_active(input, "26.4").unwrap();
    assert_eq!(
        replaced,
        "plugins {\n}\n\nstonecutter active \"26.4\"\n\nallprojects {\n}\n"
    );
}

#[test]
fn stonecutter_active_preserves_crlf_and_indent() {
    let input = "  stonecutter active \"26.3\"\r\nother=1\r\n";
    let replaced = replace_stonecutter_active(input, "26.4.1").unwrap();
    assert_eq!(replaced, "  stonecutter active \"26.4.1\"\r\nother=1\r\n");
}

#[test]
fn stonecutter_active_errors_on_missing_or_duplicate() {
    assert!(replace_stonecutter_active("plugins {}\n", "26.4").is_err());
    let duplicate = "stonecutter active \"26.3\"\nstonecutter active \"26.4\"\n";
    assert!(replace_stonecutter_active(duplicate, "26.4").is_err());
}

#[test]
fn project_from_props_parses_valid_config() {
    let props = PropsFile::parse(VALID_PROPS);
    let project = Project::from_props(PathBuf::from("/tmp/sample"), props).unwrap();
    assert_eq!(project.template_schema, 1);
    assert_eq!(project.config.mod_id, "samplemod");
    assert_eq!(project.config.mod_class, "SampleMod");
    assert_eq!(
        project.config.loaders,
        vec![Loader::Fabric, Loader::Neoforge]
    );
    assert_eq!(project.config.mc_versions, vec!["26.3", "26.4"]);
}

#[test]
fn project_from_props_rejects_missing_and_invalid_keys() {
    let missing = PropsFile::parse("modwright.template=1\n");
    assert!(Project::from_props(PathBuf::from("/tmp/sample"), missing).is_err());

    let mut invalid_loaders = PropsFile::parse(VALID_PROPS);
    invalid_loaders.set("mod.loaders", " , ");
    assert!(Project::from_props(PathBuf::from("/tmp/sample"), invalid_loaders).is_err());
}

#[test]
fn discovers_project_root() {
    let dir = assert_fs::TempDir::new().unwrap();
    assert!(Project::discover_root(Some(dir.path())).is_err());

    fs::write(dir.path().join("gradle.properties"), VALID_PROPS).unwrap();
    assert_eq!(
        Project::discover_root(Some(dir.path())).unwrap(),
        dir.path()
    );
}
