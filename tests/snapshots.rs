use modwright::data::MinecraftTable;
use modwright::project::{
    DEFAULT_FABRIC_LOOM_VERSION, DEFAULT_MIXIN_VERSION, DEFAULT_MODDEV_VERSION,
    DEFAULT_STONECUTTER_VERSION, DEFAULT_VANILLAGRADLE_VERSION, Loader, ModConfig, ModSide,
    ProjectKind,
};
use modwright::template::render_project;

fn sample_config(mc_versions: &[&str], loaders: Vec<Loader>, side: ModSide) -> ModConfig {
    let mc_versions: Vec<String> = mc_versions
        .iter()
        .map(|version| (*version).to_string())
        .collect();
    let latest = mc_versions.last().unwrap().clone();
    ModConfig {
        mod_id: "samplemod".to_string(),
        mod_name: "Sample Mod".to_string(),
        mod_class: "SampleMod".to_string(),
        mod_group: "com.nova.samplemod".to_string(),
        mod_package: "com.nova.samplemod".to_string(),
        mod_version: "0.1.0".to_string(),
        mod_author: "nova".to_string(),
        mod_license: "MIT".to_string(),
        mod_description: "A sample mod.".to_string(),
        mod_side: side,
        kind: ProjectKind::Universal,
        loaders,
        mc_versions,
        mc_active: latest.clone(),
        mc_vcs: latest,
        version_stonecutter: DEFAULT_STONECUTTER_VERSION.to_string(),
        version_vanillagradle: DEFAULT_VANILLAGRADLE_VERSION.to_string(),
        version_mixin: DEFAULT_MIXIN_VERSION.to_string(),
        version_fabric_loom: DEFAULT_FABRIC_LOOM_VERSION.to_string(),
        version_moddev: DEFAULT_MODDEV_VERSION.to_string(),
    }
}

#[test]
fn snapshot_universal_1ver_fabric() {
    let table = MinecraftTable::embedded().unwrap();
    let config = sample_config(&["26.4"], vec![Loader::Fabric], ModSide::Client);
    let plan = render_project(&config, &table, 2026).unwrap();

    insta::assert_snapshot!("universal_1ver_fabric_tree", plan.paths().join("\n"));
    insta::assert_snapshot!(
        "universal_1ver_fabric_props",
        plan.text_content("gradle.properties").unwrap()
    );
    insta::assert_snapshot!(
        "universal_1ver_fabric_meta",
        plan.text_content("src/main/resources/fabric.mod.json")
            .unwrap()
    );
}

#[test]
fn snapshot_universal_2ver_all_loaders_client() {
    let table = MinecraftTable::embedded().unwrap();
    let config = sample_config(
        &["26.3", "26.4"],
        vec![
            Loader::Fabric,
            Loader::Neoforge,
            Loader::Quilt,
            Loader::Forge,
        ],
        ModSide::Client,
    );
    let plan = render_project(&config, &table, 2026).unwrap();

    insta::assert_snapshot!("universal_2ver_all_tree", plan.paths().join("\n"));
    insta::assert_snapshot!(
        "universal_2ver_all_settings",
        plan.text_content("settings.gradle.kts").unwrap()
    );
    insta::assert_snapshot!(
        "universal_2ver_all_build",
        plan.text_content("build.gradle.kts").unwrap()
    );
    insta::assert_snapshot!(
        "universal_2ver_all_common_build",
        plan.text_content("common/build.gradle.kts").unwrap()
    );
    insta::assert_snapshot!(
        "universal_2ver_all_mixins",
        plan.text_content("common/src/main/resources/samplemod.mixins.json")
            .unwrap()
    );
}

#[test]
fn snapshot_universal_server_side() {
    let table = MinecraftTable::embedded().unwrap();
    let config = sample_config(
        &["26.4"],
        vec![Loader::Fabric, Loader::Neoforge],
        ModSide::Server,
    );
    let plan = render_project(&config, &table, 2026).unwrap();

    insta::assert_snapshot!(
        "universal_server_init_mixin",
        plan.text_content("common/src/main/java/com/nova/samplemod/mixin/InitMixin.java")
            .unwrap()
    );
    insta::assert_snapshot!(
        "universal_server_mixins_json",
        plan.text_content("common/src/main/resources/samplemod.mixins.json")
            .unwrap()
    );
    insta::assert_snapshot!(
        "universal_server_neoforge",
        plan.text_content("src/main/resources/META-INF/neoforge.mods.toml")
            .unwrap()
    );
}

#[test]
fn snapshot_multiloader_2ver_fabric_neoforge() {
    let table = MinecraftTable::embedded().unwrap();
    let mut config = sample_config(
        &["26.3", "26.4"],
        vec![Loader::Fabric, Loader::Neoforge],
        ModSide::Client,
    );
    config.kind = ProjectKind::Multiloader;
    let plan = render_project(&config, &table, 2026).unwrap();

    insta::assert_snapshot!("multiloader_2ver_tree", plan.paths().join("\n"));
    insta::assert_snapshot!(
        "multiloader_2ver_settings",
        plan.text_content("settings.gradle.kts").unwrap()
    );
    insta::assert_snapshot!(
        "multiloader_2ver_stonecutter",
        plan.text_content("stonecutter.gradle.kts").unwrap()
    );
    insta::assert_snapshot!(
        "multiloader_2ver_fabric_build",
        plan.text_content("fabric/build.gradle.kts").unwrap()
    );
    insta::assert_snapshot!(
        "multiloader_2ver_neoforge_build",
        plan.text_content("neoforge/build.gradle.kts").unwrap()
    );
    insta::assert_snapshot!(
        "multiloader_2ver_fabric_meta",
        plan.text_content("fabric/src/main/resources/fabric.mod.json")
            .unwrap()
    );
    insta::assert_snapshot!(
        "multiloader_2ver_fabric_entry",
        plan.text_content("fabric/src/main/java/com/nova/samplemod/fabric/SampleModFabric.java")
            .unwrap()
    );
    insta::assert_snapshot!(
        "multiloader_2ver_neoforge_entry",
        plan.text_content(
            "neoforge/src/main/java/com/nova/samplemod/neoforge/SampleModNeoForge.java"
        )
        .unwrap()
    );
}
