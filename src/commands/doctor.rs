use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::data::MinecraftTable;
use crate::error::{AppError, AppResult};
use crate::names::{validate_java_package, validate_mod_id, validate_semver};
use crate::project::{
    Loader, ModSide, Project, ProjectKind, TEMPLATE_SCHEMA_VERSION, parse_stonecutter_active,
};
use crate::props::PropsFile;
use crate::template::kinds::loader_metadata_file;
use crate::ui::Ui;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    pub status: CheckStatus,
    pub message: String,
}

impl CheckItem {
    fn ok(message: impl Into<String>) -> Self {
        Self {
            status: CheckStatus::Ok,
            message: message.into(),
        }
    }

    fn warn(message: impl Into<String>) -> Self {
        Self {
            status: CheckStatus::Warn,
            message: message.into(),
        }
    }

    fn fail(message: impl Into<String>) -> Self {
        Self {
            status: CheckStatus::Fail,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PropsValidation {
    pub errors: Vec<String>,
    pub kind: Option<ProjectKind>,
    pub loaders: Vec<Loader>,
    pub mc_versions: Vec<String>,
    pub mc_active: String,
    pub mc_vcs: String,
    pub schema: Option<u32>,
}

pub fn run(dir: Option<&Path>, ui: &Ui) -> AppResult<()> {
    let (root, props) = Project::load_props_only(dir)?;
    let mc_table = MinecraftTable::embedded()?;
    let mut project_failures = 0usize;
    let mut env_failures = 0usize;
    let mut checks = Vec::new();

    println!("Checking project at {}", root.display());

    let validation = validate_project_props(&props);
    if validation.errors.is_empty() {
        checks.push(CheckItem::ok("gradle.properties is valid"));
    } else {
        for err in &validation.errors {
            project_failures += 1;
            checks.push(CheckItem::fail(format!("gradle.properties: {err}")));
        }
    }

    if let Some(check) = check_template_schema(validation.schema) {
        checks.push(check);
    }

    let required_java = required_java_version(&root, &validation.mc_active, &mc_table);
    let (jdk_checks, jdk_failed) = check_jdk(required_java);
    if jdk_failed {
        env_failures += 1;
    }

    checks.extend(jdk_checks);

    let (wrapper_checks, wrapper_failures) = check_gradle_wrapper(&root);
    project_failures += wrapper_failures;
    checks.extend(wrapper_checks);

    let (mc_checks, mc_failures) = check_mc_versions(&root, &validation);
    project_failures += mc_failures;
    checks.extend(mc_checks);

    let (loader_checks, loader_failures) =
        check_loader_metadata(&root, validation.kind, &validation.loaders);
    project_failures += loader_failures;
    checks.extend(loader_checks);

    for check in &checks {
        match check.status {
            CheckStatus::Ok => ui.status_ok(&check.message),
            CheckStatus::Warn => ui.status_warn(&check.message),
            CheckStatus::Fail => ui.status_fail(&check.message),
        }
    }

    if project_failures > 0 {
        return Err(AppError::user(format!(
            "Doctor found {project_failures} project issue(s)."
        )));
    }

    if env_failures > 0 {
        return Err(AppError::env(format!(
            "Doctor found {env_failures} environment issue(s)."
        )));
    }

    Ok(())
}

pub fn validate_project_props(props: &PropsFile) -> PropsValidation {
    let mut errors = Vec::new();
    match non_empty_prop(props, "mod.id") {
        Some(id) => {
            if let Err(err) = validate_mod_id(id) {
                errors.push(err.to_string());
            }
        }
        None => errors.push("Missing 'mod.id'.".to_string()),
    }

    if non_empty_prop(props, "mod.name").is_none() {
        errors.push("Missing 'mod.name'.".to_string());
    }

    for key in ["mod.group", "mod.package"] {
        match non_empty_prop(props, key) {
            Some(pkg) => {
                if let Err(err) = validate_java_package(pkg) {
                    errors.push(format!("{key}: {err}"));
                }
            }
            None => errors.push(format!("Missing '{key}'.")),
        }
    }

    match non_empty_prop(props, "mod.version") {
        Some(version) => {
            if let Err(err) = validate_semver(version) {
                errors.push(err.to_string());
            }
        }
        None => errors.push("Missing 'mod.version'.".to_string()),
    }

    match non_empty_prop(props, "mod.side") {
        Some(side) => {
            if let Err(err) = side.parse::<ModSide>() {
                errors.push(err.to_string());
            }
        }
        None => errors.push("Missing 'mod.side'.".to_string()),
    }

    let kind = match non_empty_prop(props, "modwright.kind") {
        Some(raw) => match raw.parse::<ProjectKind>() {
            Ok(kind) => Some(kind),
            Err(err) => {
                errors.push(err.to_string());
                None
            }
        },
        None => {
            errors.push("Missing 'modwright.kind'.".to_string());
            None
        }
    };

    let loaders = collect_loaders(props, &mut errors);
    let mc_versions = collect_mc_versions(props, &mut errors);
    let mc_active = props
        .get("mc.active")
        .map(str::trim)
        .unwrap_or("")
        .to_string();
    let mc_vcs = props.get("mc.vcs").map(str::trim).unwrap_or("").to_string();
    let schema = props
        .get("modwright.template")
        .map(str::trim)
        .and_then(|raw| raw.parse::<u32>().ok());
    if schema.is_none() {
        errors.push("Invalid or missing 'modwright.template' integer.".to_string());
    }

    PropsValidation {
        errors,
        kind,
        loaders,
        mc_versions,
        mc_active,
        mc_vcs,
        schema,
    }
}

fn non_empty_prop<'a>(props: &'a PropsFile, key: &str) -> Option<&'a str> {
    props.get(key).map(str::trim).filter(|val| !val.is_empty())
}

fn collect_loaders(props: &PropsFile, errors: &mut Vec<String>) -> Vec<Loader> {
    let mut loaders = Vec::new();
    let Some(raw) = non_empty_prop(props, "mod.loaders") else {
        errors.push("Missing 'mod.loaders'.".to_string());
        return loaders;
    };
    for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        match item.parse::<Loader>() {
            Ok(loader) => {
                if !loaders.contains(&loader) {
                    loaders.push(loader);
                }
            }
            Err(err) => errors.push(err.to_string()),
        }
    }

