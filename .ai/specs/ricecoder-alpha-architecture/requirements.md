# Requirements: RiceCoder Alpha Architecture Consolidation

## Document Information

- **Feature Name**: RiceCoder Alpha Architecture Consolidation
- **Version**: 1.0
- **Date**: 2025-12-25
- **Author**: AI (Principal Rust Architect)
- **Stakeholders**: RiceCoder development team
- **Related Documents**: 
  - Context: `context/findings.md`
  - Original Draft: `context/req-draft-1.md`
  - Archived Predecessor: `.ai/archived-specs/ricecoder-alpha-solid-ddd/`

## Introduction

### Feature Summary

Systematically audit, document, standardize, and gap-analyze all 55 RiceCoder crates to achieve a Beta-ready state with faithful OpenCode TUI parity.

### Business Value

- **Quality Improvement**: Resolve 7 known issues from Alpha phase
- **Maintainability**: Consistent documentation and test organization across all crates
- **Feature Parity**: TUI matches OpenCode's UX for familiar user experience
- **Technical Debt Reduction**: Address deferred tasks and architectural violations

### Scope

**In Scope**:
- All 55 crates under `projects/ricecoder/crates/*`
- Test reconstruction and documentation updates
- Cross-project gap analysis against `projects/*`
- TUI alignment with OpenCode
- Wiki documentation alignment
- Product naming neutrality enforcement

**Out of Scope**:
- Production hardening beyond Alpha
- SurrealDB implementation (complex Windows compilation)
- CLI DDD full refactoring (~2-4 weeks effort)
- Beta TUI UX redesign (Alpha = faithful clone)

---

## Requirements

### Requirement 1: Workspace Test Reliability

**User Story:** As a developer, I want `cargo test --workspace` to complete reliably, so that I can validate changes across the entire codebase.

#### Acceptance Criteria

1. WHEN `cargo test --workspace` is executed THEN RiceCoder SHALL complete all tests within 10 minutes
2. IF a test exceeds 60 seconds THEN RiceCoder SHALL mark it with `#[timeout]` attribute or document the reason
3. WHEN tests complete THEN RiceCoder SHALL report zero failures on all passing crates
4. IF a test hangs THEN RiceCoder SHALL provide isolation mechanism (`--test-threads=1`) documentation

#### Additional Details
- **Priority**: High
- **Complexity**: Medium
- **Dependencies**: None
- **Assumptions**: Hanging test is in ricegrep integration tests or async tests
- **Issue Reference**: findings.md Issue #1

---

### Requirement 2: Test Suite Reconstruction

**User Story:** As a developer, I want comprehensive test coverage for all public APIs, so that I can confidently refactor and extend the codebase.

#### Acceptance Criteria

1. WHEN a public API exists THEN RiceCoder SHALL have corresponding test coverage
2. WHEN API changes occur THEN RiceCoder SHALL update corresponding tests in the same commit
3. WHEN new tests are added THEN RiceCoder SHALL place them in `tests/` directory (not inline `#[cfg(test)]`)
4. IF inline tests exist THEN RiceCoder SHALL migrate them to `tests/` or document as explicit exceptions

#### Coverage Targets by Layer

| Layer | Target | Tests Required |
|-------|--------|----------------|
| Domain | ≥90% | Property tests, contract tests, value objects |
| Application | ≥85% | Use case tests with mocked repositories |
| Infrastructure | ≥80% | Integration tests for external I/O |
| Presentation | ≥75% | Widget tests, CLI command tests |

#### Additional Details
- **Priority**: High
- **Complexity**: High
- **Dependencies**: Requirement 1 (reliable test execution)
- **Assumptions**: ~50+ deleted test files need reconstruction
- **Issue Reference**: findings.md Issues #2, #7

---

### Requirement 3: Module Declaration Consistency

**User Story:** As a developer, I want module declarations to match actual file structure, so that I can navigate and understand the codebase.

#### Acceptance Criteria

