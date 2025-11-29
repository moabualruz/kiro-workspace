# Research: Approval Workflow Patterns

## Overview

This research document explores approval workflow patterns for snapshot testing systems, focusing on `cargo insta`, interactive review tools, and custom approval command implementations.

## Design Sections Reviewed

- **Component 5: Approval Workflow** - Integration with `cargo insta` and custom approval commands
- **Requirements 6, 22** - Explicit approval workflow and snapshot review tool

## Requirements Reviewed

### Requirement 6: Explicit Approval Workflow

**Acceptance Criteria**:

1. THE System SHALL provide a command to review pending snapshot changes
2. THE System SHALL display diffs for each changed snapshot
3. THE System SHALL allow approving individual snapshots
4. THE System SHALL allow approving all snapshots at once
5. THE System SHALL allow rejecting snapshots (keeping current approved version)
6. WHERE snapshots are approved, THE Approval Manager SHALL update the approved snapshot files

### Requirement 22: Snapshot Review Tool

**Acceptance Criteria**:

1. THE System SHALL provide a command to launch interactive review
2. THE Review Tool SHALL display diffs for each changed snapshot
3. THE Review Tool SHALL allow accepting or rejecting each snapshot
4. THE Review Tool SHALL show progress (e.g., "3 of 10 reviewed")
5. THE Review Tool SHALL integrate with `cargo insta review`

## Best Practices Researched

### 1. cargo insta Workflow

**Source**: `insta` crate documentation and GitHub repository

**Key Findings**:

- `cargo insta` is the industry-standard snapshot testing tool for Rust
- Provides built-in interactive review workflow via `cargo insta review`
- Automatically manages snapshot files in `.snap` format
- Supports inline snapshots (in source code) and external snapshots (separate files)
- Integrates seamlessly with `cargo test` - no special test runner needed
- Provides clear diff visualization with context lines
- Supports batch operations: `cargo insta accept` and `cargo insta reject`

**Workflow**:

```bash
# 1. Run tests - fails if snapshots don't match
cargo test

# 2. Review pending changes interactively
cargo insta review

# 3. For each snapshot:
#    - View diff
#    - Accept (update snapshot)
#    - Reject (keep current)
#    - Skip (review later)

# 4. Or batch operations
cargo insta accept  # Accept all pending
cargo insta reject  # Reject all pending
```

**Advantages**:

- Mature, battle-tested implementation
- No need to reinvent approval workflow
- Integrates with standard Rust tooling
- Clear, intuitive interactive interface
- Supports filtering by test name pattern

**Integration Strategy**:

The design correctly identifies that we should leverage `cargo insta` for the core approval workflow rather than building custom approval tools. This is the right approach because:

1. `cargo insta` already solves the approval problem well
2. Developers are familiar with it
3. It's actively maintained
4. It integrates with standard Rust testing

### 2. Interactive Review Tool Patterns

**Source**: Analysis of `cargo insta review` implementation and similar tools (Jest, Vitest)

**Key Patterns**:

#### Pattern 1: Sequential Review

- Display one snapshot at a time
- Show full diff with context
- Provide clear action options
- Track progress (e.g., "3 of 10")
- Allow navigation (next, previous, skip)

**Implementation**:

```rust
// Pseudo-code for sequential review
loop {
    let snapshot = pending_snapshots.next();
    if snapshot.is_none() { break; }
    
    println!("Reviewing snapshot {}/{}", current, total);
    println!("{}", snapshot.diff());
    
    match prompt_user() {
        Action::Accept => snapshot.approve(),
        Action::Reject => snapshot.reject(),
        Action::Skip => continue,
        Action::Quit => break,
    }
}
```

#### Pattern 2: Batch Operations

- Accept/reject all at once
- Filter by pattern before batch operation
- Provide confirmation prompt
- Show summary of changes

**Implementation**:

```rust
// Batch accept with pattern
cargo insta accept --test-name "scaffold*"

// Batch reject all
cargo insta reject
```