    if loaders.is_empty() {
        errors.push("Key 'mod.loaders' cannot be empty.".to_string());
    }

    loaders
}

fn collect_mc_versions(props: &PropsFile, errors: &mut Vec<String>) -> Vec<String> {
    let mut versions = Vec::new();
    let Some(raw) = non_empty_prop(props, "mc.versions") else {
        errors.push("Missing 'mc.versions'.".to_string());
        return versions;
    };
    for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if !versions.iter().any(|existing| existing == item) {
            versions.push(item.to_string());
        }
    }

    if versions.is_empty() {
        errors.push("Key 'mc.versions' cannot be empty.".to_string());
    }

    versions
}

fn check_template_schema(schema: Option<u32>) -> Option<CheckItem> {
    let schema = schema?;
    if schema == TEMPLATE_SCHEMA_VERSION {
        Some(CheckItem::ok(format!(
            "Template schema is current (v{schema})"
        )))
    } else if schema < TEMPLATE_SCHEMA_VERSION {
        Some(CheckItem::warn(format!(
            "Template schema is outdated (v{schema} < v{TEMPLATE_SCHEMA_VERSION}). Run `modwright upgrade`."
        )))
    } else {
        Some(CheckItem::warn(format!(
            "Template schema v{schema} is newer than this CLI (v{TEMPLATE_SCHEMA_VERSION}). Upgrade your `modwright` CLI."
        )))
    }
}

