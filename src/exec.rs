use std::fmt;
use std::io::ErrorKind;
use std::process::Command;

use crate::error::NimbuxError;

/// A native CLI invocation (`program` + `args`) that has been built but not
/// run yet. Keeping "build" and "run" separate makes providers easy to unit
/// test and powers `--dry-run`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliCommand {
    pub program: &'static str,
    pub args: Vec<String>,
}

impl CliCommand {
    pub fn new(program: &'static str) -> Self {
        Self {
            program,
            args: Vec::new(),
        }
    }

    /// Builder-style helper: takes `self` by value and returns it, so calls
    /// can be chained: `CliCommand::new("aws").arg("s3").arg("ls")`.
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// Runs the command, inheriting stdin/stdout/stderr so the user sees the
    /// native CLI's output (and prompts) exactly as if they had typed it.
    pub fn run(&self) -> Result<(), NimbuxError> {
        let status = Command::new(self.program)
            .args(&self.args)
            .status()
            .map_err(|err| match err.kind() {
                ErrorKind::NotFound => NimbuxError::CliNotFound {
                    program: self.program,
                },
                _ => NimbuxError::Io(err),
            })?;

        if status.success() {
            Ok(())
        } else {
            Err(NimbuxError::CommandFailed {
                program: self.program,
                code: status.code(),
            })
        }
    }
}

/// Formats the command as a shell-pasteable line (used by `--dry-run`).
impl fmt::Display for CliCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.program)?;
        for arg in &self.args {
            let needs_quotes = arg.is_empty()
                || arg
                    .chars()
                    .any(|c| c.is_whitespace() || "'\"{}[]*?$&|;<>()".contains(c));
            if needs_quotes {
                write!(f, " '{}'", arg.replace('\'', r"'\''"))?;
            } else {
                write!(f, " {arg}")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_quotes_args_with_special_chars() {
        let cmd = CliCommand::new("az").arg("list").arg("[].{name:name}");
        assert_eq!(cmd.to_string(), "az list '[].{name:name}'");
    }
}