#### Pattern 3: Diff Visualization

- Unified diff format (standard)
- Color-coded output (green for additions, red for deletions)
- Context lines around changes
- Line numbers for reference
- Summary statistics (lines added/removed)

**Example Output**:

```
--- Expected
+++ Actual
@@ -1,5 +1,5 @@
 Exit Code: 0
 
 --- STDOUT ---
-✓ Project scaffolded successfully
+✓ Project created successfully
   Created: test-api/
```

### 3. Custom Approval Command Patterns

**Source**: Analysis of CLI design patterns and command-line tools

**Key Patterns**:

#### Pattern 1: Wrapper Commands

Create custom commands that wrap `cargo insta` functionality:

```rust
// src/commands/snapshot.rs

pub fn review_snapshots() -> Result<()> {
    // Wrapper around cargo insta review
    let status = Command::new("cargo")
        .args(&["insta", "review"])
        .status()?;
    
    if !status.success() {
        return Err(anyhow!("Snapshot review failed"));
    }
    Ok(())
}

pub fn accept_snapshots(pattern: Option<&str>) -> Result<()> {
    let mut args = vec!["insta", "accept"];
    if let Some(p) = pattern {
        args.push(p);
    }
    
    let status = Command::new("cargo")
        .args(&args)
        .status()?;
    
    if !status.success() {
        return Err(anyhow!("Snapshot acceptance failed"));
    }
    Ok(())
}
```

**Advantages**:

- Provides unified CLI interface
- Can add custom logic before/after approval
- Integrates with existing command structure
- Maintains consistency with other commands

#### Pattern 2: Pattern-Based Approval

Allow approving snapshots matching specific patterns:

```bash
# Accept all snapshots for scaffold tests
wst snapshot accept --pattern "scaffold*"

# Accept all snapshots in a specific module
wst snapshot accept --module "generation"

# Accept snapshots modified in last hour
wst snapshot accept --since "1h"
```

**Implementation Considerations**:

- Parse pattern from command line
- Pass to `cargo insta accept` with filtering
- Provide clear feedback on what was approved
- Show summary of changes

#### Pattern 3: Approval History Tracking

Track approval decisions for audit trail:

```rust
pub struct ApprovalRecord {
    timestamp: DateTime<Utc>,
    snapshot_name: String,
    action: ApprovalAction,
    user: Option<String>,
    commit_hash: Option<String>,
}

pub enum ApprovalAction {
    Approved,
    Rejected,
    Skipped,
}
```

**Storage Options**:

1. **Git Commit Messages**: Store in commit message when snapshots are approved
2. **Approval Log File**: Maintain separate log file with approval history
3. **Git Metadata**: Use Git commit metadata (author, timestamp)

### 4. Approval Workflow Integration Points

**Key Integration Points**:

1. **Test Execution**:
   - Tests fail when snapshots don't match
   - Clear error messages indicate which snapshots changed
   - Provide command to review changes

2. **Review Process**:
   - Interactive review via `cargo insta review`
   - Batch operations for efficiency
   - Progress tracking

3. **Approval**:
   - Update snapshot files
   - Commit changes to Git
   - Log approval action

4. **CI/CD**:
   - Fail builds on unapproved changes
   - Prevent merging without approval
   - Generate reports for CI systems

### 5. Error Handling in Approval Workflow

**Common Error Scenarios**:

1. **No Pending Snapshots**:
   - Message: "No pending snapshots to review"
   - Action: Exit gracefully

2. **Approval Failure**:
   - Message: "Failed to approve snapshot: {reason}"
   - Action: Provide recovery steps

3. **User Cancellation**:
   - Message: "Review cancelled by user"
   - Action: Preserve pending snapshots

4. **File System Errors**:
   - Message: "Failed to write snapshot file: {path}"
   - Action: Suggest checking permissions

## Recommended Approach

### Phase 1: Leverage cargo insta (Primary)