1. WHEN a module is declared in `lib.rs` THEN RiceCoder SHALL have corresponding file or folder
2. IF a module file is removed THEN RiceCoder SHALL remove its declaration in the same commit
3. WHEN `cargo build` runs THEN RiceCoder SHALL produce zero "file not found" module errors
4. WHILE auditing crates THEN RiceCoder SHALL verify all declared modules exist

#### Additional Details
- **Priority**: Low
- **Complexity**: Low
- **Dependencies**: None
- **Assumptions**: Issue known in `ricecoder-benchmark/src/lib.rs`
- **Issue Reference**: findings.md Issue #3

---

### Requirement 4: TUI Image Crate Compatibility

**User Story:** As a developer, I want the TUI crate to compile with `--all-features`, so that I can use all TUI capabilities including image display.

#### Acceptance Criteria

1. WHEN `cargo build --all-features` is executed on `ricecoder-tui` THEN RiceCoder SHALL compile successfully
2. IF `ratatui-image` uses image 0.25.x API THEN RiceCoder SHALL update `image_widget.rs` accordingly
3. WHEN image API changes THEN RiceCoder SHALL update widget code in the same commit

#### Additional Details
- **Priority**: Medium
- **Complexity**: Medium
- **Dependencies**: None
- **Assumptions**: API mismatch between ratatui-image 0.25.x and code using 0.24.x
- **Issue Reference**: findings.md Issue #6
- **File**: `crates/ricecoder-tui/src/image_widget.rs`

---

### Requirement 5: CLI Architecture Documentation

**User Story:** As an architect, I want the CLI DDD violation documented with a migration plan, so that technical debt is visible and addressable.

#### Acceptance Criteria

1. WHEN CLI architecture is queried THEN wiki SHALL explain current state (20+ infrastructure deps)
2. IF refactoring is planned for Beta THEN wiki SHALL contain detailed migration steps
3. WHEN DDD violations are documented THEN documentation SHALL include rationale for acceptance

#### Additional Details
- **Priority**: Low
- **Complexity**: Low (documentation only)
- **Dependencies**: None
- **Assumptions**: Full refactoring (~2-4 weeks) deferred to Beta
- **Issue Reference**: findings.md Issue #5

---

### Requirement 6: Crate Documentation Standardization

**User Story:** As a developer, I want each crate to have consistent documentation, so that I can understand purpose, layer, and dependencies quickly.

#### Acceptance Criteria

1. WHEN a crate exists THEN RiceCoder SHALL have README.md with purpose, DDD layer, dependencies, key types
2. WHEN a crate is processed THEN RiceCoder SHALL add entry to wiki `Crate-Index.md`
3. WHEN public types/traits/functions exist THEN RiceCoder SHALL have `///` doc comments
4. WHILE documenting THEN RiceCoder SHALL enforce reality-first rule (docs match code)

#### Documentation Template

Each crate README SHALL include:
- Purpose (one paragraph)
- DDD Layer classification
- Responsibilities list
- Internal dependencies (RiceCoder crates)
- External dependencies (third-party crates)
- Key types and traits

#### Additional Details
- **Priority**: Medium
- **Complexity**: Medium
- **Dependencies**: None
- **Assumptions**: 55 crates require documentation audit

---

### Requirement 7: Product Naming Neutrality

**User Story:** As a maintainer, I want internal code to use neutral terminology, so that RiceCoder is not coupled to external product names.

#### Acceptance Criteria

1. WHEN internal code (types, modules, functions) exists THEN RiceCoder SHALL use RiceCoder-specific or domain-neutral names
2. IF external product names are found THEN RiceCoder SHALL rename to neutral terms (except in adapters)
3. WHERE adapter modules exist THEN RiceCoder MAY use product names in format `{product}_adapter`
4. WHEN documentation references external products THEN RiceCoder SHALL limit to compatibility sections

#### Naming Examples

