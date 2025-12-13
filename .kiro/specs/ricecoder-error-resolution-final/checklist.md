# Implementation Guide: RiceCoder Final Error Resolution

## Quick Start

This guide provides step-by-step instructions for implementing all fixes. Follow the phases in order for optimal results.

## Phase 1: Safe Fixes (45 minutes)

### Step 1.1: Fix FileOperation Type References (15 minutes)

**Problem**: Code uses `FileOperation` but enum is `FileOperationType`

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/performance.rs`

**Changes**:
```rust
// Line ~754: Change
FileOperation::Read(path)

// To:
FileOperationType::Read(path)

// Line ~760: Change
FileOperation::Write(path, data)

// To:
FileOperationType::Write(path, data)
```

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate "failed to resolve: use of undeclared type 'FileOperation'" errors
```

### Step 1.2: Resolve Theme Type Ambiguity (15 minutes)

**Problem**: Two Theme types cause import conflicts

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/app.rs`

**Changes**:
```rust
// Line ~134: Change
let initial_model = crate::AppModel::init(
    TuiConfig::default(),
    crate::Theme::default(),  // Ambiguous
    crate::terminal_state::TerminalCapabilities::detect(),
);

// To:
let initial_model = crate::AppModel::init(
    TuiConfig::default(),
    ricecoder_themes::Theme::default(),  // Explicit
    crate::terminal_state::TerminalCapabilities::detect(),
);
```

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate "expected 'ricecoder_themes::Theme', found 'style::Theme'" error
```

### Step 1.3: Fix Async/Sync Method Calls (10 minutes)

**Problem**: .await used on synchronous methods

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/app.rs`

**Changes**:
```rust
// Lines ~396, 420: Change
if !(loader.is_loading().await) && !(loader.is_fully_loaded().await)

// To:
if !(loader.is_loading()) && !(loader.is_fully_loaded())
```

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate "'bool' is not a future" errors
```

### Step 1.4: Define JobOutput Type (15 minutes)

**Problem**: JobOutput used but not defined

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/performance.rs`

**Changes**:
```rust
// Add after existing imports/definitions:
#[derive(Debug, Clone)]
pub enum JobOutput {
    Data(Vec<u8>),
    None,
}
```

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate "use of undeclared type 'JobOutput'" errors
```

### Step 1.5: Fix Discriminant Operator (10 minutes)

**Problem**: ! operator on Discriminant type

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/components.rs`

**Changes**:
```rust
// Line ~132: Change
subs.retain(|sub| !std::mem::discriminant(&sub.filter) == std::mem::discriminant(filter));

// To:
subs.retain(|sub| std::mem::discriminant(&sub.filter) != std::mem::discriminant(filter));
```

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate "cannot apply unary operator '!' to Discriminant" error
```

## Phase 2: Pattern Updates (30 minutes)

### Step 2.1: Update JobTask Pattern Matching (30 minutes)

**Problem**: Pattern matching uses non-existent variants

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/performance.rs`

**Changes**:
```rust
// Find the execute_job_task function and update the match arms:

