use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};
use crate::names::{derive_class_name, validate_java_package, validate_mod_id, validate_semver};
use crate::props::{PropsFile, split_lines_with_endings};

pub const TEMPLATE_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_STONECUTTER_VERSION: &str = "0.9.6";
pub const DEFAULT_VANILLAGRADLE_VERSION: &str = "0.3.2";
pub const DEFAULT_MIXIN_VERSION: &str = "0.8.7";
pub const DEFAULT_FABRIC_LOOM_VERSION: &str = "1.15.5";
pub const DEFAULT_MODDEV_VERSION: &str = "2.0.151";

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectKind {
    Universal,
    Multiloader,
}

impl ProjectKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Universal => "universal",
            Self::Multiloader => "multiloader",
        }
    }
}

impl FromStr for ProjectKind {
    type Err = AppError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "universal" => Ok(Self::Universal),
            "multiloader" => Ok(Self::Multiloader),
            other => Err(AppError::user(format!(
                "Invalid project kind '{other}': expected 'universal' or 'multiloader'."
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModSide {
    Client,
    Server,
    Both,
}

impl ModSide {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Client => "client",
            Self::Server => "server",
            Self::Both => "both",
        }
    }

    pub fn fabric_env(self) -> &'static str {
        match self {
            Self::Client => "client",
            Self::Server => "server",
            Self::Both => "*",
        }
    }

    pub fn quilt_env(self) -> &'static str {
        match self {
            Self::Client => "client",
            Self::Server => "dedicated_server",
            Self::Both => "*",
        }
    }

    pub fn forge_side(self) -> &'static str {
        match self {
            Self::Client => "CLIENT",
            Self::Server => "SERVER",
            Self::Both => "BOTH",
        }
    }
}

impl FromStr for ModSide {
    type Err = AppError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "client" => Ok(Self::Client),
            "server" => Ok(Self::Server),
            "both" => Ok(Self::Both),
            other => Err(AppError::user(format!(
                "Invalid mod side '{other}': expected 'client', 'server', or 'both'."
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Loader {
    Fabric,
    Neoforge,
    Quilt,
    Forge,
}

impl Loader {
    pub const ALL: &'static [Self] = &[Self::Fabric, Self::Neoforge, Self::Quilt, Self::Forge];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fabric => "fabric",
            Self::Neoforge => "neoforge",
            Self::Quilt => "quilt",
            Self::Forge => "forge",
        }
    }

    pub fn defaults() -> Vec<Self> {
        vec![Self::Fabric, Self::Neoforge]
    }
}

impl FromStr for Loader {
    type Err = AppError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "fabric" => Ok(Self::Fabric),
            "neoforge" => Ok(Self::Neoforge),
            "quilt" => Ok(Self::Quilt),
            "forge" => Ok(Self::Forge),
            other => Err(AppError::user(format!(
                "Invalid loader '{other}': expected one of fabric, neoforge, quilt, forge."
            ))),
        }
    }
}