fn check_jdk(required_java: u32) -> (Vec<CheckItem>, bool) {
    let mut checks = Vec::new();
    let mut found_jdks: Vec<(&str, PathBuf, Option<u32>)> = Vec::new();

    if let Ok(java_home) = std::env::var("JAVA_HOME")
        && !java_home.trim().is_empty()
    {
        let bin = PathBuf::from(java_home.trim())
            .join("bin")
            .join(java_exe_name());
        if bin.is_file() {
            let version = probe_java_major(&bin);
            found_jdks.push(("JAVA_HOME", bin, version));
        } else {
            checks.push(CheckItem::warn(format!(
                "JAVA_HOME is set to '{java_home}', but '{}' does not exist.",
                bin.display()
            )));
        }
    }

    if let Ok(path_java) = which::which("java") {
        let already = found_jdks.iter().any(|(_, path, _)| path == &path_java);
        if !already {
            let version = probe_java_major(&path_java);
            found_jdks.push(("PATH", path_java, version));
        }
    }

    let ok_jdk = found_jdks
        .iter()
        .find(|(_, _, version)| version.is_some_and(|major| major >= required_java));
    if let Some((source, path, Some(major))) = ok_jdk {
        checks.push(CheckItem::ok(format!(
            "JDK {major} found via {source} ({}) — requires Java {required_java}+",
            path.display()
        )));
        return (checks, false);
    }

    if found_jdks.is_empty() {
        checks.push(CheckItem::fail(format!(
            "No JDK found on JAVA_HOME or PATH (requires Java {required_java}+). Install JDK {required_java} and set JAVA_HOME."
        )));
    } else {
        let found_desc = found_jdks
            .iter()
            .map(|(source, path, version)| match version {
                Some(major) => format!("{source}: Java {major} ({})", path.display()),
                None => format!("{source}: unknown version ({})", path.display()),
            })
            .collect::<Vec<_>>()
            .join("; ");
        checks.push(CheckItem::fail(format!(
            "No JDK meets requirement Java {required_java}+ (found {found_desc}). Install JDK {required_java} and point JAVA_HOME to it."
        )));
    }

    (checks, true)
}

fn check_gradle_wrapper(root: &Path) -> (Vec<CheckItem>, usize) {
    let wrapper_files = [
        "gradlew",
        "gradlew.bat",
        "gradle/wrapper/gradle-wrapper.jar",
        "gradle/wrapper/gradle-wrapper.properties",
    ];
    let mut checks = Vec::new();
    let mut failures = 0usize;
    for rel in wrapper_files {
        if !root.join(rel).is_file() {
            failures += 1;
            checks.push(CheckItem::fail(format!(
                "Missing Gradle wrapper file: {rel}"
            )));
        }
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let gradlew = root.join("gradlew");
        if gradlew.is_file()
            && let Ok(meta) = fs::metadata(&gradlew)
            && meta.permissions().mode() & 0o111 == 0
        {
            failures += 1;
            checks.push(CheckItem::fail(
                "gradlew is not executable. Run `chmod +x gradlew`.",
            ));
        }
    }

    if failures == 0 {
        checks.push(CheckItem::ok("Gradle wrapper is present"));
    }

    (checks, failures)
}

