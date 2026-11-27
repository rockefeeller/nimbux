use std::fmt;

/// Every error nimbux can produce.
///
/// Using our own enum (instead of e.g. `Box<dyn Error>`) lets `main` decide
/// how to report each case and which exit code to use.
#[derive(Debug)]
pub enum NimbuxError {
    /// No `--provider` flag and no `NIMBUX_PROVIDER` env var.
    MissingProvider,
    /// The native CLI (`aws`, `gcloud`, `az`) is not installed or not in PATH.
    CliNotFound { program: &'static str },
    /// The native CLI ran but exited with a non-zero status.
    /// `code` is `None` when the process was killed by a signal.
    CommandFailed {
        program: &'static str,
        code: Option<i32>,
    },
    /// The user passed a path we can't interpret for the chosen provider.
    InvalidPath(String),
    /// A flag/option combination that doesn't make sense for the provider.
    InvalidArgument(String),
    /// The user answered "no" to a confirmation prompt.
    Aborted,
    /// Any other I/O error while spawning the process.
    Io(std::io::Error),
}

impl fmt::Display for NimbuxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NimbuxError::MissingProvider => write!(
                f,
                "no cloud provider selected; use --provider <aws|gcp|azure> \
                 or set NIMBUX_PROVIDER"
            ),
            NimbuxError::CliNotFound { program } => write!(
                f,
                "`{program}` was not found in PATH; install it and make sure \
                 it is available in your shell"
            ),
            NimbuxError::CommandFailed { program, code } => match code {
                Some(code) => write!(f, "`{program}` exited with status {code}"),
                None => write!(f, "`{program}` was terminated by a signal"),
            },
            NimbuxError::InvalidPath(msg) => write!(f, "invalid path: {msg}"),
            NimbuxError::InvalidArgument(msg) => write!(f, "{msg}"),
            NimbuxError::Aborted => write!(f, "aborted"),
            NimbuxError::Io(err) => write!(f, "I/O error: {err}"),
        }
    }
}

impl std::error::Error for NimbuxError {}
