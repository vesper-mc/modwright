use std::io::Write;

use clap::CommandFactory;
use clap_complete::{Shell, generate};

use crate::cli::{Cli, CompletionsArgs};

pub fn generate_completions(shell: Shell, out: &mut dyn Write) {
    let mut cmd = Cli::command();
    generate(shell, &mut cmd, "modwright", out);
}

pub fn run(args: &CompletionsArgs) {
    generate_completions(args.shell, &mut std::io::stdout());
}
