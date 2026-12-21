use std::collections::BTreeMap;
use std::path::PathBuf;

use minijinja::Environment;

use crate::data::MinecraftTable;
use crate::error::{AppError, AppResult};
use crate::project::{ModConfig, ProjectKind};
use crate::template::kinds::multiloader_build_script;
use crate::template::{TEMPLATES_DIR, WRAPPER_FILES, build_project_context, render_embedded};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedFileSpec {
    pub path: &'static str,
    pub is_binary: bool,
    pub executable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnedContent {
    Text { content: String, executable: bool },
    Binary { bytes: Vec<u8>, executable: bool },
}

impl OwnedContent {
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text { content, .. } => Some(content.as_str()),
            Self::Binary { .. } => None,
        }
    }
}

pub const UNIVERSAL_OWNED_V1: &[OwnedFileSpec] = &[
    OwnedFileSpec {
        path: "settings.gradle.kts",
        is_binary: false,
        executable: false,
    },
    OwnedFileSpec {
        path: "stonecutter.gradle.kts",
        is_binary: false,
        executable: false,
    },
    OwnedFileSpec {
        path: "build.gradle.kts",
        is_binary: false,
        executable: false,
    },
    OwnedFileSpec {
        path: "common/build.gradle.kts",
        is_binary: false,
        executable: false,
    },
    OwnedFileSpec {
        path: "gradlew",
        is_binary: true,
        executable: true,
    },
    OwnedFileSpec {
        path: "gradlew.bat",
        is_binary: true,
        executable: false,
    },
    OwnedFileSpec {
        path: "gradle/wrapper/gradle-wrapper.jar",
        is_binary: true,
        executable: false,
    },
    OwnedFileSpec {
        path: "gradle/wrapper/gradle-wrapper.properties",
        is_binary: true,
        executable: false,
    },
];

const UNIVERSAL_TEXT_TEMPLATES_V1: &[(&str, &str)] = &[
    ("universal/settings.gradle.kts.tmpl", "settings.gradle.kts"),
    (
        "universal/stonecutter.gradle.kts.tmpl",
        "stonecutter.gradle.kts",
    ),
    ("universal/build.gradle.kts.tmpl", "build.gradle.kts"),
    (
        "universal/common/build.gradle.kts.tmpl",
        "common/build.gradle.kts",
    ),
];

pub const MULTILOADER_BASE_OWNED_V1: &[OwnedFileSpec] = UNIVERSAL_OWNED_V1;

const MULTILOADER_TEXT_TEMPLATES_V1: &[(&str, &str)] = &[
    (
        "multiloader/settings.gradle.kts.tmpl",
        "settings.gradle.kts",
    ),
    (
        "multiloader/stonecutter.gradle.kts.tmpl",
        "stonecutter.gradle.kts",
    ),
    ("multiloader/build.gradle.kts.tmpl", "build.gradle.kts"),
    (
        "universal/common/build.gradle.kts.tmpl",
        "common/build.gradle.kts",
    ),
];

pub fn owned_files(kind: ProjectKind, schema: u32) -> AppResult<&'static [OwnedFileSpec]> {
    match (kind, schema) {
        (ProjectKind::Universal, 1) => Ok(UNIVERSAL_OWNED_V1),
        (ProjectKind::Multiloader, 1) => Ok(MULTILOADER_BASE_OWNED_V1),
        (_, other) => Err(AppError::user(format!(
            "Unsupported template schema version {other}."
        ))),
    }
}

pub fn render_owned_files(
    config: &ModConfig,
    mc_table: &MinecraftTable,
    schema: u32,
) -> AppResult<BTreeMap<PathBuf, OwnedContent>> {
    owned_files(config.kind, schema)?;
    let mut env = Environment::new();
    let ctx = build_project_context(config, mc_table);
    let mut files = BTreeMap::new();

    let templates = match config.kind {
        ProjectKind::Universal => UNIVERSAL_TEXT_TEMPLATES_V1,
        ProjectKind::Multiloader => MULTILOADER_TEXT_TEMPLATES_V1,
    };
    for (template_path, dest) in templates {
        let rendered = render_embedded(&mut env, template_path, &ctx)?.replace("\r\n", "\n");
        files.insert(
            PathBuf::from(dest),
            OwnedContent::Text {
                content: rendered,
                executable: false,
            },
        );
    }

    if config.kind == ProjectKind::Multiloader {
        for loader in &config.loaders {
            let build_file = multiloader_build_script(*loader);
            let rendered =
                render_embedded(&mut env, build_file.template, &ctx)?.replace("\r\n", "\n");
            files.insert(
                PathBuf::from(build_file.dest),
                OwnedContent::Text {
                    content: rendered,
                    executable: false,
                },
            );
        }
    }

    for (rel, executable) in WRAPPER_FILES {
        let embedded_path = format!("gradle-wrapper/{rel}");
        let file = TEMPLATES_DIR.get_file(&embedded_path).ok_or_else(|| {
            AppError::internal(format!("missing embedded wrapper file: {embedded_path}"))
        })?;
        files.insert(
            PathBuf::from(rel),
            OwnedContent::Binary {
                bytes: file.contents().to_vec(),
                executable: *executable,
            },
        );
    }

    Ok(files)
}
