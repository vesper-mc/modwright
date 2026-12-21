pub mod kinds;
pub mod owned;

use include_dir::{Dir, include_dir};
use minijinja::{Environment, Value, context};

use crate::data::{McVersionInfo, MinecraftTable, license_template};
use crate::error::{AppError, AppResult};
use crate::fsops::FsPlan;
use crate::names::package_to_path;
use crate::project::{Loader, ModConfig, ProjectKind, TEMPLATE_SCHEMA_VERSION, join_loaders};

pub(crate) static TEMPLATES_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates");

pub(crate) const WRAPPER_FILES: &[(&str, bool)] = &[
    ("gradlew", true),
    ("gradlew.bat", false),
    ("gradle/wrapper/gradle-wrapper.jar", false),
    ("gradle/wrapper/gradle-wrapper.properties", false),
];

pub(crate) fn build_project_context(config: &ModConfig, mc_table: &MinecraftTable) -> Value {
    let java_min = config
        .mc_versions
        .iter()
        .map(|version| mc_table.get(version).map_or(25, |info| info.java))
        .min()
        .unwrap_or(25);
    context! {
        mod_id => &config.mod_id,
        mod_name => &config.mod_name,
        mod_class => &config.mod_class,
        mod_group => &config.mod_group,
        mod_package => &config.mod_package,
        mod_version => &config.mod_version,
        mod_author => &config.mod_author,
        mod_license => &config.mod_license,
        mod_description => &config.mod_description,
        mod_side => config.mod_side.as_str(),
        fabric_env => config.mod_side.fabric_env(),
        quilt_env => config.mod_side.quilt_env(),
        forge_side => config.mod_side.forge_side(),
        template_schema => TEMPLATE_SCHEMA_VERSION,
        kind => config.kind.as_str(),
        loaders_csv => join_loaders(&config.loaders, ","),
        mc_versions_csv => config.mc_versions.join(","),
        mc_active => &config.mc_active,
        mc_vcs => &config.mc_vcs,
        java_min => java_min,
        version_stonecutter => &config.version_stonecutter,
        version_vanillagradle => &config.version_vanillagradle,
        version_mixin => &config.version_mixin,
        version_fabric_loom => &config.version_fabric_loom,
        version_moddev => &config.version_moddev,
    }
}

pub fn render_version_props(info: &McVersionInfo, kind: ProjectKind) -> AppResult<String> {
    let mut env = Environment::new();
    match kind {
        ProjectKind::Universal => {
            let version_ctx = context! {
                next => &info.next,
                java => info.java,
                mixin_compat => &info.mixin_compat,
                fabric_loader_min => &info.fabric_loader_min,
                quilt_loader_min => &info.quilt_loader_min,
            };
            render_embedded(
                &mut env,
                "universal/version.gradle.properties.tmpl",
                &version_ctx,
            )
        }
        ProjectKind::Multiloader => {
            let version_ctx = context! {
                next => &info.next,
                java => info.java,
                mixin_compat => &info.mixin_compat,
                fabric_loader_min => &info.fabric_loader_min,
                quilt_loader_min => &info.quilt_loader_min,
                neoforge_version => &info.neoforge,
            };
            render_embedded(
                &mut env,
                "multiloader/version.gradle.properties.tmpl",
                &version_ctx,
            )
        }
    }
}

pub fn render_loader_metadata(
    config: &ModConfig,
    loader: Loader,
    mc_table: &MinecraftTable,
) -> AppResult<(String, String)> {
    let mut env = Environment::new();
    let ctx = build_project_context(config, mc_table);
    let file = kinds::loader_metadata_file(config.kind, loader);
    let rendered = render_embedded(&mut env, file.template, &ctx)?;
    Ok((file.dest.to_string(), rendered))
}

pub fn render_loader_subproject(
    config: &ModConfig,
    loader: Loader,
    mc_table: &MinecraftTable,
    plan: &mut FsPlan,
) -> AppResult<()> {
    let mut env = Environment::new();
    let ctx = build_project_context(config, mc_table);
    let build_file = kinds::multiloader_build_script(loader);
    let build_rendered = render_embedded(&mut env, build_file.template, &ctx)?;
    plan.add_text(build_file.dest, build_rendered, false);

    let (entry_template, entry_suffix) = kinds::multiloader_entrypoint(loader);
    let pkg_path = package_to_path(&config.mod_package);
    let loader_name = loader.as_str();
    let entry_dest = format!(
        "{loader_name}/src/main/java/{pkg_path}/{loader_name}/{}{entry_suffix}.java",
        config.mod_class
    );
    let entry_rendered = render_embedded(&mut env, entry_template, &ctx)?;
    plan.add_text(entry_dest, entry_rendered, false);

    let meta_file = kinds::loader_metadata_file(ProjectKind::Multiloader, loader);
    let meta_rendered = render_embedded(&mut env, meta_file.template, &ctx)?;
    plan.add_text(meta_file.dest, meta_rendered, false);
    Ok(())
}

pub fn render_mixin_class(
    config: &ModConfig,
    mixin_name: &str,
    target_fqcn: &str,
    target_simple: &str,
) -> AppResult<String> {
    let mut env = Environment::new();
    let ctx = context! {
        mod_id => &config.mod_id,
        mod_package => &config.mod_package,
        mixin_name => mixin_name,
        target_fqcn => target_fqcn,
        target_simple => target_simple,
    };
    render_embedded(&mut env, "universal/common/Mixin.java.tmpl", &ctx)
}

