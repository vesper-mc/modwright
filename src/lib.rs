use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::ui::Ui;

pub mod cli;
pub mod commands;
pub mod data;
pub mod diff;
pub mod error;
pub mod fsops;
pub mod gradle;
pub mod mixins_json;
pub mod names;
pub mod project;
pub mod props;
pub mod template;
pub mod ui;

pub fn run() -> ExitCode {
    let cli = Cli::parse();
    let ui = Ui::new(cli.yes, cli.color, cli.verbose);
    let result = match cli.command {
        Command::New(args) => commands::new::run(*args, cli.dry_run, &ui),
        Command::Mc(args) => commands::mc::run(args, cli.dir.as_deref(), cli.dry_run, &ui),
        Command::Bump(args) => commands::bump::run(&args, cli.dir.as_deref(), cli.dry_run, &ui),
        Command::Loader(args) => commands::loader::run(args, cli.dir.as_deref(), cli.dry_run, &ui),
        Command::Doctor => commands::doctor::run(cli.dir.as_deref(), &ui),
        Command::Mixin(args) => commands::mixin::run(args, cli.dir.as_deref(), cli.dry_run, &ui),
        Command::Build(args) => {
            commands::build::run_build(&args, cli.dir.as_deref(), cli.dry_run, &ui)
        }
        Command::Run(args) => {
            commands::build::run_client(&args, cli.dir.as_deref(), cli.dry_run, &ui)
        }
        Command::Clean => commands::build::run_clean(cli.dir.as_deref(), cli.dry_run, &ui),
        Command::Completions(args) => {
            commands::completions::run(&args);
            Ok(())
        }
        Command::Upgrade(args) => {
            commands::upgrade::run(&args, cli.dir.as_deref(), cli.dry_run, &ui)
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}
