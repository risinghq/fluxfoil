use std::process::ExitCode;

use clap::Parser;

mod cli;
mod new;
mod run;
mod targets;
mod ui;

use cli::{Cli, Command};

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::New { file } => new::new(&file),
        Command::Run { file, json } => run::run(&file, json),
        Command::Targets => targets::list(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            ui::error(message);
            ExitCode::FAILURE
        }
    }
}
