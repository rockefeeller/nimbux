use clap::{Parser, Subcommand, ValueEnum};

/// A unified CLI wrapper for AWS, GCP and Azure.
#[derive(Debug, Parser)]
#[command(name = "nimbux", version, about, propagate_version = true)]
pub struct Cli {
    /// Cloud provider to target (can also be set with NIMBUX_PROVIDER)
    #[arg(short, long, global = true, value_enum, env = "NIMBUX_PROVIDER")]
    pub provider: Option<Provider>,

    /// Print the native CLI command instead of running it
    #[arg(long, global = true)]
    pub dry_run: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Provider {
    Aws,
    Gcp,
    Azure,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Manage compute instances
    #[command(subcommand)]
    Compute(ComputeCommand),

    /// Manage storage buckets
    #[command(subcommand)]
    Storage(StorageCommand),
}

#[derive(Debug, Subcommand)]
pub enum ComputeCommand {
    /// List compute instances
    List,
}

#[derive(Debug, Subcommand)]
pub enum StorageCommand {
    /// List buckets, or the objects inside a bucket when PATH is given
    ///
    /// PATH formats:
    ///   aws:   my-bucket[/prefix]  or  s3://my-bucket[/prefix]
    ///   gcp:   my-bucket[/prefix]  or  gs://my-bucket[/prefix]
    ///   azure: account[/container[/prefix]]
    #[command(verbatim_doc_comment)]
    List {
        /// Bucket (and optional prefix) to list objects from
        path: Option<String>,

        /// List every object under PATH, not just the top level
        #[arg(short, long, requires = "path")]
        recursive: bool,
    },

    /// Create a bucket (on Azure: a container, given as account/container)
    Create {
        /// Bucket name, e.g. my-bucket or s3://my-bucket
        bucket: String,

        /// Region/location for the bucket (aws: --region, gcp: --location)
        #[arg(long)]
        region: Option<String>,
    },

    /// Delete a bucket (on Azure: a container, given as account/container)
    Delete {
        /// Bucket name, e.g. my-bucket or s3://my-bucket
        bucket: String,

        /// Also delete every object in the bucket
        #[arg(short, long)]
        force: bool,

        /// Don't ask for confirmation
        #[arg(short, long)]
        yes: bool,
    },
}