// Change:
JobTask::File { path, operation } => {

// To:
JobTask::FileOperation { path, operation } => {

// Change:
JobTask::Network { method, url, body } => {

// To:
JobTask::NetworkRequest { url, method } => {

// Change:
JobTask::Custom { name, task_fn } => {

// To:
JobTask::Custom { name, data } => {
```

**Note**: The Custom variant uses `data` field instead of `task_fn`

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate "no variant named 'File'" and "field 'task_fn' not found" errors
```

## Phase 3: Ownership & Borrowing (40 minutes)

### Step 3.1: Fix Partially Moved Values (15 minutes)

**Problem**: job.task moved into closure but job used later

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/performance.rs`

**Changes**:
```rust
// In the start_job function, find the tokio::spawn call:

// Before:
let handle = tokio::spawn(async move {
    // ... uses job.task ...
});
// ... later uses job ...

// After:
let task = job.task.clone();
let handle = tokio::spawn(async move {
    // ... uses task ...
});
// ... can still use job ...
```

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate "use of partially moved value: 'job'" error
```

### Step 3.2: Resolve Mutable Borrow Issues (25 minutes)

**Problem**: Methods take &self but mutate fields

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/render_pipeline.rs`

**Changes**:
```rust
// Find the diff_trees method:

// Change:
pub fn diff_trees(&self, old_tree: &VirtualNode, new_tree: &VirtualNode) -> Vec<RenderOperation> {

// To:
pub fn diff_trees(&mut self, old_tree: &VirtualNode, new_tree: &VirtualNode) -> Vec<RenderOperation> {
```

**Note**: Update all callers to pass `&mut self` instead of `&self`

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate "cannot borrow '*self' as mutable" errors
```

## Phase 4: Lifetime Fixes (20 minutes)

### Step 4.1: Remove Plugin Trait Lifetimes (20 minutes)

**Problem**: Explicit lifetimes conflict with async_trait

**Files to edit**:
- `projects/ricecoder/crates/ricecoder-tui/src/plugins.rs`

**Changes**:
```rust
// Change the Plugin trait:

// Before:
#[async_trait]
pub trait Plugin: Send + Sync {
    async fn initialize<'a>(&mut self, context: &PluginContext<'a>) -> TuiResult<()>;
    async fn handle_message(&mut self, message: &PluginMessage) -> Vec<PluginMessage>;
    async fn render(&self, area: Rect, model: &AppModel) -> TuiResult<Vec<Line>>;
    async fn cleanup(&mut self) -> TuiResult<()>;
    async fn apply_theme(&mut self, theme_id: &str) -> TuiResult<()>;
}

// After:
#[async_trait]
pub trait Plugin: Send + Sync {
    async fn initialize(&mut self, context: &PluginContext) -> TuiResult<()>;
    async fn handle_message(&mut self, message: &PluginMessage) -> Vec<PluginMessage>;
    async fn render(&self, area: Rect, model: &AppModel) -> TuiResult<Vec<Line>>;
    async fn cleanup(&mut self) -> TuiResult<()>;
    async fn apply_theme(&mut self, theme_id: &str) -> TuiResult<()>;
}
```

**Additional Changes**:
- Update PluginContext to not use lifetime parameters
- Update all trait implementations to match

**Validation**:
```bash
cargo check -p ricecoder-tui
# Should eliminate lifetime mismatch errors in Plugin implementations
```

## Phase 5: Final Validation (60 minutes)

### Step 5.1: Compilation Validation (15 minutes)
```bash
cargo check -p ricecoder-tui
cargo check --workspace
```

**Expected Result**: Exit code 0, no compilation errors

### Step 5.2: Quality Validation (15 minutes)
```bash
cargo clippy -p ricecoder-tui
cargo clippy --workspace
cargo fmt --check -p ricecoder-tui
```

**Expected Result**: No new warnings, formatting correct

### Step 5.3: Functional Validation (15 minutes)
```bash
cargo test -p ricecoder-tui
cargo test --workspace --exclude ricecoder-integration-tests
```

**Expected Result**: All tests pass

### Step 5.4: Integration Validation (15 minutes)
```bash
cargo build --workspace
cargo run --bin ricecoder --help
```

**Expected Result**: Workspace builds, basic CLI works

## Troubleshooting

### If Compilation Fails After a Fix
1. **Check syntax**: Ensure changes are syntactically correct
2. **Verify imports**: Make sure required imports are present
3. **Check dependencies**: Ensure related changes are complete
4. **Revert and retry**: Use git to revert and try alternative approach

### If Tests Fail
1. **Identify failing tests**: Run with `-- --nocapture` for details
2. **Check logic changes**: Verify behavior changes are correct
3. **Review dependencies**: Ensure test dependencies still work
4. **Update tests**: Modify tests if behavior legitimately changed

### If Performance Issues
1. **Profile changes**: Use cargo flamegraph or similar tools
2. **Identify bottlenecks**: Focus on ownership changes
3. **Optimize clones**: Consider Arc or other sharing strategies
4. **Document trade-offs**: Note performance vs correctness decisions

## Rollback Procedures

### Single Fix Rollback
```bash
git checkout HEAD~1  # Revert last commit
# Or manually undo the specific change
cargo check -p ricecoder-tui  # Verify rollback
```

### Phase Rollback
```bash
git reset --hard <phase_start_commit>
# Re-implement phase with corrected approach
```

### Emergency Rollback
```bash
git reset --hard <safe_commit>
# Assess damage and create recovery plan
```

## Success Checklist

- [ ] Phase 1: 5 issues resolved (FileOperation, Theme, Async, JobOutput, Discriminant)
- [ ] Phase 2: 1 issue resolved (JobTask patterns)
- [ ] Phase 3: 2 issues resolved (Ownership, Mutable borrows)
- [ ] Phase 4: 1 issue resolved (Plugin lifetimes)
- [ ] Phase 5: All validation checks pass
- [ ] ricecoder-tui compiles without errors
- [ ] Full workspace builds successfully
- [ ] All tests pass
- [ ] No quality regressions
- [ ] Documentation updated

## Final Commands

After successful implementation:
```bash
# Mark spec as complete
echo "✅ RiceCoder Final Error Resolution - COMPLETE"

# Update project status
# Close related issues
# Update documentation
```

## Support Resources

- **Rust Documentation**: https://doc.rust-lang.org/
- **async_trait Crate**: https://docs.rs/async_trait/latest/async_trait/
- **Stack Overflow**: Search for specific error messages
- **GitHub Issues**: Check dtolnay/async_trait for lifetime issues

## Completion Confirmation

**When all phases complete successfully**:
1. Update spec status to "COMPLETED"
2. Close the specification
3. Update project documentation
4. Communicate completion to stakeholders

**The RiceCoder workspace is now fully compilable and ready for continued development!** 🎉</content>
<parameter name="filePath">.kiro/specs/ricecoder-error-resolution-final/implementation_guide.md