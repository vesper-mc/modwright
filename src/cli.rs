use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::project::{Loader, ModSide, ProjectKind};

pub const LONG_VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " (template schema ", "1", ")");

#[derive(Debug, Parser)]
#[command(
    name = "modwright",
    version = LONG_VERSION,
    about = "Scaffold and maintain multi-version, multi-platform Minecraft mods (26.x+)."
)]
pub struct Cli {
    /// Project root directory (defaults to searching upward for gradle.properties).
    #[arg(long, global = true)]
    pub dir: Option<PathBuf>,

    /// Print planned file operations without writing anything.
    #[arg(long, global = true)]
    pub dry_run: bool,

    /// Accept defaults and skip interactive prompts.
    #[arg(short = 'y', long, global = true)]
    pub yes: bool,

    /// Increase output verbosity.
    #[arg(short = 'v', long, global = true)]
    pub verbose: bool,

    /// Control colored output.
    #[arg(long, global = true, value_enum, default_value_t = ColorChoice::Auto)]
    pub color: ColorChoice,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorChoice {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Scaffold a new Minecraft mod project.
    New(Box<NewArgs>),
    /// Manage supported Minecraft versions.
    Mc(McArgs),
    /// Bump the mod version in gradle.properties.
    Bump(BumpArgs),
    /// Manage supported mod loaders.
    Loader(LoaderArgs),
    /// Check environment and project health.
    Doctor,
    /// Manage mixin classes.
    Mixin(MixinArgs),
    /// Build mod jars via the Gradle wrapper.
    Build(BuildArgs),
    /// Launch the Minecraft client via the Gradle wrapper.
    Run(RunArgs),
    /// Clean Gradle build outputs.
    Clean,
    /// Generate shell completion scripts.
    Completions(CompletionsArgs),
    /// Upgrade tool-owned build scripts and Gradle wrapper to the latest template schema.
    Upgrade(UpgradeArgs),
}

#[derive(Debug, Args)]
pub struct McArgs {
    #[command(subcommand)]
    pub command: McCommand,
}

#[derive(Debug, Subcommand)]
pub enum McCommand {
    /// Add one or more Minecraft versions.
    Add(McAddArgs),
    /// Remove one or more Minecraft versions.
    Remove(McRemoveArgs),
    /// List configured Minecraft versions and overrides.
    List,
    /// Switch the active Stonecutter Minecraft version.
    Switch(McSwitchArgs),
}

#[derive(Debug, Args)]
pub struct McAddArgs {
    /// Minecraft version(s) to add (e.g. 26.5).
    #[arg(required = true)]
    pub versions: Vec<String>,

    /// Allow Minecraft versions not present in the embedded version table.
    #[arg(long)]
    pub allow_unknown_mc: bool,
}

#[derive(Debug, Args)]
pub struct McRemoveArgs {
    /// Minecraft version(s) to remove.
    #[arg(required = true)]
    pub versions: Vec<String>,

    /// Allow removing the active or last version, and skip confirmation.
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, Args)]
pub struct McSwitchArgs {
    /// Minecraft version to make active.
    pub version: String,
}

#[derive(Debug, Args)]
pub struct BumpArgs {
    /// patch, minor, major, or an explicit SemVer (e.g. 1.2.3).
    pub target: String,

    /// Create a git tag v<version>.
    #[arg(long)]
    pub tag: bool,
}

#[derive(Debug, Args)]
pub struct LoaderArgs {
    #[command(subcommand)]
    pub command: LoaderCommand,
}

#[derive(Debug, Subcommand)]
pub enum LoaderCommand {
    /// Add one or more mod loaders.
    Add(LoaderAddArgs),
    /// Remove one or more mod loaders.
    Remove(LoaderRemoveArgs),
    /// List available and enabled mod loaders.
    List,
}

#[derive(Debug, Args)]
pub struct LoaderAddArgs {
    /// Mod loader(s) to add.
    #[arg(required = true, value_enum)]
    pub loaders: Vec<Loader>,
}

#[derive(Debug, Args)]
pub struct LoaderRemoveArgs {
    /// Mod loader(s) to remove.
    #[arg(required = true, value_enum)]
    pub loaders: Vec<Loader>,

    /// Allow removing the last loader, and skip confirmation.
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, Args)]
pub struct MixinArgs {
    #[command(subcommand)]
    pub command: MixinCommand,
}

