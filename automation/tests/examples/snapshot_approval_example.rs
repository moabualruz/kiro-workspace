//! Snapshot approval workflow examples
//!
//! This module demonstrates the snapshot approval workflow and best practices.

#[cfg(test)]
mod approval_workflow_examples {
    use workspace_tools::testing::CommandOutput;

    /// Example 1: Understanding the approval workflow
    ///
    /// The snapshot approval workflow has these steps:
    /// 1. Write a test with assert_snapshot!()
    /// 2. Run the test (it fails with "No snapshot found")
    /// 3. Run cargo insta review
    /// 4. Review the snapshot and press 'a' to approve
    /// 5. Re-run the test (it passes)
    ///
    /// This example documents the workflow.
    #[test]
    #[ignore]
    fn example_approval_workflow_documentation() {
        // Step 1: Write a test
        let output = CommandOutput::new(
            "✓ Project created successfully\n".to_string(),
            "".to_string(),
            0,
        );

        // Step 2: Run the test
        // $ cargo test example_approval_workflow_documentation
        // Result: "No snapshot found for 'example_approval_workflow_documentation'"

        // Step 3: Review the snapshot
        // $ cargo insta review
        // Shows:
        // Snapshot: example_approval_workflow_documentation
        // Exit Code: 0
        // --- STDOUT ---
        // ✓ Project created successfully
        // --- STDERR ---
        // Accept? (a/r/s) [s]

        // Step 4: Approve the snapshot
        // Press 'a' to approve

        // Step 5: Re-run the test
        // $ cargo test example_approval_workflow_documentation
        // Result: test example_approval_workflow_documentation ... ok

        // For this example, we just verify the output format
        let snapshot = output.to_snapshot_string();
        assert!(snapshot.contains("Exit Code: 0"));
    }

    /// Example 2: Reviewing a snapshot
    ///
    /// When you run `cargo insta review`, you see the snapshot and can:
    /// - Press 'a' to approve (accept the snapshot)
    /// - Press 'r' to reject (keep the old snapshot)
    /// - Press 's' to skip (review later)
    #[test]
    #[ignore]
    fn example_reviewing_snapshot() {
        // When you run: cargo insta review
        // You see:
        //
        // Snapshot: example_reviewing_snapshot
        //
        // Exit Code: 0
        //
        // --- STDOUT ---
        // Hello, world!
        //
        // --- STDERR ---
        //
        // Accept? (a/r/s) [s]
        //
        // Options:
        // a - Approve this snapshot (accept the change)
        // r - Reject this snapshot (keep the old one)
        // s - Skip this snapshot (review later)

        let output = CommandOutput::new("Hello, world!\n".to_string(), "".to_string(), 0);
        let snapshot = output.to_snapshot_string();

        // Verify the snapshot format
        assert!(snapshot.contains("Exit Code: 0"));
        assert!(snapshot.contains("Hello, world!"));
    }

    /// Example 3: Approving intentional changes
    ///
    /// When output changes intentionally (e.g., new feature, bug fix),
    /// you review the diff and approve it.
    #[test]
    #[ignore]
    fn example_approving_intentional_changes() {
        // Old snapshot:
        // Exit Code: 0
        // --- STDOUT ---
        // wst 1.0.0
        // --- STDERR ---

        // New output:
        // Exit Code: 0
        // --- STDOUT ---
        // wst 1.1.0
        // --- STDERR ---

        // When you run: cargo insta review
        // You see the diff:
        //
        // --- Expected
        // +++ Actual
        // @@ -1,3 +1,3 @@
        //  Exit Code: 0
        //
        //  --- STDOUT ---
        // -wst 1.0.0
        // +wst 1.1.0
        //
        // This is an intentional change (version bump), so you press 'a' to approve

        let new_output = CommandOutput::new("wst 1.1.0\n".to_string(), "".to_string(), 0);
        let snapshot = new_output.to_snapshot_string();

        // Verify the new version is in the snapshot
        assert!(snapshot.contains("wst 1.1.0"));
    }

    /// Example 4: Rejecting unintended changes
    ///
    /// When output changes unexpectedly (e.g., bug introduced),
    /// you reject the snapshot and fix the code.
    #[test]
    #[ignore]
    fn example_rejecting_unintended_changes() {
        // Old snapshot:
        // Exit Code: 0
        // --- STDOUT ---
        // ✓ Project created successfully
        // --- STDERR ---

        // New output (unexpected):
        // Exit Code: 1
        // --- STDOUT ---
        // --- STDERR ---
        // error: Failed to create project

        // When you run: cargo insta review
        // You see the diff and realize this is a bug, so you press 'r' to reject
        // Then you fix the code and re-run the test

        let error_output = CommandOutput::new(
            "".to_string(),
            "error: Failed to create project\n".to_string(),
            1,
        );
        let snapshot = error_output.to_snapshot_string();

        // Verify the error is in the snapshot
        assert!(snapshot.contains("Exit Code: 1"));
        assert!(snapshot.contains("error: Failed to create project"));
    }

    /// Example 5: Batch approval
    ///
    /// You can approve all pending snapshots at once with:
    /// $ cargo insta accept
    ///
    /// Or reject all with:
    /// $ cargo insta reject
    ///
    /// Use with caution! Always review individual snapshots first.
    #[test]
    #[ignore]
    fn example_batch_approval() {
        // To approve all pending snapshots:
        // $ cargo insta accept
        //
        // To reject all pending snapshots:
        // $ cargo insta reject
        //
        // WARNING: Use batch approval carefully!
        // Always review individual snapshots first with:
        // $ cargo insta review

        let output = CommandOutput::new("output".to_string(), "".to_string(), 0);
        let snapshot = output.to_snapshot_string();

        // Verify the snapshot format
        assert!(snapshot.contains("Exit Code: 0"));
    }

