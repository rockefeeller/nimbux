mod cli;
mod commands;
mod error;
mod exec;
mod providers;

use std::process::ExitCode;

use clap::Parser;
use cli::{Cli, Command};
use error::NimbuxError;

fn main() -> ExitCode {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::Compute(cmd) => commands::compute::run(cmd, cli.provider),
        Command::Storage(cmd) => commands::storage::run(cmd, cli.provider, cli.dry_run),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        // The native CLI already printed its own error to stderr, so we only
        // forward its exit code (useful in scripts).
        Err(NimbuxError::CommandFailed {
            code: Some(code), ..
        }) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(err) => {
            eprintln!("nimbux: {err}");
            ExitCode::FAILURE
        }
    }
}