fn check_mc_versions(root: &Path, validation: &PropsValidation) -> (Vec<CheckItem>, usize) {
    let mut checks = Vec::new();
    let mut failures = 0usize;
    for version in &validation.mc_versions {
        let path = root
            .join("versions")
            .join(version)
            .join("gradle.properties");
        if !path.is_file() {
            failures += 1;
            checks.push(CheckItem::fail(format!(
                "Missing versions/{version}/gradle.properties for configured MC version '{version}'."
            )));
        }
    }

    let mc_active = validation.mc_active.as_str();
    if !mc_active.is_empty() && !validation.mc_versions.iter().any(|v| v == mc_active) {
        failures += 1;
        checks.push(CheckItem::fail(format!(
            "mc.active '{mc_active}' is not listed in mc.versions ({}).",
            validation.mc_versions.join(", ")
        )));
    }

    let mc_vcs = validation.mc_vcs.as_str();
    if !mc_vcs.is_empty() && !validation.mc_versions.iter().any(|v| v == mc_vcs) {
        failures += 1;
        checks.push(CheckItem::fail(format!(
            "mc.vcs '{mc_vcs}' is not listed in mc.versions ({}).",
            validation.mc_versions.join(", ")
        )));
    }

    let sc_path = root.join("stonecutter.gradle.kts");
    if !sc_path.is_file() {
        failures += 1;
        checks.push(CheckItem::fail("Missing stonecutter.gradle.kts."));
    } else if let Ok(sc_content) = fs::read_to_string(&sc_path) {
        match parse_stonecutter_active(&sc_content) {
            Some(sc_active) if !mc_active.is_empty() && sc_active != mc_active => {
                failures += 1;
                checks.push(CheckItem::fail(format!(
                    "stonecutter active '{sc_active}' does not match mc.active '{mc_active}'. Run `modwright mc switch {mc_active}`."
                )));
            }
            None => {
                failures += 1;
                checks.push(CheckItem::fail(
                    "Could not find `stonecutter active \"<version>\"` in stonecutter.gradle.kts.",
                ));
            }
            _ => {}
        }
    }

    if failures == 0 {
        checks.push(CheckItem::ok(
            "Minecraft versions and Stonecutter config are consistent",
        ));
    }

    (checks, failures)
}

fn check_loader_metadata(
    root: &Path,
    kind: Option<ProjectKind>,
    loaders: &[Loader],
) -> (Vec<CheckItem>, usize) {
    let Some(kind) = kind else {
        return (Vec::new(), 0);
    };
    if loaders.is_empty() {
        return (Vec::new(), 0);
    }

    let mut checks = Vec::new();
    let mut failures = 0usize;
    for loader in loaders {
        if kind == ProjectKind::Multiloader {
            let build_script = format!("{}/build.gradle.kts", loader.as_str());
            if !root.join(&build_script).is_file() {
                failures += 1;
                checks.push(CheckItem::fail(format!(
                    "Missing subproject build script '{build_script}' for enabled loader '{}'.",
                    loader.as_str()
                )));
            }
        }

        let meta = loader_metadata_file(kind, *loader).dest;
        if !root.join(meta).is_file() {
            failures += 1;
            checks.push(CheckItem::fail(format!(
                "Missing metadata file '{meta}' for enabled loader '{}'.",
                loader.as_str()
            )));
        }
    }

    if failures == 0 {
        checks.push(CheckItem::ok(match kind {
            ProjectKind::Universal => "Loader metadata files are present",
            ProjectKind::Multiloader => "Loader subprojects and metadata files are present",
        }));
    }

    (checks, failures)
}

fn required_java_version(root: &Path, mc_active: &str, mc_table: &MinecraftTable) -> u32 {
    if !mc_active.is_empty() {
        let ver_props = root
            .join("versions")
            .join(mc_active)
            .join("gradle.properties");
        if let Ok(content) = fs::read_to_string(ver_props)
            && let Some(raw) = PropsFile::parse(&content).get("mc.java")
            && let Ok(java) = raw.trim().parse::<u32>()
        {
            return java;
        }

        if let Some(info) = mc_table.get(mc_active) {
            return info.java;
        }
    }

    25
}

fn java_exe_name() -> &'static str {
    if cfg!(windows) { "java.exe" } else { "java" }
}

fn probe_java_major(java_bin: &Path) -> Option<u32> {
    let output = Command::new(java_bin).arg("-version").output().ok()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_java_major(&stderr).or_else(|| parse_java_major(&stdout))
}

pub fn parse_java_major(output: &str) -> Option<u32> {
    let start = output.find('"')? + 1;
    let rest = &output[start..];
    let end = rest.find('"')?;
    let version = &rest[..end];
    let mut parts = version.split(['.', '-', '_', '+']);
    let first = parts.next()?.parse::<u32>().ok()?;
    if first == 1 {
        parts.next()?.parse::<u32>().ok()
    } else {
        Some(first)
    }
}
