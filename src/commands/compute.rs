use crate::cli::{ComputeCommand, Provider};
use crate::error::NimbuxError;

pub fn run(cmd: ComputeCommand, provider: Option<Provider>) -> Result<(), NimbuxError> {
    match cmd {
        ComputeCommand::List => list(provider),
    }
}

fn list(provider: Option<Provider>) -> Result<(), NimbuxError> {
    println!("compute list (provider: {provider:?}) — not implemented yet");
    Ok(())
}
