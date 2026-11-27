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
}

#[cfg(test)]
mod tests {
    use super::*;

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
