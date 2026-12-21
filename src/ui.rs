use std::io::IsTerminal;
use std::path::Path;

use console::Style;
use dialoguer::{Confirm, Input, Select};

use crate::cli::ColorChoice;
use crate::error::{AppError, AppResult};
use crate::project::ModSide;

#[derive(Debug, Clone, Copy)]
pub struct Ui {
    yes: bool,
    color: bool,
    verbose: bool,
}

impl Ui {
    pub fn new(yes: bool, choice: ColorChoice, verbose: bool) -> Self {
        let color = match choice {
            ColorChoice::Always => true,
            ColorChoice::Never => false,
            ColorChoice::Auto => std::io::stderr().is_terminal(),
        };
        Self {
            yes,
            color,
            verbose,
        }
    }

    pub fn is_verbose(&self) -> bool {
        self.verbose
    }

    pub fn is_interactive(&self) -> bool {
        !self.yes && std::io::stdin().is_terminal()
    }

    pub fn prompt_text(&self, prompt: &str, default: &str) -> AppResult<String> {
        if !self.is_interactive() {
            return Ok(default.to_string());
        }

        Input::<String>::new()
            .with_prompt(prompt)
            .default(default.to_string())
            .interact_text()
            .map_err(|err| AppError::internal(format!("prompt failed: {err}")))
    }

    pub fn prompt_side(&self, default: ModSide) -> AppResult<ModSide> {
        if !self.is_interactive() {
            return Ok(default);
        }

        let items = ["client", "server", "both"];
        let default_idx = match default {
            ModSide::Client => 0,
            ModSide::Server => 1,
            ModSide::Both => 2,
        };
        let selection = Select::new()
            .with_prompt("Target side")
            .items(items)
            .default(default_idx)
            .interact()
            .map_err(|err| AppError::internal(format!("prompt failed: {err}")))?;
        Ok(match selection {
            0 => ModSide::Client,
            1 => ModSide::Server,
            _ => ModSide::Both,
        })
    }

    pub fn warn(&self, message: &str) {
        if self.color {
            let style = Style::new().yellow().bold();
            eprintln!("{} {message}", style.apply_to("warning:"));
        } else {
            eprintln!("warning: {message}");
        }
    }

    pub fn info(&self, message: &str) {
        if self.color {
            let style = Style::new().green().bold();
            println!("{} {message}", style.apply_to("✓"));
        } else {
            println!("{message}");
        }
    }

    pub fn verbose(&self, message: &str) {
        if !self.verbose {
            return;
        }

        if self.color {
            let style = Style::new().dim();
            eprintln!("{}", style.apply_to(message));
        } else {
            eprintln!("{message}");
        }
    }

    pub fn confirm(&self, prompt: &str, default: bool) -> AppResult<bool> {
        if self.yes {
            return Ok(true);
        }

        if !std::io::stdin().is_terminal() {
            return Err(AppError::user(
                "Confirmation required; pass -y/--yes or --force in non-interactive mode.",
            ));
        }

        Confirm::new()
            .with_prompt(prompt)
            .default(default)
            .interact()
            .map_err(|err| AppError::internal(format!("prompt failed: {err}")))
    }

    pub fn status_ok(&self, message: &str) {
        if self.color {
            let style = Style::new().green().bold();
            println!("{} {message}", style.apply_to("✓"));
        } else {
            println!("[ok] {message}");
        }
    }

    pub fn status_warn(&self, message: &str) {
        if self.color {
            let style = Style::new().yellow().bold();
            println!("{} {message}", style.apply_to("!"));
        } else {
            println!("[warn] {message}");
        }
    }

    pub fn status_fail(&self, message: &str) {
        if self.color {
            let style = Style::new().red().bold();
            println!("{} {message}", style.apply_to("✗"));
        } else {
            println!("[fail] {message}");
        }
    }

    pub fn print_dry_run(&self, heading: &str, root: &Path, lines: &[String]) {
        println!("{heading} {}:", root.display());
        for line in lines {
            println!("  {line}");
        }
    }

    pub fn print_diff(&self, diff: &str) {
        if !self.color {
            print!("{diff}");
            return;
        }

        let bold = Style::new().bold();
        let cyan = Style::new().cyan();
        let green = Style::new().green();
        let red = Style::new().red();
        for line in diff.lines() {
            if line.starts_with("+++ ") || line.starts_with("--- ") {
                println!("{}", bold.apply_to(line));
            } else if line.starts_with("@@ ") {
                println!("{}", cyan.apply_to(line));
            } else if line.starts_with('+') {
                println!("{}", green.apply_to(line));
            } else if line.starts_with('-') {
                println!("{}", red.apply_to(line));
            } else {
                println!("{line}");
            }
        }
    }
}