| Avoid | Prefer |
|-------|--------|
| `kiro_session` | `assistant_session` |
| `CursorAdapter` | `IdeAdapter` or `ExternalEditorAdapter` |
| "Implements Kiro's spec format" | "Implements spec-driven workflow format" |

#### Additional Details
- **Priority**: Medium
- **Complexity**: Medium
- **Dependencies**: Requirement 6 (documentation)
- **Assumptions**: Some external references exist in current codebase

---

### Requirement 8: TUI OpenCode Alignment (Alpha)

**User Story:** As a user, I want the RiceCoder TUI to behave like OpenCode's TUI, so that I have a familiar and consistent experience.

#### Acceptance Criteria

1. WHEN user sends a message THEN TUI SHALL display AI response stream
2. WHEN AI uses tools THEN TUI SHALL display tool invocation and results (collapsible)
3. WHEN user presses Tab THEN TUI SHALL switch between available agents
4. WHEN agent changes THEN TUI SHALL indicate current agent visually
5. WHEN user types THEN input SHALL appear in input area
6. WHEN user presses Enter THEN message SHALL be sent
7. WHEN user presses Shift+Enter THEN newline SHALL be inserted
8. IF tool fails THEN TUI SHALL show error clearly

#### Views Required

| View | Priority | OpenCode Equivalent |
|------|----------|---------------------|
| Main Chat | P0 | Thread view with message history |
| Input Area | P0 | Multi-line input with keybindings |
| Tool Output | P0 | Collapsible tool result display |
| File Diff | P1 | Inline diff display for edits |
| Project Info | P1 | Current project/session status |
| Help/Keys | P1 | Keybinding reference overlay |
| Agent Selector | P1 | Tab-based agent switching |

#### Keybindings Required

| Key | Action |
|-----|--------|
| Tab | Switch agents (build/plan) |
| Ctrl+C | Cancel current operation |
| Ctrl+D | Exit (with confirmation) |
| Enter | Send message |
| Shift+Enter | Newline in input |
| Ctrl+L | Clear screen |
| ? / Ctrl+? | Help overlay |

#### Additional Details
- **Priority**: High
- **Complexity**: High
- **Dependencies**: Requirement 4 (image crate fix)
- **Assumptions**: Implementation in Rust + ratatui, design reference exclusively from `projects/opencode/`

---

### Requirement 9: Cross-Project Gap Analysis

**User Story:** As an architect, I want to identify features and implementation patterns from other workspace projects, so that RiceCoder can adopt best practices.

#### Acceptance Criteria

1. WHEN analyzing RiceCoder crates THEN RiceCoder SHALL compare against `projects/*` repositories
2. WHEN useful implementation is found THEN RiceCoder SHALL translate to Rust pseudocode
3. WHEN gap analysis completes THEN RiceCoder SHALL create `wiki/Alpha-Full-Gap-Analysis.md`
4. WHERE `ricecoder-tui` is analyzed THEN RiceCoder SHALL use ONLY `projects/opencode/` as reference

#### Projects for Analysis

| Project | Language | Relevance |
|---------|----------|-----------|
| `opencode` | TypeScript | TUI reference (exclusive), general patterns |
| `mgrep` | TypeScript | Search patterns, CLI patterns |
| `zed` | Rust | Large Rust codebase patterns |
| `helix` | Rust | Editor/TUI patterns |
| `lapce` | Rust | Editor/IDE patterns |

#### Gap Types to Identify

- **Feature Gaps**: Present in other projects, missing/weaker in RiceCoder
- **Implementation Gaps**: RiceCoder has feature but implementation less mature

#### Additional Details
- **Priority**: Medium
- **Complexity**: High
- **Dependencies**: Requirement 6 (crate documentation)
- **Assumptions**: Gap analysis informs future specs

---

### Requirement 10: Security and Quality Audit

**User Story:** As a security-conscious developer, I want the codebase audited for vulnerabilities and license compliance, so that RiceCoder is production-safe.

#### Acceptance Criteria

