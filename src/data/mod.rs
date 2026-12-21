use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::project::Loader;

const MINECRAFT_TOML: &str = include_str!("../../data/minecraft.toml");
const LOADERS_TOML: &str = include_str!("../../data/loaders.toml");

const LICENSE_MIT: &str = include_str!("../../data/licenses/MIT.tmpl");
const LICENSE_APACHE: &str = include_str!("../../data/licenses/Apache-2.0.tmpl");
const LICENSE_LGPL: &str = include_str!("../../data/licenses/LGPL-3.0-or-later.tmpl");
const LICENSE_GPL: &str = include_str!("../../data/licenses/GPL-3.0-or-later.tmpl");
const LICENSE_MPL: &str = include_str!("../../data/licenses/MPL-2.0.tmpl");
const LICENSE_UNLICENSE: &str = include_str!("../../data/licenses/Unlicense.tmpl");

#[derive(Debug, Clone, Deserialize)]
pub struct MinecraftTable {
    pub default_versions: Vec<String>,
    pub versions: BTreeMap<String, McVersionInfo>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct McVersionInfo {
    pub java: u32,
    pub mixin_compat: String,
    pub fabric_loader_min: String,
    pub quilt_loader_min: String,
    pub neoforge: String,
    pub next: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoadersTable {
    pub loaders: BTreeMap<String, LoaderInfo>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoaderInfo {
    pub display_name: String,
    #[serde(default)]
    pub support: BTreeMap<String, LoaderSupport>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoaderSupport {
    pub status: SupportStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SupportStatus {
    Supported,
    Experimental,
    Unsupported,
}

impl MinecraftTable {
    pub fn embedded() -> AppResult<Self> {
        toml::from_str(MINECRAFT_TOML)
            .map_err(|err| AppError::internal(format!("invalid embedded minecraft.toml: {err}")))
    }

    pub fn get(&self, version: &str) -> Option<&McVersionInfo> {
        self.versions.get(version)
    }

    pub fn fallback_for(&self, version: &str) -> McVersionInfo {
        McVersionInfo {
            java: 25,
            mixin_compat: "JAVA_25".to_string(),
            fabric_loader_min: "0.19.5".to_string(),
            quilt_loader_min: "0.26.0".to_string(),
            neoforge: neoforge_version_guess(version),
            next: next_mc_version_guess(version),
        }
    }
}

impl LoadersTable {
    pub fn embedded() -> AppResult<Self> {
        toml::from_str(LOADERS_TOML)
            .map_err(|err| AppError::internal(format!("invalid embedded loaders.toml: {err}")))
    }

    pub fn get(&self, loader: Loader) -> Option<&LoaderInfo> {
        self.loaders.get(loader.as_str())
    }
}

pub fn license_template(spdx: &str) -> Option<&'static str> {
    match spdx.trim().to_ascii_lowercase().as_str() {
        "mit" => Some(LICENSE_MIT),
        "apache-2.0" | "apache2" => Some(LICENSE_APACHE),
        "lgpl-3.0-or-later" | "lgpl-3.0" => Some(LICENSE_LGPL),
        "gpl-3.0-or-later" | "gpl-3.0" => Some(LICENSE_GPL),
        "mpl-2.0" => Some(LICENSE_MPL),
        "unlicense" => Some(LICENSE_UNLICENSE),
        _ => None,
    }
}

pub fn compare_mc_versions(a: &str, b: &str) -> Ordering {
    let parse_numbers = |version: &str| -> Vec<u64> {
        version
            .split(['.', '-'])
            .filter_map(|part| part.parse::<u64>().ok())
            .collect()
    };
    parse_numbers(a)
        .cmp(&parse_numbers(b))
        .then_with(|| a.cmp(b))
}

fn next_mc_version_guess(version: &str) -> String {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() >= 2
        && let Ok(minor) = parts[1].parse::<u32>()
    {
        return format!("{}.{}", parts[0], minor + 1);
    }

    format!("{version}.1")
}

fn neoforge_version_guess(version: &str) -> String {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() >= 3 {
        format!("{}.{}.{}.0-beta", parts[0], parts[1], parts[2])
    } else if parts.len() == 2 {
        format!("{}.{}.0.0-beta", parts[0], parts[1])
    } else {
        format!("{version}.0.0-beta")
    }
}

pub fn loader_support_warnings(
    loaders: &[Loader],
    mc_versions: &[String],
    table: &LoadersTable,
) -> Vec<String> {
    let mut warnings = Vec::new();
    for loader in loaders {
        let Some(info) = table.get(*loader) else {
            continue;
        };
        for version in mc_versions {
            let Some(support) = info.support.get(version) else {
                continue;
            };
            match support.status {
                SupportStatus::Supported => {}
                SupportStatus::Experimental => {
                    let note = support.note.as_deref().unwrap_or("experimental support");
                    warnings.push(format!("{} on {version}: {note}", info.display_name));
                }
                SupportStatus::Unsupported => {
                    let note = support.note.as_deref().unwrap_or("unsupported");
                    warnings.push(format!(
                        "{} on {version} is unsupported: {note}",
                        info.display_name
                    ));
                }
            }
        }
    }

    warnings
}
