use modwright::data::MinecraftTable;
use modwright::project::{
    DEFAULT_FABRIC_LOOM_VERSION, DEFAULT_MIXIN_VERSION, DEFAULT_MODDEV_VERSION,
    DEFAULT_STONECUTTER_VERSION, DEFAULT_VANILLAGRADLE_VERSION, Loader, ModConfig, ModSide,
    ProjectKind,
};
use modwright::template::{
    render_loader_metadata, render_mixin_class, render_project, render_version_props,
};

fn sample_config(kind: ProjectKind) -> ModConfig {
    ModConfig {
        mod_id: "samplemod".to_string(),
        mod_name: "SampleMod".to_string(),
        mod_class: "SampleMod".to_string(),
        mod_group: "com.example.samplemod".to_string(),
        mod_package: "com.example.samplemod".to_string(),
        mod_version: "0.1.0".to_string(),
        mod_author: "nova".to_string(),
        mod_license: "MIT".to_string(),
        mod_description: "A sample mod.".to_string(),
        mod_side: ModSide::Client,
        kind,
        loaders: vec![
            Loader::Fabric,
            Loader::Neoforge,
            Loader::Quilt,
            Loader::Forge,
        ],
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
fn gradle_placeholders_survive_minijinja_rendering() {
    let table = MinecraftTable::embedded().unwrap();
    let config = sample_config(ProjectKind::Universal);
    let plan = render_project(&config, &table, 2026).unwrap();

    let fabric = plan
        .text_content("src/main/resources/fabric.mod.json")
        .unwrap();
    assert!(fabric.contains(r#""id": "${mod_id}""#));
    assert!(fabric.contains(r#""<${mc_next}""#));
    assert!(fabric.contains(r#""fabricloader": ">=${fabric_loader_min}""#));
    assert!(fabric.contains(r#""java": ">=${mc_java}""#));

    let build_kts = plan.text_content("build.gradle.kts").unwrap();
    assert!(build_kts.contains(r#"project.findProperty("mc.next")"#));
    assert!(build_kts.contains(r#"version = "$modVersion+$mc""#));
    assert!(build_kts.contains(r#"implementation(project(":common:$node"))"#));

    let common_kts = plan.text_content("common/build.gradle.kts").unwrap();
    assert!(common_kts.contains(r#"versions/$node/gradle.properties"#));
    assert!(common_kts.contains(r#"rootProject.file("common/mod.gradle.kts")"#));
}

#[test]
fn renders_version_props_and_loader_metadata() {
    let table = MinecraftTable::embedded().unwrap();
    let info = table.get("26.4").unwrap();
    let version_props = render_version_props(info, ProjectKind::Universal).unwrap();
    assert!(version_props.contains("mc.next=26.5"));
    assert!(version_props.contains("mc.java=25"));
    assert!(!version_props.contains("loader.neoforge.version"));

    let ml_version_props = render_version_props(info, ProjectKind::Multiloader).unwrap();
    assert!(ml_version_props.contains("loader.neoforge.version=26.4.0.0-beta"));

    let config = sample_config(ProjectKind::Universal);
    let (dest, content) = render_loader_metadata(&config, Loader::Quilt, &table).unwrap();
    assert_eq!(dest, "src/main/resources/quilt.mod.json");
    assert!(content.contains("${mod_id}"));
}

#[test]
fn renders_multiloader_project() {
    let table = MinecraftTable::embedded().unwrap();
    let config = sample_config(ProjectKind::Multiloader);
    let plan = render_project(&config, &table, 2026).unwrap();

    let settings = plan.text_content("settings.gradle.kts").unwrap();
    assert!(settings.contains("net.fabricmc.fabric-loom"));
    assert!(settings.contains("net.neoforged.moddev"));
    assert!(settings.contains(r#"val extraBranches = listOf("common") + loaders"#));

    let stonecutter = plan.text_content("stonecutter.gradle.kts").unwrap();
    assert!(stonecutter.contains(r#"stonecutter active "26.4""#));
    assert!(stonecutter.contains("loaders.map"));

    let root_build = plan.text_content("build.gradle.kts").unwrap();
    assert!(root_build.contains(r#"loaders.map { ":$it:$node:jar" }"#));
    // Stonecutter already applies the java plugin here, so registering 'jar' again fails the build.
    assert!(root_build.contains(r#"tasks.named<Jar>("jar")"#));
    assert!(!root_build.contains(r#"tasks.register("jar")"#));

    let common_mixins = plan
        .text_content("common/src/main/resources/samplemod.mixins.json")
        .unwrap();
    assert!(!common_mixins.contains("InitMixin"));
    assert!(common_mixins.contains(r#""package": "${mod_package}.mixin""#));

    let fabric_build = plan.text_content("fabric/build.gradle.kts").unwrap();
    assert!(fabric_build.contains("net.fabricmc.fabric-loom"));
    assert!(fabric_build.contains("version = \"$modVersion+$mc-fabric\""));
    let fabric_meta = plan
        .text_content("fabric/src/main/resources/fabric.mod.json")
        .unwrap();
    assert!(fabric_meta.contains(r#""id": "${mod_id}""#));
    assert!(fabric_meta.contains(r#""${mod_package}.fabric.SampleModFabric""#));
    let fabric_entry = plan
        .text_content("fabric/src/main/java/com/example/samplemod/fabric/SampleModFabric.java")
        .unwrap();
    assert!(fabric_entry.contains("implements ClientModInitializer"));
    assert!(fabric_entry.contains("SampleMod.init();"));

    let neoforge_build = plan.text_content("neoforge/build.gradle.kts").unwrap();
    assert!(neoforge_build.contains("net.neoforged.moddev"));
    assert!(neoforge_build.contains("version = \"$modVersion+$mc-neoforge\""));
    let neoforge_entry = plan
        .text_content(
            "neoforge/src/main/java/com/example/samplemod/neoforge/SampleModNeoForge.java",
        )
        .unwrap();
    assert!(neoforge_entry.contains("@Mod(value = SampleMod.MOD_ID, dist = Dist.CLIENT)"));

    assert!(plan.text_content("quilt/build.gradle.kts").is_some());
    assert!(
        plan.text_content("quilt/src/main/resources/quilt.mod.json")
            .is_some()
    );
    assert!(
        plan.text_content("quilt/src/main/java/com/example/samplemod/quilt/SampleModQuilt.java")
            .is_some()
    );

    assert!(plan.text_content("forge/build.gradle.kts").is_some());
    assert!(
        plan.text_content("forge/src/main/resources/META-INF/mods.toml")
            .is_some()
    );
    assert!(
        plan.text_content("forge/src/main/java/com/example/samplemod/forge/SampleModForge.java")
            .is_some()
    );

    let ver_props = plan
        .text_content("versions/26.3/gradle.properties")
        .unwrap();
    assert!(ver_props.contains("loader.neoforge.version=26.3.0.119"));
    assert!(
        plan.text_content("common/src/main/java/com/example/samplemod/mixin/InitMixin.java")
            .is_none()
    );
}

#[test]
fn renders_mixin_class_template() {
    let config = sample_config(ProjectKind::Universal);
    let rendered = render_mixin_class(
        &config,
        "GameRendererMixin",
        "net.minecraft.client.renderer.GameRenderer",
        "GameRenderer",
    )
    .unwrap();
    assert!(rendered.contains("package com.example.samplemod.mixin;"));
    assert!(rendered.contains("import net.minecraft.client.renderer.GameRenderer;"));
    assert!(rendered.contains("@Mixin(GameRenderer.class)"));
    assert!(rendered.contains("public abstract class GameRendererMixin {"));
    assert!(rendered.contains("samplemod$example"));
}