pub fn render_project(
    config: &ModConfig,
    mc_table: &MinecraftTable,
    year: u32,
) -> AppResult<FsPlan> {
    let mut env = Environment::new();
    let ctx = build_project_context(config, mc_table);
    let mut plan = FsPlan::new();

    match config.kind {
        ProjectKind::Universal => {
            add_template_files(&mut env, &ctx, kinds::UNIVERSAL_FILES, &mut plan)?;
            for loader in &config.loaders {
                let (dest, rendered) = render_loader_metadata(config, *loader, mc_table)?;
                plan.add_text(dest, rendered, false);
            }

            add_universal_common_sources(&mut env, &ctx, config, &mut plan)?;
        }
        ProjectKind::Multiloader => {
            add_template_files(&mut env, &ctx, kinds::MULTILOADER_FILES, &mut plan)?;
            add_multiloader_common_sources(&mut env, &ctx, config, &mut plan)?;
            for loader in &config.loaders {
                render_loader_subproject(config, *loader, mc_table, &mut plan)?;
            }
        }
    }

    add_version_files(config, mc_table, &mut plan)?;
    add_license(&mut env, config, year, &mut plan)?;
    add_gradle_wrapper(&mut plan)?;
    Ok(plan)
}

fn add_template_files(
    env: &mut Environment<'_>,
    ctx: &Value,
    files: &[kinds::TemplateFile],
    plan: &mut FsPlan,
) -> AppResult<()> {
    for file in files {
        let rendered = render_embedded(env, file.template, ctx)?;
        plan.add_text(file.dest, rendered, false);
    }

    Ok(())
}

fn add_universal_common_sources(
    env: &mut Environment<'_>,
    ctx: &Value,
    config: &ModConfig,
    plan: &mut FsPlan,
) -> AppResult<()> {
    let pkg_path = package_to_path(&config.mod_package);
    let files = [
        (
            "universal/common/ModClass.java.tmpl",
            format!("common/src/main/java/{pkg_path}/{}.java", config.mod_class),
        ),
        (
            "universal/common/MixinPlugin.java.tmpl",
            format!(
                "common/src/main/java/{pkg_path}/mixin/{}MixinPlugin.java",
                config.mod_class
            ),
        ),
        (
            "universal/common/InitMixin.java.tmpl",
            format!("common/src/main/java/{pkg_path}/mixin/InitMixin.java"),
        ),
        (
            "universal/common/mixins.json.tmpl",
            format!("common/src/main/resources/{}.mixins.json", config.mod_id),
        ),
    ];
    for (template, dest) in files {
        let rendered = render_embedded(env, template, ctx)?;
        plan.add_text(dest, rendered, false);
    }

    Ok(())
}

fn add_multiloader_common_sources(
    env: &mut Environment<'_>,
    ctx: &Value,
    config: &ModConfig,
    plan: &mut FsPlan,
) -> AppResult<()> {
    let pkg_path = package_to_path(&config.mod_package);
    let files = [
        (
            "universal/common/ModClass.java.tmpl",
            format!("common/src/main/java/{pkg_path}/{}.java", config.mod_class),
        ),
        (
            "universal/common/MixinPlugin.java.tmpl",
            format!(
                "common/src/main/java/{pkg_path}/mixin/{}MixinPlugin.java",
                config.mod_class
            ),
        ),
        (
            "multiloader/common/mixins.json.tmpl",
            format!("common/src/main/resources/{}.mixins.json", config.mod_id),
        ),
    ];
    for (template, dest) in files {
        let rendered = render_embedded(env, template, ctx)?;
        plan.add_text(dest, rendered, false);
    }

    Ok(())
}

fn add_version_files(
    config: &ModConfig,
    mc_table: &MinecraftTable,
    plan: &mut FsPlan,
) -> AppResult<()> {
    for version in &config.mc_versions {
        let rendered = match mc_table.get(version) {
            Some(info) => render_version_props(info, config.kind)?,
            None => render_version_props(&mc_table.fallback_for(version), config.kind)?,
        };
        plan.add_text(
            format!("versions/{version}/gradle.properties"),
            rendered,
            false,
        );
    }

    Ok(())
}

fn add_license(
    env: &mut Environment<'_>,
    config: &ModConfig,
    year: u32,
    plan: &mut FsPlan,
) -> AppResult<()> {
    let Some(template) = license_template(&config.mod_license) else {
        return Ok(());
    };
    let license_ctx = context! {
        year => year,
        author => &config.mod_author,
    };
    let rendered = env
        .render_str(template, license_ctx)
        .map_err(|err| AppError::internal(format!("failed to render LICENSE: {err}")))?;
    plan.add_text("LICENSE", rendered, false);
    Ok(())
}

fn add_gradle_wrapper(plan: &mut FsPlan) -> AppResult<()> {
    for (rel, executable) in WRAPPER_FILES {
        let embedded_path = format!("gradle-wrapper/{rel}");
        let file = TEMPLATES_DIR.get_file(&embedded_path).ok_or_else(|| {
            AppError::internal(format!("missing embedded wrapper file: {embedded_path}"))
        })?;
        plan.add_binary(*rel, file.contents().to_vec(), *executable);
    }

    Ok(())
}

pub(crate) fn render_embedded(
    env: &mut Environment<'_>,
    template_path: &str,
    ctx: &Value,
) -> AppResult<String> {
    let file = TEMPLATES_DIR
        .get_file(template_path)
        .ok_or_else(|| AppError::internal(format!("missing embedded template: {template_path}")))?;
    let source = file.contents_utf8().ok_or_else(|| {
        AppError::internal(format!("template is not valid UTF-8: {template_path}"))
    })?;
    env.render_str(source, ctx).map_err(|err| {
        AppError::internal(format!("failed to render template {template_path}: {err}"))
    })
}
