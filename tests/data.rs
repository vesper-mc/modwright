use std::cmp::Ordering;

use modwright::data::{
    LoadersTable, MinecraftTable, compare_mc_versions, license_template, loader_support_warnings,
};
use modwright::project::Loader;

#[test]
fn embedded_tables_load_and_fallback_works() {
    let mc_table = MinecraftTable::embedded().unwrap();
    assert!(mc_table.get("26.4").is_some());
    assert_eq!(mc_table.fallback_for("26.9").next, "26.10");
    assert_eq!(mc_table.fallback_for("snapshot").next, "snapshot.1");

    let loaders_table = LoadersTable::embedded().unwrap();
    assert!(loaders_table.get(Loader::Fabric).is_some());
}

#[test]
fn license_lookup_is_case_insensitive() {
    assert!(license_template("MIT").is_some());
    assert!(license_template("apache2").is_some());
    assert!(license_template("unknown-license").is_none());
}

#[test]
fn compares_mc_versions_numerically() {
    assert_eq!(compare_mc_versions("26.3", "26.4"), Ordering::Less);
    assert_eq!(compare_mc_versions("26.4", "26.4.1"), Ordering::Less);
    assert_eq!(compare_mc_versions("26.9", "26.10"), Ordering::Less);
}

#[test]
fn returns_warnings_for_non_supported_loaders() {
    let loaders_table = LoadersTable::embedded().unwrap();
    let mc_versions = vec!["26.4".to_string()];
    assert!(loader_support_warnings(&[Loader::Fabric], &mc_versions, &loaders_table).is_empty());
    let warnings = loader_support_warnings(&[Loader::Forge], &mc_versions, &loaders_table);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("Forge on 26.4"));
}