1. WHEN security audit runs THEN `cargo audit` SHALL produce zero vulnerabilities
2. WHEN license check runs THEN `cargo deny check` SHALL pass compliance
3. WHEN `cargo clippy --workspace` runs THEN RiceCoder SHALL produce zero warnings
4. IF vulnerabilities are found THEN RiceCoder SHALL document remediation plan

#### Additional Details
- **Priority**: High
- **Complexity**: Low
- **Dependencies**: Requirement 1 (workspace test reliability)
- **Assumptions**: Security tooling installed (cargo-audit, cargo-deny)
- **Deferred Task Reference**: Task 5.2.6 from Alpha spec

---

## Non-Functional Requirements

### Performance Requirements

1. WHEN `cargo test --workspace` runs THEN RiceCoder SHALL complete within 10 minutes
2. WHEN `cargo build --workspace` runs THEN RiceCoder SHALL complete within 5 minutes on CI

### Reliability Requirements

1. WHEN tests pass locally THEN tests SHALL pass on CI
2. IF test failures occur THEN RiceCoder SHALL provide clear error messages

### Maintainability Requirements

1. WHEN code changes THEN documentation SHALL be updated in same PR
2. WHEN tests change THEN testing docs SHALL be updated
3. IF reality differs from docs THEN docs SHALL be considered WRONG (fix docs)

---

## Constraints and Assumptions

### Technical Constraints

- Implementation in Rust (edition 2021)
- TUI implementation in ratatui (not porting TypeScript)
- Windows + Linux + macOS support required
- In-memory persistence sufficient (SurrealDB deferred)

### Business Constraints

- CLI DDD refactoring deferred to Beta (~2-4 weeks effort)
- Alpha TUI = faithful OpenCode clone (Beta = RiceCoder improvements)
- Mutation testing deferred (coverage measurement first)

### Assumptions

- 55 crates exist under `projects/ricecoder/crates/*`
- OpenCode TUI is the exclusive design reference for Alpha
- Security tooling available (cargo-audit, cargo-deny, clippy)
- ~50+ test files deleted need reconstruction

---

## Success Criteria

### Definition of Done

- [ ] All 55 crates have README with purpose, layer, dependencies
- [ ] Wiki Crate-Index.md has entries for all crates
- [ ] `cargo test --workspace` completes within 10 minutes with zero failures
- [ ] `cargo clippy --workspace` produces zero warnings
- [ ] `cargo audit` produces zero vulnerabilities
- [ ] TUI core chat flow matches OpenCode behaviorally
- [ ] Agent switching (Tab) works as in OpenCode
- [ ] Gap analysis wiki page exists
- [ ] Product naming neutrality enforced across codebase

### Acceptance Metrics

- Test coverage: Domain ≥90%, Application ≥85%, Infrastructure ≥80%, Presentation ≥75%
- Documentation: 100% of public types have doc comments
- Compliance: Zero security vulnerabilities, license compliance passing

---

## Glossary

| Term | Definition |
|------|------------|
| DDD | Domain-Driven Design - architectural pattern with Domain, Application, Infrastructure, Presentation layers |
| EARS | Easy Approach to Requirements Syntax - WHEN/IF/THEN/SHALL format |
| SOLID | SRP, OCP, LSP, ISP, DIP - object-oriented design principles |
| TUI | Terminal User Interface |
| MCP | Model Context Protocol |
| Alpha | Current development phase (consolidation) |
| Beta | Next development phase (improvements) |

---

## Requirements Review Checklist

### Completeness
- [x] All user stories have clear roles, features, and benefits
- [x] Each requirement has specific acceptance criteria using EARS format
- [x] Non-functional requirements are addressed
- [x] Success criteria are defined and measurable

### Quality
- [x] Requirements are written in active voice
- [x] Each acceptance criterion is testable
- [x] Requirements avoid implementation details
- [x] Terminology is consistent throughout

### Traceability
- [x] Requirements are numbered and organized
- [x] Dependencies between requirements are clear
- [x] Requirements link to findings.md issues
- [x] Assumptions and constraints are documented
