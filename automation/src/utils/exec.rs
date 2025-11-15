use anyhow::{Context, Result};
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// Execute a command and return the output
pub fn execute_command(cmd: &str, args: &[&str], cwd: &Path) -> Result<Output> {
    Command::new(cmd)
        .args(args)
        .current_dir(cwd)
        .output()
        .with_context(|| format!("Failed to execute: {} {}", cmd, args.join(" ")))
}

/// Execute a command and stream output
pub fn execute_command_streaming(cmd: &str, args: &[&str], cwd: &Path) -> Result<bool> {
    let status = Command::new(cmd)
        .args(args)
        .current_dir(cwd)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .with_context(|| format!("Failed to execute: {} {}", cmd, args.join(" ")))?;
    
    Ok(status.success())
}

/// Execute a command silently and return success status
pub fn execute_command_silent(cmd: &str, args: &[&str], cwd: &Path) -> Result<bool> {
    let output = Command::new(cmd)
        .args(args)
        .current_dir(cwd)
        .output()
        .with_context(|| format!("Failed to execute: {} {}", cmd, args.join(" ")))?;
    
    Ok(output.status.success())
}

/// Check if a command is available
pub fn command_exists(cmd: &str) -> bool {
    #[cfg(target_os = "windows")]
    let check_cmd = "where";
    
    #[cfg(not(target_os = "windows"))]
    let check_cmd = "which";
    
    Command::new(check_cmd)
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
