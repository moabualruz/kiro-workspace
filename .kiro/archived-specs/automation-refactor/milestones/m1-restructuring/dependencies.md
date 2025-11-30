# Dependencies: Milestone 1 - Project Restructuring

## Milestone-Level Dependencies

### Upstream (What M1 needs)

| Dependency | Type | Status | Impact |
|------------|------|--------|--------|
| None | - | - | M1 is first milestone |

### Downstream (What needs M1)

| Dependent | Type | Impact |
|-----------|------|--------|
| M2 (Code Modernization) | Milestone | Blocking |
| All subsequent milestones | Milestones | Blocking |

## Feature Dependencies

### Within M1

```
Filesystem Reorganization → Test Code Extraction → Import Path Updates
```

**Rules**:

- Filesystem Reorganization must complete before Test Code Extraction
- Test Code Extraction must complete before Import Path Updates
- All features must complete before M1 is marked COMPLETE

## Task Dependencies

### Task-Level Dependencies

#### 1.1 → 1.2 (Finish-to-Start)

- Task 1.1 (Analyze Current Structure) must complete before Task 1.2 (Create New Directory Structure)
- Reason: Need to understand current structure before creating new one

#### 1.2 → 1.3 (Finish-to-Start)

- Task 1.2 (Create New Directory Structure) must complete before Task 1.3 (Extract Test Code)
- Reason: Need directory structure in place before extracting tests

#### 1.3 → 1.4 (Finish-to-Start)

- Task 1.3 (Extract Test Code) must complete before Task 1.4 (Move Configuration)
- Reason: Test extraction is critical path

#### 1.4 → 1.5 (Finish-to-Start)

- Task 1.4 (Move Configuration) must complete before Task 1.5 (Update Import Paths)
- Reason: Need all files in place before updating imports

## Critical Path

```
1.1 (Analyze) → 1.2 (Create) → 1.3 (Extract) → 1.4 (Move) → 1.5 (Update)
```

**Total Duration**: 40 hours (8 hours + 8 hours + 16 hours + 4 hours + 4 hours)

## Parallel Opportunities

None - all tasks are sequential on critical path.

## Risk Mitigation

| Risk | Mitigation |
|------|-----------|
| Test extraction fails | Automated extraction with manual verification |
| Import path updates break compilation | Incremental updates with validation |
| Binary size doesn't reduce | Verify test code extraction completeness |

## Updated: 2024-11-21
