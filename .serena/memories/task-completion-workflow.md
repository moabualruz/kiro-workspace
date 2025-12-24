# Task Completion Workflow

## When a Task is Completed

### 1. Run Quality Checks
```bash
# Format check
cargo fmt --all -- --check

# Linting (must pass with zero warnings)
cargo clippy --all-targets --all-features -- -D warnings

# Run tests
cargo test
```

### 2. Update Spec Files
- Mark subtask `[x]` in `tasks.md`
- Add status note with completion date
- Document files modified
- Update test counts if applicable

### 3. Verify Tests
- All tests passing
- No regressions introduced
- Coverage maintained at 80%+

### 4. Update Agent Routing
If completing a milestone or major task, update `.agent-routing.json`:
- Update `completion_metrics`
- Advance to next task/milestone if applicable
- Update `status` if blocked or complete

## Spec Completion Gates

### Before Marking "Complete"
- [ ] All gap fixes implemented
- [ ] 100% tests passing
- [ ] Zero Clippy warnings
- [ ] Zero rustfmt violations
- [ ] Steering updated for patterns discovered
- [ ] Learning docs updated if new knowledge gained
- [ ] Traceability complete (requirements → code → tests)

## Common Post-Task Actions

### Documentation
- Update README if public API changed
- Add/update doc comments
- Update CHANGELOG if user-facing change

### Performance
- Run benchmarks if performance-critical code changed
- Compare against baselines
- Document any regressions

### Security
- No secrets in code
- Input validation at boundaries
- Audit logging for sensitive operations

## Quick Reference

| Check | Command |
|-------|---------|
| Format | `cargo fmt --all -- --check` |
| Lint | `cargo clippy --all-targets -- -D warnings` |
| Test | `cargo test` |
| Doc | `cargo doc --no-deps` |
| Bench | `cargo bench` |
