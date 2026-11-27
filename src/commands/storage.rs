use std::io::{self, BufRead, Write};

use crate::cli::{Provider, StorageCommand};
use crate::error::NimbuxError;
use crate::providers;

pub fn run(
    cmd: StorageCommand,
    provider: Option<Provider>,
    dry_run: bool,
) -> Result<(), NimbuxError> {
    // `ok_or` converts `Option<T>` into `Result<T, E>`; `?` then returns
    // early with the error if there is no provider.
    let provider = providers::for_provider(provider.ok_or(NimbuxError::MissingProvider)?);

    let native = match cmd {
        StorageCommand::List { path, recursive } => {
            // `as_deref` turns `Option<String>` into `Option<&str>` without
            // moving the String out.
            provider.storage_list(path.as_deref(), recursive)?
        }
        StorageCommand::Create { bucket, region } => {
            provider.storage_create(&bucket, region.as_deref())?
        }
        StorageCommand::Delete { bucket, force, yes } => {
            // Build the command first so invalid input fails before we ask.
            let native = provider.storage_delete(&bucket, force)?;
            if !dry_run && !yes {
                let what = if force {
                    format!("bucket `{bucket}` AND ALL ITS CONTENTS")
                } else {
                    format!("bucket `{bucket}`")
                };
                confirm(&format!("Delete {what}?"))?;
            }
            native
        }
    };

    if dry_run {
        println!("{native}");
        Ok(())
    } else {
        native.run()
    }
}

/// Asks a yes/no question on stderr and reads the answer from stdin.
/// Anything other than "y"/"yes" (including EOF, e.g. in a script without
/// `--yes`) counts as "no".
fn confirm(question: &str) -> Result<(), NimbuxError> {
    eprint!("{question} [y/N] ");
    // `eprint!` doesn't add a newline, so flush to make sure the question is
    // shown before we block waiting for input.
    io::stderr().flush().map_err(NimbuxError::Io)?;

    let mut answer = String::new();
    io::stdin()
        .lock()
        .read_line(&mut answer)
        .map_err(NimbuxError::Io)?;

    match answer.trim().to_lowercase().as_str() {
        "y" | "yes" => Ok(()),
        _ => Err(NimbuxError::Aborted),
    }
}
