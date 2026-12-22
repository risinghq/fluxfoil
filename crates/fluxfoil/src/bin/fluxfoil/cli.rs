use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Neutron flux of an irradiation position from activated monitors and their
/// gamma spectra.
#[derive(Parser)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Write an input file to fill in
    New {
        #[arg(default_value = "irradiation.toml")]
        file: PathBuf,
    },
    /// Evaluate an input file and its spectra
    Run {
        #[arg(default_value = "irradiation.toml")]
        file: PathBuf,
        /// Print the results as JSON
        #[arg(long)]
        json: bool,
    },
    /// List the monitors in the nuclear data catalogue
    Targets,
}