#[derive(Debug, Subcommand)]
pub enum MixinCommand {
    /// Create a mixin class and register it in mixins.json.
    Add(MixinAddArgs),
}

#[derive(Debug, Args)]
pub struct MixinAddArgs {
    /// Mixin class name (appends "Mixin" if omitted).
    pub name: String,

    /// Fully-qualified target class name (e.g. net.minecraft.client.renderer.GameRenderer).
    #[arg(long)]
    pub target: String,

    /// Register under the "client" array in mixins.json.
    #[arg(long, conflicts_with_all = ["server", "common"])]
    pub client: bool,

    /// Register under the "server" array in mixins.json.
    #[arg(long, conflicts_with_all = ["client", "common"])]
    pub server: bool,

    /// Register under the "mixins" array in mixins.json.
    #[arg(long, conflicts_with_all = ["client", "server"])]
    pub common: bool,
}

#[derive(Debug, Args)]
pub struct BuildArgs {
    /// Build every module and configured Minecraft version.
    #[arg(long, conflicts_with = "version")]
    pub all: bool,

    /// Build a single configured Minecraft version.
    #[arg(long, conflicts_with = "all")]
    pub version: Option<String>,

    /// Copy built jars into dist/.
    #[arg(long)]
    pub collect: bool,
}

#[derive(Debug, Args)]
pub struct RunArgs {
    /// Minecraft version to launch (must be the active version).
    #[arg(long)]
    pub version: Option<String>,

    /// Loader subproject to launch (multiloader projects only).
    #[arg(long, value_enum)]
    pub loader: Option<Loader>,
}

#[derive(Debug, Args)]
pub struct CompletionsArgs {
    /// Target shell for completion script generation.
    #[arg(value_enum)]
    pub shell: clap_complete::Shell,
}

#[derive(Debug, Args)]
pub struct UpgradeArgs {
    /// Check whether an upgrade is available without modifying files.
    #[arg(long)]
    pub check: bool,

    /// Show unified diffs for tool-owned file changes without modifying files.
    #[arg(long)]
    pub diff: bool,

    /// Overwrite locally modified tool-owned files without prompting, or re-render when already current.
    #[arg(long)]
    pub force: bool,
}

#[derive(Debug, Args)]
pub struct NewArgs {
    /// Human-readable mod name (e.g. "Resolution Mod").
    pub name: String,

    /// Mod ID (lowercase, digits, underscores). Derived from name if omitted.
    #[arg(long)]
    pub id: Option<String>,

    /// Maven group ID. Defaults to com.<author-slug>.<id>.
    #[arg(long)]
    pub group: Option<String>,

    /// Java base package. Defaults to --group.
    #[arg(long)]
    pub package: Option<String>,

    /// Initial mod version (SemVer).
    #[arg(long, default_value = "0.1.0")]
    pub version: String,

    /// Mod author (defaults to git config user.name).
    #[arg(long)]
    pub author: Option<String>,

    /// SPDX license identifier (MIT, Apache-2.0, LGPL-3.0-or-later, GPL-3.0-or-later, MPL-2.0, Unlicense).
    #[arg(long, default_value = "MIT")]
    pub license: String,

    /// Short mod description.
    #[arg(long)]
    pub description: Option<String>,

    /// Comma-separated Minecraft versions (e.g. 26.3,26.4).
    #[arg(long, value_delimiter = ',')]
    pub mc: Option<Vec<String>>,

    /// Allow Minecraft versions not present in the embedded version table.
    #[arg(long)]
    pub allow_unknown_mc: bool,

    /// Comma-separated loaders (fabric,neoforge,quilt,forge).
    #[arg(long, value_delimiter = ',')]
    pub loaders: Option<Vec<Loader>>,

    /// Project layout kind.
    #[arg(long, value_enum, default_value_t = ProjectKind::Universal)]
    pub kind: ProjectKind,

    /// Target runtime side.
    #[arg(long, value_enum)]
    pub side: Option<ModSide>,

    /// Target directory to create the project in (defaults to ./<id>).
    #[arg(long)]
    pub path: Option<PathBuf>,

    /// Do not initialize a git repository or create an initial commit.
    #[arg(long)]
    pub no_git: bool,
}
