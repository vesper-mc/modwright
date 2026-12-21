use crate::project::{Loader, ProjectKind};

pub struct TemplateFile {
    pub template: &'static str,
    pub dest: &'static str,
}

pub const UNIVERSAL_FILES: &[TemplateFile] = &[
    TemplateFile {
        template: "universal/gradle.properties.tmpl",
        dest: "gradle.properties",
    },
    TemplateFile {
        template: "universal/settings.gradle.kts.tmpl",
        dest: "settings.gradle.kts",
    },
    TemplateFile {
        template: "universal/stonecutter.gradle.kts.tmpl",
        dest: "stonecutter.gradle.kts",
    },
    TemplateFile {
        template: "universal/build.gradle.kts.tmpl",
        dest: "build.gradle.kts",
    },
    TemplateFile {
        template: "universal/common/build.gradle.kts.tmpl",
        dest: "common/build.gradle.kts",
    },
    TemplateFile {
        template: "universal/gitignore.tmpl",
        dest: ".gitignore",
    },
    TemplateFile {
        template: "universal/README.md.tmpl",
        dest: "README.md",
    },
];

pub const MULTILOADER_FILES: &[TemplateFile] = &[
    TemplateFile {
        template: "multiloader/gradle.properties.tmpl",
        dest: "gradle.properties",
    },
    TemplateFile {
        template: "multiloader/settings.gradle.kts.tmpl",
        dest: "settings.gradle.kts",
    },
    TemplateFile {
        template: "multiloader/stonecutter.gradle.kts.tmpl",
        dest: "stonecutter.gradle.kts",
    },
    TemplateFile {
        template: "multiloader/build.gradle.kts.tmpl",
        dest: "build.gradle.kts",
    },
    TemplateFile {
        template: "universal/common/build.gradle.kts.tmpl",
        dest: "common/build.gradle.kts",
    },
    TemplateFile {
        template: "universal/gitignore.tmpl",
        dest: ".gitignore",
    },
    TemplateFile {
        template: "multiloader/README.md.tmpl",
        dest: "README.md",
    },
];

pub fn loader_metadata_file(kind: ProjectKind, loader: Loader) -> TemplateFile {
    match (kind, loader) {
        (ProjectKind::Universal, Loader::Fabric) => TemplateFile {
            template: "loaders/fabric/fabric.mod.json.tmpl",
            dest: "src/main/resources/fabric.mod.json",
        },
        (ProjectKind::Universal, Loader::Quilt) => TemplateFile {
            template: "loaders/quilt/quilt.mod.json.tmpl",
            dest: "src/main/resources/quilt.mod.json",
        },
        (ProjectKind::Universal, Loader::Neoforge) => TemplateFile {
            template: "loaders/neoforge/neoforge.mods.toml.tmpl",
            dest: "src/main/resources/META-INF/neoforge.mods.toml",
        },
        (ProjectKind::Universal, Loader::Forge) => TemplateFile {
            template: "loaders/forge/mods.toml.tmpl",
            dest: "src/main/resources/META-INF/mods.toml",
        },
        (ProjectKind::Multiloader, Loader::Fabric) => TemplateFile {
            template: "multiloader/fabric/fabric.mod.json.tmpl",
            dest: "fabric/src/main/resources/fabric.mod.json",
        },
        (ProjectKind::Multiloader, Loader::Quilt) => TemplateFile {
            template: "loaders/quilt/quilt.mod.json.tmpl",
            dest: "quilt/src/main/resources/quilt.mod.json",
        },
        (ProjectKind::Multiloader, Loader::Neoforge) => TemplateFile {
            template: "loaders/neoforge/neoforge.mods.toml.tmpl",
            dest: "neoforge/src/main/resources/META-INF/neoforge.mods.toml",
        },
        (ProjectKind::Multiloader, Loader::Forge) => TemplateFile {
            template: "loaders/forge/mods.toml.tmpl",
            dest: "forge/src/main/resources/META-INF/mods.toml",
        },
    }
}

pub fn multiloader_build_script(loader: Loader) -> TemplateFile {
    match loader {
        Loader::Fabric => TemplateFile {
            template: "multiloader/fabric/build.gradle.kts.tmpl",
            dest: "fabric/build.gradle.kts",
        },
        Loader::Quilt => TemplateFile {
            template: "multiloader/quilt/build.gradle.kts.tmpl",
            dest: "quilt/build.gradle.kts",
        },
        Loader::Neoforge => TemplateFile {
            template: "multiloader/neoforge/build.gradle.kts.tmpl",
            dest: "neoforge/build.gradle.kts",
        },
        Loader::Forge => TemplateFile {
            template: "multiloader/forge/build.gradle.kts.tmpl",
            dest: "forge/build.gradle.kts",
        },
    }
}

pub fn multiloader_entrypoint(loader: Loader) -> (&'static str, &'static str) {
    match loader {
        Loader::Fabric => ("multiloader/fabric/FabricEntrypoint.java.tmpl", "Fabric"),
        Loader::Quilt => ("multiloader/quilt/QuiltEntrypoint.java.tmpl", "Quilt"),
        Loader::Neoforge => (
            "multiloader/neoforge/NeoForgeEntrypoint.java.tmpl",
            "NeoForge",
        ),
        Loader::Forge => ("multiloader/forge/ForgeEntrypoint.java.tmpl", "Forge"),
    }
}
