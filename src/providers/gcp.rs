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

    /// `gcloud storage buckets create gs://bucket [--location r]`. Without a
    /// location, GCS uses the `US` multi-region.
    fn storage_create(
        &self,
        bucket: &str,
        region: Option<&str>,
    ) -> Result<CliCommand, NimbuxError> {
        let bucket = StoragePath::parse_bucket(bucket, "gs")?;
        let mut cmd = CliCommand::new("gcloud")
            .arg("storage")
            .arg("buckets")
            .arg("create")
            .arg(bucket.to_uri("gs"));
        if let Some(region) = region {
            cmd = cmd.arg("--location").arg(region);
        }
        Ok(cmd)
    }

    /// - normal: `gcloud storage buckets delete gs://bucket` (fails if not empty)
    /// - force:  `gcloud storage rm --recursive gs://bucket` (deletes every
    ///   object, then the bucket itself)
    fn storage_delete(&self, bucket: &str, force: bool) -> Result<CliCommand, NimbuxError> {
        let uri = StoragePath::parse_bucket(bucket, "gs")?.to_uri("gs");
        let cmd = if force {
            CliCommand::new("gcloud")
                .arg("storage")
                .arg("rm")
                .arg("--recursive")
                .arg(uri)
        } else {
            // `--quiet` skips gcloud's own prompt: nimbux already asked.
            CliCommand::new("gcloud")
                .arg("storage")
                .arg("buckets")
                .arg("delete")
                .arg(uri)
                .arg("--quiet")
        };
        Ok(cmd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_bucket() {
        let cmd = Gcp
            .storage_create("my-bucket", Some("europe-west1"))
            .unwrap();
        assert_eq!(
            cmd.to_string(),
            "gcloud storage buckets create gs://my-bucket --location europe-west1"
        );
    }

    #[test]
    fn deletes_bucket() {
        let cmd = Gcp.storage_delete("gs://my-bucket", false).unwrap();
        assert_eq!(
            cmd.to_string(),
            "gcloud storage buckets delete gs://my-bucket --quiet"
        );
        let cmd = Gcp.storage_delete("my-bucket", true).unwrap();
        assert_eq!(
            cmd.to_string(),
            "gcloud storage rm --recursive gs://my-bucket"
        );
    }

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
