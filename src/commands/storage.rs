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
    };

    if dry_run {
        println!("{native}");
        Ok(())
    } else {
        native.run()
    }
}
