# Agent Context Configuration

**Purpose**: Defines the specific context and steering required for the RiceCoder TUI Improvement feature. Load these files to establish the working environment.

## Required Steering

Load these files to understand the development standards and guidelines:

- [Specification Process](../../detailed-steering/specification-process.md) - Spec-driven development workflow
- [RiceCoder Code Reuse](../../detailed-steering/ricecoder-reuse.md) - Reuse strategies from automation crate
- [RiceCoder Wiki Documentation](../../detailed-steering/ricecoder-wiki-documentation.md) - Documentation requirements
- [Rust Code Quality](../../detailed-steering/rust-code-quality.md) - Rust standards and patterns
- [Rust CLI Patterns](../../detailed-steering/rust-cli-patterns.md) - TUI and CLI design patterns
- [Quality Standards](../../detailed-steering/quality-standards.md) - Testing and linting standards
- [Code Review Standards](../../detailed-steering/code-review-standards.md) - Review guidelines
- [Architecture Standards](../../detailed-steering/architecture-standards.md) - Architecture and layering

## Feature Specifications

Load these files to understand the feature requirements and design:

- [Tasks](./tasks.md) - Implementation plan and task tracking
- [Requirements](./requirements.md) - detailed feature requirements
- [Design](./design.md) - Technical architecture and data models

## Coding Standards & Quality Requirements

### Test Code Separation
- **CRITICAL RULE**: Do not write test code inside source files
- **All test code MUST always be placed in dedicated test files** located under the `tests/` directory
- **Source directories MUST contain only production code** and never mixed-purpose content
- **Test files** should be named with `_tests.rs` suffix and placed in `tests/` directory
- **Property tests** should be named with `_properties.rs` suffix
- **Integration tests** should be named with `_integration.rs` suffix

### Code Organization
- **Source files**: `src/` directory - production code only
- **Test files**: `tests/` directory - all test code
- **Benchmarks**: `benches/` directory - performance tests
- **Examples**: `examples/` directory - example usage
- **Documentation**: `docs/` directory - project documentation

## Specification-Driven Development Process

Before implementing any feature, always follow this process:

### 1. Requirements Analysis
- Always read and understand the full requirements document before starting implementation
- Map each requirement to specific implementation tasks
- Verify that all acceptance criteria will be met

### 2. Design Compliance
- Follow the exact design specification including:
  - Property tests as specified
  - Data structures as designed
  - APIs as specified
- Do not modify the design unless explicitly permitted

### 3. Implementation Process
- Implement exactly what is specified in the design
- Write tests that match the specification
- Do not "fix" specification errors without explicit approval

### 4. Testing Requirements
- All property tests from design must pass exactly as specified
- Unit tests must cover all new functionality
- Integration with existing codebase must be verified

### 5. Error Handling
If a specification appears to have mathematical/logical errors:
1. Document the issue precisely with specific examples
2. Report to the user for decision on how to proceed
3. Implement as closely as possible to specification until directed otherwise
4. Do not modify the specification without explicit approval from the user

## Current Task: Scroll Management Enhancement

For the current scroll management enhancement, ensure:

1. **Fetch all related documents before implementation**:
   - Requirements: `.kiro/specs/ricecoder-tui-improvement/requirements.md`
   - Design: `.kiro/specs/ricecoder-tui-improvement/design.md`
   - Tasks: `.kiro/specs/ricecoder-tui-improvement/tasks.md`
   - Agents: `.kiro/specs/ricecoder-tui-improvement/AGENTS.md`

2. **Implement exactly as specified**:
   - Page Up/Down scrolling
   - Mouse wheel support
   - Ctrl+U/D half-page scrolling
   - Scroll position indicators
   - Auto-scroll features
   - Terminal resize handling

3. **Property Tests**:
   - Property 10 (Scroll Position Preservation) must pass exactly as specified
   - **If mathematical/logical errors are identified in the specification**:
     - Document the issue precisely with specific examples
     - Report to the user for decision on how to proceed
     - Do not modify the specification without explicit approval
     - Continue with implementation as specified until directed otherwise

## Actionable Loading Command

To load all necessary context for this feature, use the following paths:

```
.kiro/detailed-steering/specification-process.md
.kiro/detailed-steering/ricecoder-reuse.md
.kiro/detailed-steering/ricecoder-wiki-documentation.md
.kiro/detailed-steering/rust-code-quality.md
.kiro/detailed-steering/rust-cli-patterns.md
.kiro/detailed-steering/quality-standards.md
.kiro/detailed-steering/code-review-standards.md
.kiro/detailed-steering/architecture-standards.md
.kiro/specs/ricecoder-tui-improvement/tasks.md
.kiro/specs/ricecoder-tui-improvement/requirements.md
.kiro/specs/ricecoder-tui-improvement/design.md
```

## Workflow & Traceability


#### Retro Reviews

1. **Retro-Review**: when explicitly requested by the user, briefly review the immediately preceding completed tasks to ensure no regressions or missed requirements.
    - Check if the code matches the design and requirements.
    - If gaps are found, add remediation sub-tasks to `tasks.md`.
    - If systematic issues are found, update `design.md` and `requirements.md`.
2.  **Select Task**: Pick the next pending task from `tasks.md`.
3.  **Identify Requirement**: Find the linked Requirement ID (e.g., `req-3.1`) in `tasks.md` and read its definition in `requirements.md`.
4.  **Consult Design**: Locate the corresponding architectural component, data model, or property test in `design.md`.
5.  **Implement**: Write code that fulfills the requirement using the pattern defined in the design.
6.  **Verify**: Ensure the implementation passes the specific validation criteria (tests/properties) from the design.
