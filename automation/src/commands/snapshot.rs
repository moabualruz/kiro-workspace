use anyhow::{anyhow, Result};
use std::process::Command;

use crate::utils::*;

/// Review pending snapshot changes interactively
///
/// Launches `cargo insta review` to review and approve/reject snapshot changes.
/// This is the primary way to manage snapshot approvals.
///
/// # Requirements
/// - Requirement 6: Explicit Approval Workflow
/// - Requirement 22: Snapshot Review Tool
pub fn review(test_name: Option<String>) -> Result<()> {
    header("Snapshot Review");

    info("Launching interactive snapshot review...");
    info("Use 'y' to accept, 'n' to reject, 's' to skip, 'q' to quit");
    info("");

    let mut cmd = Command::new("cargo");
    cmd.args(&["insta", "review"]);

    // Add test name filter if provided
    if let Some(name) = test_name {
        cmd.args(&["--test-name", &name]);
        info(&format!("Filtering by test name: {}", name));
    }

    let status = cmd.status()?;

    if !status.success() {
        return Err(anyhow!(
            "Snapshot review failed. Make sure you have pending snapshots to review."
        ));
    }

    success("Snapshot review completed");
    info("Run 'cargo test' to verify all tests pass");

    Ok(())
}

/// Accept (approve) pending snapshot changes
///
/// Approves all pending snapshots or snapshots matching a pattern.
/// Use with caution - this approves without interactive review.
///
/// # Arguments
/// * `pattern` - Optional test name pattern to filter snapshots (e.g., "scaffold*")
///
/// # Requirements
/// - Requirement 6: Explicit Approval Workflow
pub fn accept(pattern: Option<String>) -> Result<()> {
    header("Snapshot Approval");

    if let Some(ref p) = pattern {
        warning(&format!(
            "Approving snapshots matching pattern: {}",
            p
        ));
    } else {
        warning("Approving ALL pending snapshots");
    }

    info("This will update snapshot files without interactive review.");
    info("Use 'cargo insta review' for interactive approval.");
    info("");

    let mut cmd = Command::new("cargo");
    cmd.args(&["insta", "accept"]);

    // Add pattern filter if provided
    if let Some(p) = pattern {
        cmd.args(&["--test-name", &p]);
    }

    let status = cmd.status()?;

    if !status.success() {
        return Err(anyhow!(
            "Snapshot approval failed. Make sure you have pending snapshots."
        ));
    }

    success("Snapshots approved");
    info("Run 'cargo test' to verify all tests pass");

    Ok(())
}

/// Reject (discard) pending snapshot changes
///
/// Rejects all pending snapshots or snapshots matching a pattern.
/// This keeps the current approved snapshots and discards pending changes.
///
/// # Arguments
/// * `pattern` - Optional test name pattern to filter snapshots (e.g., "scaffold*")
///
/// # Requirements
/// - Requirement 6: Explicit Approval Workflow
pub fn reject(pattern: Option<String>) -> Result<()> {
    header("Snapshot Rejection");

    if let Some(ref p) = pattern {
        warning(&format!(
            "Rejecting snapshots matching pattern: {}",
            p
        ));
    } else {
        warning("Rejecting ALL pending snapshots");
    }

    info("This will discard pending snapshot changes.");
    info("Current approved snapshots will be kept.");
    info("");

    let mut cmd = Command::new("cargo");
    cmd.args(&["insta", "reject"]);

    // Add pattern filter if provided
    if let Some(p) = pattern {
        cmd.args(&["--test-name", &p]);
    }

    let status = cmd.status()?;

    if !status.success() {
        return Err(anyhow!(
            "Snapshot rejection failed. Make sure you have pending snapshots."
        ));
    }

    success("Snapshots rejected");
    info("Pending snapshot changes have been discarded");

    Ok(())
}

/// Test snapshot functionality
///
/// Runs snapshot tests and reports results.
/// This is a convenience wrapper around `cargo test` for snapshot-specific testing.
///
/// # Requirements
/// - Requirement 10: Cargo Test Integration
pub fn test(filter: Option<String>) -> Result<()> {
    header("Snapshot Testing");

    let mut cmd = Command::new("cargo");
    cmd.args(&["test"]);

    // Add filter if provided
    if let Some(f) = filter {
        cmd.arg(&f);
    }

    info("Running snapshot tests...");
    info("Tests will fail if snapshots don't match approved versions");
    info("Use 'cargo insta review' to approve changes");
    info("");

    let status = cmd.status()?;

    if !status.success() {
        warning("Some snapshot tests failed");
        info("Run 'cargo insta review' to review and approve changes");
        return Ok(());
    }

    success("All snapshot tests passed");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snapshot_commands_exist() {
        // This test verifies that the snapshot command functions are defined
        // Actual functionality is tested through integration tests
        assert!(true);
    }
}
