use super::{CloudProvider, StoragePath};
use crate::error::NimbuxError;
use crate::exec::CliCommand;

/// Azure, via the `az` CLI. Uses the active subscription (`az account show`).
///
/// Azure storage has one more level than S3/GCS:
///
/// ```text
/// storage account  ->  container  ->  blob
/// (≈ namespace)        (≈ bucket)     (≈ object)
/// ```
///
/// so a nimbux path for Azure is `account[/container[/prefix]]`.
pub struct Azure;

/// Compact columns for `az storage account list` (the default table is wide).
const ACCOUNT_QUERY: &str =
    "[].{Name:name, ResourceGroup:resourceGroup, Location:location, Kind:kind}";

impl CloudProvider for Azure {
    /// - no path:           `az storage account list`
    /// - `account`:         `az storage container list --account-name account`
    /// - `account/cont[/p]`: `az storage blob list --account-name account
    ///                       --container-name cont [--prefix p] [--delimiter /]`
    ///
    /// Container/blob listing uses `--auth-mode login`, i.e. the identity you
    /// logged in with (`az login`) instead of account keys. Your user needs a
    /// data-plane role such as "Storage Blob Data Reader" on the account.
    fn storage_list(&self, path: Option<&str>, recursive: bool) -> Result<CliCommand, NimbuxError> {
        let Some(path) = path else {
            return Ok(CliCommand::new("az")
                .arg("storage")
                .arg("account")
                .arg("list")
                .arg("--query")
                .arg(ACCOUNT_QUERY)
                .arg("--output")
                .arg("table"));
        };

        // Reuse the generic parser: "bucket" is the storage account, and the
        // "prefix" still contains `container[/blob-prefix]`.
        let path = StoragePath::parse(path, "az")?;
        let account = path.bucket;

        let cmd = match path.prefix {
            None => CliCommand::new("az")
                .arg("storage")
                .arg("container")
                .arg("list")
                .arg("--account-name")
                .arg(account),
            Some(rest) => {
                let (container, prefix) = match rest.split_once('/') {
                    Some((container, prefix)) => (container.to_string(), prefix.to_string()),
                    None => (rest, String::new()),
                };

                let mut cmd = CliCommand::new("az")
                    .arg("storage")
                    .arg("blob")
                    .arg("list")
                    .arg("--account-name")
                    .arg(account)
                    .arg("--container-name")
                    .arg(container);
                if !prefix.is_empty() {
                    cmd = cmd.arg("--prefix").arg(prefix);
                }
                // Blob storage is flat; without a delimiter `az` returns every
                // blob. `--delimiter /` mimics a single "directory" level.
                if !recursive {
                    cmd = cmd.arg("--delimiter").arg("/");
                }
                cmd
            }
        };

        Ok(cmd
            .arg("--auth-mode")
            .arg("login")
            .arg("--output")
            .arg("table"))
    }

    /// `az storage container create --account-name a --name c`.
    ///
    /// The closest thing to a bucket in Azure is a *container*, so the target
    /// is `account/container`. Creating the storage account itself needs a
    /// resource group, SKU, etc., which is out of scope here.
    fn storage_create(
        &self,
        bucket: &str,
        region: Option<&str>,
    ) -> Result<CliCommand, NimbuxError> {
        if region.is_some() {
            return Err(NimbuxError::InvalidArgument(
                "--region is not supported on Azure: a container always lives \
                 in its storage account's region"
                    .to_string(),
            ));
        }
        let (account, container) = parse_container(bucket)?;
        Ok(container_cmd("create", account, container))
    }

    /// `az storage container delete --account-name a --name c`.
    ///
    /// Azure deletes a container *with all its blobs* and has no "only if
    /// empty" mode, so nimbux requires `--force` to make that explicit.
    fn storage_delete(&self, bucket: &str, force: bool) -> Result<CliCommand, NimbuxError> {
        if !force {
            return Err(NimbuxError::InvalidArgument(
                "on Azure, deleting a container always deletes its blobs; \
                 pass --force to confirm"
                    .to_string(),
            ));
        }
        let (account, container) = parse_container(bucket)?;
        Ok(container_cmd("delete", account, container))
    }
}

/// Parses `account/container` (exactly two levels).
fn parse_container(input: &str) -> Result<(String, String), NimbuxError> {
    let path = StoragePath::parse(input, "az")?;
    match path.prefix {
        Some(container) if !container.contains('/') => {
            Ok((path.bucket, container.trim_end_matches('/').to_string()))
        }
        _ => Err(NimbuxError::InvalidPath(format!(
            "`{input}` must be `account/container` on Azure"
        ))),
    }
}

fn container_cmd(action: &str, account: String, container: String) -> CliCommand {
    CliCommand::new("az")
        .arg("storage")
        .arg("container")
        .arg(action)
        .arg("--account-name")
        .arg(account)
        .arg("--name")
        .arg(container)
        .arg("--auth-mode")
        .arg("login")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_storage_accounts() {
        let cmd = Azure.storage_list(None, false).unwrap();
        assert_eq!(cmd.args[..3], ["storage", "account", "list"]);
    }

    #[test]
    fn lists_containers_in_account() {
        let cmd = Azure.storage_list(Some("myaccount"), false).unwrap();
        assert_eq!(
            cmd.to_string(),
            "az storage container list --account-name myaccount \
             --auth-mode login --output table"
        );
    }

    #[test]
    fn lists_blobs_top_level() {
        let cmd = Azure
            .storage_list(Some("myaccount/backups/2026/"), false)
            .unwrap();
        assert_eq!(
            cmd.to_string(),
            "az storage blob list --account-name myaccount --container-name backups \
             --prefix 2026/ --delimiter / --auth-mode login --output table"
        );
    }

    #[test]
    fn creates_container() {
        let cmd = Azure.storage_create("myaccount/backups", None).unwrap();
        assert_eq!(
            cmd.to_string(),
            "az storage container create --account-name myaccount --name backups \
             --auth-mode login"
        );
    }

    #[test]
    fn create_requires_account_and_container() {
        assert!(Azure.storage_create("myaccount", None).is_err());
        assert!(Azure.storage_create("myaccount/backups/x", None).is_err());
        assert!(
            Azure
                .storage_create("myaccount/backups", Some("westeurope"))
                .is_err()
        );
    }

    #[test]
    fn delete_requires_force() {
        assert!(Azure.storage_delete("myaccount/backups", false).is_err());
        let cmd = Azure.storage_delete("myaccount/backups", true).unwrap();
        assert_eq!(cmd.args[..3], ["storage", "container", "delete"]);
    }

    #[test]
    fn lists_blobs_recursively() {
        let cmd = Azure.storage_list(Some("myaccount/backups"), true).unwrap();
        assert!(!cmd.args.contains(&"--delimiter".to_string()));
        assert!(!cmd.args.contains(&"--prefix".to_string()));
    }
}