    /// Example 6: Checking snapshot status
    ///
    /// You can check the status of snapshots with:
    /// $ cargo insta test --check
    ///
    /// This is useful in CI/CD to verify all snapshots are approved.
    #[test]
    #[ignore]
    fn example_checking_snapshot_status() {
        // To check if all snapshots are approved:
        // $ cargo insta test --check
        //
        // This will:
        // - Run all tests
        // - Fail if there are unapproved snapshots
        // - Provide a list of pending snapshots
        //
        // This is useful in CI/CD pipelines to prevent merging
        // code with unapproved snapshot changes

        let output = CommandOutput::new("output".to_string(), "".to_string(), 0);
        let snapshot = output.to_snapshot_string();

        // Verify the snapshot format
        assert!(snapshot.contains("Exit Code: 0"));
    }

    /// Example 7: Snapshot naming best practices
    ///
    /// Use descriptive snapshot names that indicate what is being tested.
    #[test]
    #[ignore]
    fn example_snapshot_naming() {
        // ❌ Bad: Generic names
        // assert_snapshot!("test1", output);
        // assert_snapshot!("output", output);
        // assert_snapshot!("result", output);

        // ✅ Good: Descriptive names
        // assert_snapshot!("version_output_with_build_info", output);
        // assert_snapshot!("help_command_output", output);
        // assert_snapshot!("error_invalid_command", output);

        let output = CommandOutput::new("wst 1.0.0\n".to_string(), "".to_string(), 0);
        let snapshot = output.to_snapshot_string();

        // Verify the snapshot format
        assert!(snapshot.contains("Exit Code: 0"));
    }

    /// Example 8: Snapshot organization
    ///
    /// Snapshots are organized by test module and test name.
    /// This makes it easy to find and manage snapshots.
    #[test]
    #[ignore]
    fn example_snapshot_organization() {
        // Snapshots are stored in: tests/snapshots/
        //
        // Organization:
        // tests/snapshots/
        // ├── approval_workflow_examples/
        // │   ├── example_approval_workflow_documentation.snap
        // │   ├── example_reviewing_snapshot.snap
        // │   ├── example_approving_intentional_changes.snap
        // │   └── ...
        // ├── basic_snapshot_examples/
        // │   ├── example_simple_cli_output.snap
        // │   ├── example_error_output.snap
        // │   └── ...
        // └── ...
        //
        // This organization makes it easy to:
        // - Find snapshots for a specific test
        // - Review all snapshots for a module
        // - Manage snapshot files

        let output = CommandOutput::new("output".to_string(), "".to_string(), 0);
        let snapshot = output.to_snapshot_string();

        // Verify the snapshot format
        assert!(snapshot.contains("Exit Code: 0"));
    }

    /// Example 9: Snapshot review checklist
    ///
    /// When reviewing snapshots, check:
    /// 1. Is the output correct?
    /// 2. Is sensitive data redacted?
    /// 3. Is volatile data normalized?
    /// 4. Is the change intentional?
    /// 5. Is the snapshot readable?
    #[test]
    #[ignore]
    fn example_review_checklist() {
        // Snapshot Review Checklist:
        //
        // ✓ Is the output correct?
        //   - Does the output match what you expect?
        //   - Are all fields present?
        //   - Is the format correct?
        //
        // ✓ Is sensitive data redacted?
        //   - No API keys
        //   - No passwords
        //   - No tokens
        //   - No personal information
        //
        // ✓ Is volatile data normalized?
        //   - Timestamps are [timestamp]
        //   - UUIDs are [uuid]
        //   - Paths are [home] or [temp]
        //   - No machine-specific data
        //
        // ✓ Is the change intentional?
        //   - Is this a new feature?
        //   - Is this a bug fix?
        //   - Is this a refactoring?
        //   - Or is this an unexpected change?
        //
        // ✓ Is the snapshot readable?
        //   - Can you understand what's being tested?
        //   - Is the formatting clear?
        //   - Are there any confusing parts?

        let output = CommandOutput::new("output".to_string(), "".to_string(), 0);
        let snapshot = output.to_snapshot_string();

        // Verify the snapshot format
        assert!(snapshot.contains("Exit Code: 0"));
    }

    /// Example 10: Snapshot workflow in CI/CD
    ///
    /// In CI/CD pipelines, use `cargo insta test --check` to verify
    /// all snapshots are approved before merging.
    #[test]
    #[ignore]
    fn example_ci_cd_workflow() {
        // CI/CD Workflow:
        //
        // 1. Developer runs tests locally
        //    $ cargo test
        //
        // 2. If snapshots are new or changed:
        //    $ cargo insta review
        //    (Review and approve snapshots)
        //
        // 3. Developer commits code and snapshots
        //    $ git add src/
        //    $ git add tests/snapshots/
        //    $ git commit -m "Add new feature with snapshots"
        //
        // 4. CI/CD pipeline runs:
        //    $ cargo insta test --check
        //    (Fails if there are unapproved snapshots)
        //
        // 5. If CI passes, code can be merged
        //
        // This ensures:
        // - All snapshots are reviewed before merge
        // - No unapproved changes slip through
        // - Complete audit trail of changes

        let output = CommandOutput::new("output".to_string(), "".to_string(), 0);
        let snapshot = output.to_snapshot_string();

        // Verify the snapshot format
        assert!(snapshot.contains("Exit Code: 0"));
    }
}