pub fn join_loaders(loaders: &[Loader], separator: &str) -> String {
    loaders
        .iter()
        .map(|loader| loader.as_str())
        .collect::<Vec<_>>()
        .join(separator)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModConfig {
    pub mod_id: String,
    pub mod_name: String,
    pub mod_class: String,
    pub mod_group: String,
    pub mod_package: String,
    pub mod_version: String,
    pub mod_author: String,
    pub mod_license: String,
    pub mod_description: String,
    pub mod_side: ModSide,
    pub kind: ProjectKind,
    pub loaders: Vec<Loader>,
    pub mc_versions: Vec<String>,
    pub mc_active: String,
    pub mc_vcs: String,
    pub version_stonecutter: String,
    pub version_vanillagradle: String,
    pub version_mixin: String,
    pub version_fabric_loom: String,
    pub version_moddev: String,
}

#[derive(Debug, Clone)]
pub struct Project {
    pub root: PathBuf,
    pub props: PropsFile,
    pub config: ModConfig,
    pub template_schema: u32,
}

impl Project {
    pub fn discover_root(dir: Option<&Path>) -> AppResult<PathBuf> {
        if let Some(path) = dir {
            if is_modwright_root(path) {
                return Ok(path.to_path_buf());
            }

            return Err(AppError::user(format!(
                "Directory '{}' is not a modwright project (missing gradle.properties with modwright.template).",
                path.display()
            )));
        }

        let cwd = std::env::current_dir().map_err(|err| {
            AppError::env(format!(
                "Could not determine current working directory: {err}"
            ))
        })?;
        for ancestor in cwd.ancestors() {
            if is_modwright_root(ancestor) {
                return Ok(ancestor.to_path_buf());
            }
        }

        Err(AppError::user(
            "Not inside a modwright project (no gradle.properties with modwright.template found). Pass --dir <path>.",
        ))
    }

    pub fn load_props_only(dir: Option<&Path>) -> AppResult<(PathBuf, PropsFile)> {
        let root = Self::discover_root(dir)?;
        let props_path = root.join("gradle.properties");
        let content = fs::read_to_string(&props_path).map_err(|err| {
            AppError::user(format!("Failed to read '{}': {err}", props_path.display()))
        })?;
        Ok((root, PropsFile::parse(&content)))
    }

    pub fn load(dir: Option<&Path>) -> AppResult<Self> {
        let (root, props) = Self::load_props_only(dir)?;
        Self::from_props(root, props)
    }

    pub fn from_props(root: PathBuf, props: PropsFile) -> AppResult<Self> {
        let required = |key: &str| -> AppResult<String> {
            props
                .get(key)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    AppError::user(format!(
                        "Missing required key '{key}' in gradle.properties."
                    ))
                })
        };

        let template_raw = required("modwright.template")?;
        let template_schema = template_raw.parse::<u32>().map_err(|_| {
            AppError::user(format!(
                "Invalid 'modwright.template' value '{template_raw}': expected a positive integer."
            ))
        })?;
        let kind: ProjectKind = required("modwright.kind")?.parse()?;
        let mod_id = required("mod.id")?;
        validate_mod_id(&mod_id)?;
        let mod_name = required("mod.name")?;
        let mod_class = derive_class_name(&mod_name);

        let mod_group = required("mod.group")?;
        validate_java_package(&mod_group)?;
        let mod_package = required("mod.package")?;
        validate_java_package(&mod_package)?;
        let mod_version = required("mod.version")?;
        validate_semver(&mod_version)?;
        let mod_author = props.get("mod.author").unwrap_or("").trim().to_string();
        let mod_license = props.get("mod.license").unwrap_or("").trim().to_string();
        let mod_description = props
            .get("mod.description")
            .unwrap_or("")
            .trim()
            .to_string();
        let mod_side: ModSide = required("mod.side")?.parse()?;

        let loaders = parse_loaders(&required("mod.loaders")?)?;
        let mc_versions = parse_mc_versions(&required("mc.versions")?)?;
        let mc_active = props.get("mc.active").unwrap_or("").trim().to_string();
        let mc_vcs = props.get("mc.vcs").unwrap_or("").trim().to_string();
        let version_stonecutter = required("version.stonecutter")?;
        let version_vanillagradle = required("version.vanillagradle")?;
        let version_mixin = required("version.mixin")?;
        let version_fabric_loom =
            optional_with_default(&props, "version.fabric_loom", DEFAULT_FABRIC_LOOM_VERSION);
        let version_moddev =
            optional_with_default(&props, "version.moddev", DEFAULT_MODDEV_VERSION);

        let config = ModConfig {
            mod_id,
            mod_name,
            mod_class,
            mod_group,
            mod_package,
            mod_version,
            mod_author,
            mod_license,
            mod_description,
            mod_side,
            kind,
            loaders,
            mc_versions,
            mc_active,
            mc_vcs,
            version_stonecutter,
            version_vanillagradle,
            version_mixin,
            version_fabric_loom,
            version_moddev,
        };

        Ok(Self {
            root,
            props,
            config,
            template_schema,
        })
    }
}

fn optional_with_default(props: &PropsFile, key: &str, default: &str) -> String {
    props
        .get(key)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(default)
        .to_string()
}

fn parse_loaders(raw: &str) -> AppResult<Vec<Loader>> {
    let mut loaders = Vec::new();
    for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let loader: Loader = item.parse()?;
        if !loaders.contains(&loader) {
            loaders.push(loader);
        }
    }

    if loaders.is_empty() {
        return Err(AppError::user(
            "Key 'mod.loaders' in gradle.properties cannot be empty.",
        ));
    }

    Ok(loaders)
}

fn parse_mc_versions(raw: &str) -> AppResult<Vec<String>> {
    let mut versions = Vec::new();
    for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if !versions.iter().any(|existing| existing == item) {
            versions.push(item.to_string());
        }
    }

    if versions.is_empty() {
        return Err(AppError::user(
            "Key 'mc.versions' in gradle.properties cannot be empty.",
        ));
    }

    Ok(versions)
}

fn is_modwright_root(dir: &Path) -> bool {
    let props_path = dir.join("gradle.properties");
    if !props_path.is_file() {
        return false;
    }

    let Ok(content) = fs::read_to_string(&props_path) else {
        return false;
    };
    PropsFile::parse(&content)
        .get("modwright.template")
        .is_some()
}

pub fn parse_stonecutter_active(content: &str) -> Option<String> {
    content.lines().find_map(|line| {
        line.trim()
            .strip_prefix("stonecutter active \"")
            .and_then(|rest| rest.strip_suffix('"'))
            .map(ToString::to_string)
    })
}

pub fn replace_stonecutter_active(content: &str, new_ver: &str) -> AppResult<String> {
    let mut out = String::with_capacity(content.len() + 8);
    let mut matches = 0usize;
    for (line, ending) in split_lines_with_endings(content) {
        let trimmed_start = line.trim_start();
        let indent = &line[..line.len() - trimmed_start.len()];
        let trimmed = trimmed_start.trim_end();
        if let Some(rest) = trimmed.strip_prefix("stonecutter active \"")
            && rest.ends_with('"')
        {
            matches += 1;
            out.push_str(indent);
            out.push_str("stonecutter active \"");
            out.push_str(new_ver);
            out.push('"');
            out.push_str(ending);
        } else {
            out.push_str(line);
            out.push_str(ending);
        }
    }

    match matches {
        1 => Ok(out),
        0 => Err(AppError::user(
            "Could not find a 'stonecutter active \"<version>\"' line in stonecutter.gradle.kts.",
        )),
        count => Err(AppError::user(format!(
            "Found {count} 'stonecutter active \"<version>\"' lines in stonecutter.gradle.kts; expected exactly 1."
        ))),
    }
}
