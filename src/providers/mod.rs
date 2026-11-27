mod aws;
mod azure;
mod gcp;

use crate::cli::Provider;
use crate::error::NimbuxError;
use crate::exec::CliCommand;

/// Operations every cloud provider must implement.
///
/// Each method only *builds* the native CLI command; running it is up to the
/// caller. This keeps providers free of side effects and easy to test.
pub trait CloudProvider {
    /// List buckets (`path` is `None`) or objects inside a bucket.
    fn storage_list(&self, path: Option<&str>, recursive: bool) -> Result<CliCommand, NimbuxError>;

    /// Create a bucket, optionally in a specific region/location.
    fn storage_create(&self, bucket: &str, region: Option<&str>)
    -> Result<CliCommand, NimbuxError>;

    /// Delete a bucket. With `force`, delete its contents first; without it,
    /// the native CLI refuses to delete a non-empty bucket.
    fn storage_delete(&self, bucket: &str, force: bool) -> Result<CliCommand, NimbuxError>;
}

/// Returns the implementation for the selected provider.
///
/// `Box<dyn CloudProvider>` is a heap-allocated "trait object": the concrete
/// type (Aws, Gcp, Azure) is only known at runtime, so we return it behind a
/// pointer and call its methods through dynamic dispatch.
pub fn for_provider(provider: Provider) -> Box<dyn CloudProvider> {
    match provider {
        Provider::Aws => Box::new(aws::Aws),
        Provider::Gcp => Box::new(gcp::Gcp),
        Provider::Azure => Box::new(azure::Azure),
    }
}

/// A user-supplied storage path split into its top-level container
/// (bucket / storage account) and an optional prefix.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct StoragePath {
    pub bucket: String,
    pub prefix: Option<String>,
}

impl StoragePath {
    /// Parses `bucket[/prefix]` or `<scheme>://bucket[/prefix]`.
    ///
    /// If the input has a scheme it must match `scheme`, so that e.g. a
    /// `gs://` path is rejected when targeting AWS.
    pub fn parse(input: &str, scheme: &str) -> Result<Self, NimbuxError> {
        let rest = match input.split_once("://") {
            Some((given, rest)) if given == scheme => rest,
            Some((given, _)) => {
                return Err(NimbuxError::InvalidPath(format!(
                    "`{input}` uses the `{given}://` scheme, expected `{scheme}://`"
                )));
            }
            None => input,
        };

        let (bucket, prefix) = match rest.split_once('/') {
            Some((bucket, prefix)) => (bucket, Some(prefix)),
            None => (rest, None),
        };

        if bucket.is_empty() {
            return Err(NimbuxError::InvalidPath(format!(
                "`{input}` has no bucket name"
            )));
        }

        Ok(Self {
            bucket: bucket.to_string(),
            // `filter` turns `Some("")` (e.g. "bucket/") into `None`.
            prefix: prefix.filter(|p| !p.is_empty()).map(str::to_string),
        })
    }

    /// Like `parse`, but only accepts a bucket name (no prefix). Used by
    /// commands that act on the bucket itself, such as create/delete.
    pub fn parse_bucket(input: &str, scheme: &str) -> Result<Self, NimbuxError> {
        let path = Self::parse(input, scheme)?;
        if path.prefix.is_some() {
            return Err(NimbuxError::InvalidPath(format!(
                "`{input}` must be a bucket name, without a prefix"
            )));
        }
        Ok(path)
    }

    /// Renders the path back as a URI, e.g. `s3://bucket/prefix`.
    pub fn to_uri(&self, scheme: &str) -> String {
        match &self.prefix {
            Some(prefix) => format!("{scheme}://{}/{prefix}", self.bucket),
            None => format!("{scheme}://{}", self.bucket),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bare_bucket() {
        let path = StoragePath::parse("my-bucket", "s3").unwrap();
        assert_eq!(path.bucket, "my-bucket");
        assert_eq!(path.prefix, None);
    }

    #[test]
    fn parses_scheme_and_prefix() {
        let path = StoragePath::parse("gs://my-bucket/logs/2026/", "gs").unwrap();
        assert_eq!(path.bucket, "my-bucket");
        assert_eq!(path.prefix.as_deref(), Some("logs/2026/"));
    }

    #[test]
    fn trailing_slash_means_no_prefix() {
        let path = StoragePath::parse("my-bucket/", "s3").unwrap();
        assert_eq!(path.prefix, None);
    }

    #[test]
    fn rejects_wrong_scheme() {
        assert!(matches!(
            StoragePath::parse("gs://my-bucket", "s3"),
            Err(NimbuxError::InvalidPath(_))
        ));
    }

    #[test]
    fn rejects_empty_bucket() {
        assert!(StoragePath::parse("s3://", "s3").is_err());
        assert!(StoragePath::parse("/prefix", "s3").is_err());
    }

    #[test]
    fn parse_bucket_rejects_prefix() {
        assert!(StoragePath::parse_bucket("s3://my-bucket/", "s3").is_ok());
        assert!(StoragePath::parse_bucket("my-bucket/logs", "s3").is_err());
    }

    #[test]
    fn round_trips_to_uri() {
        let path = StoragePath::parse("my-bucket/a/b", "s3").unwrap();
        assert_eq!(path.to_uri("s3"), "s3://my-bucket/a/b");
    }
}
