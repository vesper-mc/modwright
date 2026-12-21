use modwright::commands::doctor::{parse_java_major, validate_project_props};
use modwright::project::{Loader, ProjectKind};
use modwright::props::PropsFile;

#[test]
fn parses_modern_and_legacy_java_versions() {
    assert_eq!(
        parse_java_major(r#"openjdk version "25.0.4.1" 2026-08-18"#),
        Some(25)
    );
    assert_eq!(
        parse_java_major(r#"java version "21.0.2" 2024-01-16 LTS"#),
        Some(21)
    );
    assert_eq!(parse_java_major(r#"openjdk version "25-ea""#), Some(25));
    assert_eq!(parse_java_major(r#"java version "1.8.0_392""#), Some(8));
    assert_eq!(parse_java_major("no version here"), None);
}

#[test]
fn validates_complete_and_broken_project_props() {
    let valid = PropsFile::parse(
        "\
mod.id=samplemod
mod.name=Sample Mod
mod.group=com.tester.samplemod
mod.package=com.tester.samplemod
mod.version=0.1.0
mod.side=client
modwright.template=1
modwright.kind=universal
mod.loaders=fabric,neoforge
mc.versions=26.3,26.4
mc.active=26.4
mc.vcs=26.4
",
    );
    let result = validate_project_props(&valid);
    assert!(result.errors.is_empty());
    assert_eq!(result.kind, Some(ProjectKind::Universal));
    assert_eq!(result.loaders, vec![Loader::Fabric, Loader::Neoforge]);
    assert_eq!(result.mc_versions, vec!["26.3", "26.4"]);
    assert_eq!(result.schema, Some(1));

    let broken = PropsFile::parse("mod.id=Bad\nmodwright.template=nope\n");
    let broken_result = validate_project_props(&broken);
    assert!(broken_result.errors.len() >= 6);
    assert_eq!(broken_result.schema, None);
}
