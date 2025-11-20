# M5-1: Snapshot Testing Phase 2 — Feature Requirements

## Introduction

Snapshot Testing Phase 2 provides core snapshot creation, comparison, normalization, and approval capabilities for regression detection. This feature enables developers to capture expected outputs and automatically detect when code changes produce unintended differences, reducing manual testing effort and catching regressions early.

**Parent Requirements**: See `../../requirements.md` (REQ-M5-1)

## Glossary

- **Snapshot**: A serialized representation of expected output (text, JSON, binary) captured at a point in time
- **Regression**: An unintended change in system behavior or output compared to a previous version
- **Normalization**: The process of transforming snapshot differences to remove noise and false positives (e.g., timestamps, IDs, whitespace)
- **Approval**: The act of accepting a snapshot difference as intentional and updating the stored snapshot
- **False Positive**: A reported difference that is not a true regression (e.g., expected formatting changes)
- **Snapshot Store**: The persistent storage location where snapshots are maintained (typically `.snapshots/` directory)

## Feature Requirements

### Requirement F5-1-1: Create Snapshots

**User Story**: As a developer, I want snapshots created automatically so that I can establish a baseline for regression detection.

**Acceptance Criteria**:

1. **REQ-F5-1-1.1**: WHEN code is generated for the first time, THE system SHALL create a snapshot file in the Snapshot Store
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

2. **REQ-F5-1-1.2**: WHEN a snapshot is created, THE system SHALL include metadata (timestamp, generator version, content hash)
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

3. **REQ-F5-1-1.3**: WHEN a snapshot file already exists, THE system SHALL preserve the existing snapshot and prepare for comparison
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

### Requirement F5-1-2: Compare Snapshots

**User Story**: As a developer, I want snapshots compared automatically so that I can identify when code changes produce different outputs.

**Acceptance Criteria**:

1. **REQ-F5-1-2.1**: WHEN code is generated and a snapshot exists, THE system SHALL compare the generated output with the stored snapshot
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

2. **REQ-F5-1-2.2**: WHEN snapshots match, THE system SHALL report success with no differences detected
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

3. **REQ-F5-1-2.3**: WHEN snapshots differ, THE system SHALL generate a detailed difference report showing added, removed, and modified content
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

4. **REQ-F5-1-2.4**: WHEN differences are reported, THE system SHALL indicate the severity (minor formatting vs. structural changes)
   - Priority: Should Have
   - Traceability: REQ-M5-1.1

### Requirement F5-1-3: Normalize Differences

**User Story**: As a developer, I want differences normalized so that false positives from expected variations are eliminated.

**Acceptance Criteria**:

1. **REQ-F5-1-3.1**: WHEN differences are detected, THE system SHALL apply normalization rules to remove noise (timestamps, UUIDs, whitespace variations)
   - Priority: Must Have
   - Traceability: REQ-M5-1.2

2. **REQ-F5-1-3.2**: WHEN normalization is applied, THE system SHALL preserve the original difference for audit purposes
   - Priority: Should Have
   - Traceability: REQ-M5-1.2

3. **REQ-F5-1-3.3**: WHERE custom normalization rules are defined, THE system SHALL apply them in addition to default rules
   - Priority: Should Have
   - Traceability: REQ-M5-1.2

4. **REQ-F5-1-3.4**: WHEN all differences are normalized away, THE system SHALL report the snapshot as matching
   - Priority: Must Have
   - Traceability: REQ-M5-1.2

### Requirement F5-1-4: Approve Snapshot Updates

**User Story**: As a developer, I want to approve snapshot differences so that intentional changes are accepted and stored.

**Acceptance Criteria**:

1. **REQ-F5-1-4.1**: IF differences are detected and deemed intentional, THEN THE system SHALL provide an approval mechanism to accept the changes
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

2. **REQ-F5-1-4.2**: WHEN a snapshot is approved, THE system SHALL update the stored snapshot with the new output
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

3. **REQ-F5-1-4.3**: WHEN a snapshot is approved, THE system SHALL record the approval action with timestamp and approver information
   - Priority: Should Have
   - Traceability: REQ-M5-1.1

4. **REQ-F5-1-4.4**: IF a snapshot update is rejected, THEN THE system SHALL preserve the original snapshot and report the rejection
   - Priority: Must Have
   - Traceability: REQ-M5-1.1

---

**Last Updated**: November 20, 2025