**Strategy**: Use `cargo insta` as the core approval mechanism

**Implementation**:

1. Document `cargo insta review` workflow
2. Document `cargo insta accept` and `cargo insta reject`
3. Provide examples in migration guide
4. Integrate with test failure messages

**Rationale**:

- Mature, proven solution
- No need to reinvent approval workflow
- Developers already familiar with it
- Reduces maintenance burden

### Phase 2: Custom Wrapper Commands (Optional)

**Strategy**: Create wrapper commands for convenience

**Implementation**:

1. Create `src/commands/snapshot.rs`
2. Implement `review_snapshots()` wrapper
3. Implement `accept_snapshots(pattern)` wrapper
4. Add to CLI command structure

**Rationale**:

- Provides unified CLI interface
- Can add custom logic later
- Maintains consistency with other commands
- Optional enhancement, not required

### Phase 3: Approval History Tracking (Optional)

**Strategy**: Track approval decisions for audit trail

**Implementation**:

1. Log approval actions with timestamps
2. Store in Git commit messages
3. Provide query interface
4. Generate approval reports

**Rationale**:

- Useful for compliance/audit
- Leverages Git for storage
- Optional feature for advanced users

## Implementation Considerations

### 1. Documentation

**What to Document**:

- How to run `cargo insta review`
- How to approve/reject snapshots
- How to use batch operations
- How to filter by pattern
- Common workflows and examples
- Troubleshooting guide

**Format**:

- Create `docs/snapshot-approval-workflow.md`
- Include step-by-step examples
- Add workflow diagrams
- Provide troubleshooting section

### 2. Integration with Test Failures

**When Tests Fail**:

```
---- test_scaffold_command stdout ----
Snapshot mismatch for 'scaffold_typescript_nestjs':

--- Expected
+++ Actual
@@ -1,5 +1,5 @@
 Exit Code: 0
 
 --- STDOUT ---
-✓ Project scaffolded successfully
+✓ Project created successfully

Run `cargo insta review` to review and approve changes.
```

### 3. CI/CD Integration

**In CI Pipeline**:

```bash
# Run tests - fail if snapshots don't match
cargo test

# In CI, we don't approve - we just report
# Developers must approve locally and push
```

### 4. Custom Commands Structure

**File Organization**:

```
src/
├── commands/
│   ├── mod.rs
│   ├── snapshot.rs          # New: snapshot approval commands
│   └── ...
└── ...
```

**Command Structure**:

```rust
// src/commands/snapshot.rs

pub mod snapshot {
    pub fn review() -> Result<()> { ... }
    pub fn accept(pattern: Option<&str>) -> Result<()> { ... }
    pub fn reject(pattern: Option<&str>) -> Result<()> { ... }
}
```

## Sources

1. **insta Crate Documentation**: <https://insta.rs/>
2. **insta GitHub Repository**: <https://github.com/mitsuhiko/insta>
3. **Rust Testing Best Practices**: <https://doc.rust-lang.org/book/ch11-00-testing.html>
4. **Jest Snapshot Testing**: <https://jestjs.io/docs/snapshot-testing>
5. **Vitest Snapshot Testing**: <https://vitest.dev/guide/snapshot.html>

## Key Takeaways

1. **Use cargo insta as primary approval mechanism** - It's mature and proven
2. **Document the workflow clearly** - Developers need to understand the process
3. **Provide custom wrappers optionally** - For convenience and consistency
4. **Track approval history** - For audit and compliance
5. **Integrate with test failures** - Guide developers to approval workflow
6. **Support batch operations** - For efficiency when approving many snapshots
7. **Provide clear error messages** - Help developers understand what went wrong

## Next Steps

1. **Task 11.1**: Document `cargo insta` workflow with examples
2. **Task 11.2**: Implement custom approval helper commands (optional)
3. **Task 11.3**: Implement approval history tracking (optional)
4. **Task 11.4**: Write tests for approval workflow
