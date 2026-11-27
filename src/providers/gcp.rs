use super::{CloudProvider, StoragePath};
use crate::error::NimbuxError;
use crate::exec::CliCommand;

/// Google Cloud, via the `gcloud` CLI. Uses the active gcloud configuration
/// (project, account) unless overridden with `CLOUDSDK_*` env vars.
pub struct Gcp;

impl CloudProvider for Gcp {
    /// - no path: `gcloud storage ls` (lists buckets in the current project)
    /// - path:    `gcloud storage ls gs://bucket/prefix [--recursive]`
    fn storage_list(&self, path: Option<&str>, recursive: bool) -> Result<CliCommand, NimbuxError> {
        let mut cmd = CliCommand::new("gcloud").arg("storage").arg("ls");

        if let Some(path) = path {
            let path = StoragePath::parse(path, "gs")?;
            cmd = cmd.arg(path.to_uri("gs"));
            if recursive {
                cmd = cmd.arg("--recursive");
            }
        }

        Ok(cmd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_buckets() {
        let cmd = Gcp.storage_list(None, false).unwrap();
        assert_eq!(cmd.to_string(), "gcloud storage ls");
    }

    #[test]
    fn lists_objects_in_bucket() {
        let cmd = Gcp.storage_list(Some("gs://my-bucket/data"), true).unwrap();
        assert_eq!(
            cmd.to_string(),
            "gcloud storage ls gs://my-bucket/data --recursive"
        );
    }
}
