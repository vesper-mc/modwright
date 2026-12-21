use std::path::Path;

use modwright::data::MinecraftTable;
use modwright::project::{
    DEFAULT_FABRIC_LOOM_VERSION, DEFAULT_MIXIN_VERSION, DEFAULT_MODDEV_VERSION,
    DEFAULT_STONECUTTER_VERSION, DEFAULT_VANILLAGRADLE_VERSION, Loader, ModConfig, ModSide,
    ProjectKind,
};
use modwright::template::owned::{
    MULTILOADER_BASE_OWNED_V1, OwnedContent, UNIVERSAL_OWNED_V1, owned_files, render_owned_files,
};

fn sample_config(kind: ProjectKind) -> ModConfig {
    ModConfig {
        mod_id: "samplemod".to_string(),
        mod_name: "Sample Mod".to_string(),
        mod_class: "SampleMod".to_string(),
        mod_group: "com.example.samplemod".to_string(),
        mod_package: "com.example.samplemod".to_string(),
        mod_version: "0.1.0".to_string(),
        mod_author: "Tester".to_string(),
        mod_license: "MIT".to_string(),
        mod_description: "Sample description".to_string(),
        mod_side: ModSide::Client,
        kind,
        loaders: vec![Loader::Fabric, Loader::Neoforge],
        mc_versions: vec!["26.3".to_string(), "26.4".to_string()],
        mc_active: "26.4".to_string(),
        mc_vcs: "26.4".to_string(),
        version_stonecutter: DEFAULT_STONECUTTER_VERSION.to_string(),
        version_vanillagradle: DEFAULT_VANILLAGRADLE_VERSION.to_string(),
        version_mixin: DEFAULT_MIXIN_VERSION.to_string(),
        version_fabric_loom: DEFAULT_FABRIC_LOOM_VERSION.to_string(),
        version_moddev: DEFAULT_MODDEV_VERSION.to_string(),
    }
}

#[test]
fn universal_owned_v1_lists_expected_files_only() {
    let paths: Vec<&str> = UNIVERSAL_OWNED_V1.iter().map(|spec| spec.path).collect();
    assert_eq!(
        paths,
        vec![
            "settings.gradle.kts",
            "stonecutter.gradle.kts",
            "build.gradle.kts",
            "common/build.gradle.kts",
            "gradlew",
            "gradlew.bat",
            "gradle/wrapper/gradle-wrapper.jar",
            "gradle/wrapper/gradle-wrapper.properties",
        ]
    );
    assert!(!paths.contains(&"gradle.properties"));
    assert!(!paths.contains(&"README.md"));
    assert!(!paths.contains(&"src/main/resources/fabric.mod.json"));
}

#[test]
fn render_owned_files_produces_text_and_executable_wrapper() {
    let table = MinecraftTable::embedded().unwrap();
    let config = sample_config(ProjectKind::Universal);
    let rendered = render_owned_files(&config, &table, 1).unwrap();
    assert_eq!(rendered.len(), 8);

    let stonecutter = rendered
        .get(Path::new("stonecutter.gradle.kts"))
        .unwrap()
        .as_text()
        .unwrap();
    assert!(stonecutter.contains("stonecutter active \"26.4\""));
    assert!(!stonecutter.contains("\r\n"));

    let gradlew = rendered.get(Path::new("gradlew")).unwrap();
    match gradlew {
        OwnedContent::Binary { bytes, executable } => {
            assert!(*executable);
            assert!(!bytes.is_empty());
        }
        OwnedContent::Text { .. } => panic!("expected gradlew to be binary"),
    }

    let wrapper_jar = rendered
        .get(Path::new("gradle/wrapper/gradle-wrapper.jar"))
        .unwrap();
    match wrapper_jar {
        OwnedContent::Binary { bytes, executable } => {
            assert!(!*executable);
            assert!(!bytes.is_empty());
        }
        OwnedContent::Text { .. } => panic!("expected gradle-wrapper.jar to be binary"),
    }
}

#[test]
fn multiloader_owned_files_include_only_enabled_loaders() {
    let table = MinecraftTable::embedded().unwrap();
    assert_eq!(
        owned_files(ProjectKind::Multiloader, 1).unwrap(),
        MULTILOADER_BASE_OWNED_V1
    );

    let config = sample_config(ProjectKind::Multiloader);
    let rendered = render_owned_files(&config, &table, 1).unwrap();
    assert_eq!(rendered.len(), 10);
    assert!(rendered.contains_key(Path::new("fabric/build.gradle.kts")));
    assert!(rendered.contains_key(Path::new("neoforge/build.gradle.kts")));
    assert!(!rendered.contains_key(Path::new("quilt/build.gradle.kts")));
    assert!(!rendered.contains_key(Path::new("forge/build.gradle.kts")));

    let fabric_build = rendered
        .get(Path::new("fabric/build.gradle.kts"))
        .unwrap()
        .as_text()
        .unwrap();
    assert!(fabric_build.contains("net.fabricmc.fabric-loom"));
}

#[test]
fn rejects_unknown_schema() {
    let table = MinecraftTable::embedded().unwrap();
    assert!(owned_files(ProjectKind::Universal, 99).is_err());
    assert!(owned_files(ProjectKind::Multiloader, 99).is_err());
    assert!(render_owned_files(&sample_config(ProjectKind::Universal), &table, 2).is_err());
    assert!(render_owned_files(&sample_config(ProjectKind::Multiloader), &table, 2).is_err());
}
