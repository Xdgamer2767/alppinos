pub mod bootloader;
pub mod bootstrap;
pub mod configure;
pub mod partition;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum InstallError {
    #[error("command failed: {command} ({stderr})")]
    CommandFailed { command: String, stderr: String },
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("parse error: {0}")]
    Parse(String),
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, InstallError>;

/// Run a command and capture stdout.
pub async fn run(cmd: &str, args: &[&str]) -> Result<String> {
    let output = tokio::process::Command::new(cmd)
        .args(args)
        .output()
        .await?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if output.status.success() {
        Ok(stdout)
    } else {
        Err(InstallError::CommandFailed {
            command: format!("{cmd} {args:?}"),
            stderr,
        })
    }
}