use super::{CloudProvider, StoragePath};
use crate::error::NimbuxError;
use crate::exec::CliCommand;

/// AWS, via the `aws` CLI. Uses whatever profile/region the `aws` CLI is
/// configured with (`AWS_PROFILE`, `AWS_REGION`, `~/.aws/config`...).
pub struct Aws;

impl CloudProvider for Aws {
    /// - no path: `aws s3 ls` (lists all buckets)
    /// - path:    `aws s3 ls s3://bucket/prefix --human-readable [--recursive]`
    fn storage_list(&self, path: Option<&str>, recursive: bool) -> Result<CliCommand, NimbuxError> {
        let mut cmd = CliCommand::new("aws").arg("s3").arg("ls");

        if let Some(path) = path {
            let path = StoragePath::parse(path, "s3")?;
            cmd = cmd.arg(path.to_uri("s3")).arg("--human-readable");
            if recursive {
                cmd = cmd.arg("--recursive");
            }
        }

        Ok(cmd)
    }

    /// `aws s3 mb s3://bucket [--region r]` ("make bucket"). Without
    /// `--region`, the CLI's configured default region is used.
    fn storage_create(
        &self,
        bucket: &str,
        region: Option<&str>,
    ) -> Result<CliCommand, NimbuxError> {
        let bucket = StoragePath::parse_bucket(bucket, "s3")?;
        let mut cmd = CliCommand::new("aws")
            .arg("s3")
            .arg("mb")
            .arg(bucket.to_uri("s3"));
        if let Some(region) = region {
            cmd = cmd.arg("--region").arg(region);
        }
        Ok(cmd)
    }

    /// `aws s3 rb s3://bucket [--force]` ("remove bucket"). `--force` deletes
    /// every object first. Note: it does not remove old object *versions*, so
    /// a versioned bucket may still refuse to be deleted.
    fn storage_delete(&self, bucket: &str, force: bool) -> Result<CliCommand, NimbuxError> {
        let bucket = StoragePath::parse_bucket(bucket, "s3")?;
        let mut cmd = CliCommand::new("aws")
            .arg("s3")
            .arg("rb")
            .arg(bucket.to_uri("s3"));
        if force {
            cmd = cmd.arg("--force");
        }
        Ok(cmd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_bucket() {
        let cmd = Aws.storage_create("my-bucket", Some("eu-west-1")).unwrap();
        assert_eq!(
            cmd.to_string(),
            "aws s3 mb s3://my-bucket --region eu-west-1"
        );
    }

    #[test]
    fn deletes_bucket() {
        let cmd = Aws.storage_delete("s3://my-bucket", false).unwrap();
        assert_eq!(cmd.to_string(), "aws s3 rb s3://my-bucket");
        let cmd = Aws.storage_delete("my-bucket", true).unwrap();
        assert_eq!(cmd.to_string(), "aws s3 rb s3://my-bucket --force");
    }

    #[test]
    fn create_rejects_prefix() {
        assert!(Aws.storage_create("my-bucket/logs", None).is_err());
    }

    #[test]
    fn lists_buckets() {
        let cmd = Aws.storage_list(None, false).unwrap();
        assert_eq!(cmd.to_string(), "aws s3 ls");
    }

    #[test]
    fn lists_objects_in_bucket() {
        let cmd = Aws.storage_list(Some("my-bucket/logs/"), true).unwrap();
        assert_eq!(
            cmd.to_string(),
            "aws s3 ls s3://my-bucket/logs/ --human-readable --recursive"
        );
    }

    #[test]
    fn rejects_gcs_path() {
        assert!(Aws.storage_list(Some("gs://bucket"), false).is_err());
    }
}
