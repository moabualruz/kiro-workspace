# CLI Integration Research — M4 Standards System

**Task**: 18. Research CLI Integration  
**Date**: November 20, 2025  
**Status**: Complete

## Overview

This document provides research findings for integrating the M4 Standards System into the CLI framework. The research covers the existing CLI architecture, command patterns, and integration points for standards commands.

## Design Sections Reviewed

### Design Section: CLI Architecture

From `design.md`:

- **Integration Points**: Standards validation occurs after code generation, enforcement can block generation, CLI commands available in CLI, all actions logged for audit
- **System Components**: Standards Validator, Enforcer, Config Manager, Compliance Reporter, Exception Manager, Audit Logger
- **Responsibilities**: Each component has clear CLI command mappings

### Design Section: Standards Commands

From `design.md`:

- **Standards Validator (M4-1)**: Validates code against standards, reports violations with location and severity
- **Standards Enforcer (M4-2)**: Enforces standards during generation, blocks on critical violations
- **Standards Config Manager (M4-3)**: Manages definitions, versions, profiles, import/export
- **Compliance Reporter (M4-4)**: Generates reports, tracks trends, exports data
- **Exception Manager (M4-5)**: Manages exception requests, approval workflow, scope enforcement

## Requirements Reviewed

### Requirement REQ-P-7.1: CLI Commands

From `requirements.md`:

- Standards commands must be available in CLI
- Commands should support validation, enforcement, configuration, reporting, and exception management
- Commands should integrate with generation workflow
- Commands should provide clear feedback and error messages

## Existing CLI Architecture Analysis

### Current CLI Structure

**Location**: `automation/src/cli/`

**Key Components**:

1. **Parser** (`parser.rs`):
   - Uses Clap framework for declarative command parsing
   - Defines `Commands` enum with all top-level commands
   - Supports hierarchical subcommands
   - Provides automatic validation and help generation

2. **Router** (`router.rs`):
   - Routes parsed commands to appropriate handlers
   - Implements hierarchical command routing
   - Supports nested subcommands
   - Delegates to specific command handlers

3. **Standards Commands** (`standards_commands.rs`):
   - Already defines `StandardsCommands` enum with subcommands
   - Includes: List, Enable, Disable, Audit, Report, Define, Validate, Version, Profile, Import, Export
   - Uses Clap derive macros for argument parsing

4. **Standards CLI Handler** (`standards_cli.rs`):
   - Implements handlers for standards commands
   - Currently has: `handle_list`, `handle_enable`, `handle_disable`, `handle_audit_query`, `handle_compliance_report`
   - Provides basic implementations with placeholder logic

5. **Compliance Commands** (`compliance_commands.rs`):
   - Separate module for compliance-specific commands
   - Includes: Report, Trends, Projects, Export, Audit, Verify, Stats

6. **Exception Commands** (`exception_commands.rs`):
   - Separate module for exception management commands
   - Includes: Request, List, Approve, Reject, Check, Report

7. **Validation Commands** (`validation_commands.rs`):
   - Separate module for validation commands
   - Includes: Code, Schema, Standards

### Command Routing Pattern

**Pattern**:

```
CLI Input
  ↓
Parser (parser.rs) - Parses arguments into Commands enum
  ↓
Router (router.rs) - Routes to appropriate handler
  ↓
Handler (standards_cli.rs, etc.) - Implements command logic
  ↓
Output - Displays results or errors
```

**Example Flow**:

```
$ wst standards list --language typescript
  ↓
CliParser::parse() → Commands::Standards(StandardsCommands::List { language: Some("typescript") })
  ↓
CommandRouter::route() → route_standards()
  ↓
handle_standards_list(Some("typescript"))
  ↓
StandardsCliHandler::handle_list()
  ↓
Display standards list
```

### Existing Standards Commands

**Already Defined** in `standards_commands.rs`:

1. **List**: List configured standards with optional language filter
2. **Enable**: Enable a specific standard
3. **Disable**: Disable a specific standard
4. **Audit**: Query audit logs with filters
5. **Report**: Generate compliance report
6. **Define**: Define a new standard (interactive or from file)
7. **Validate**: Validate standard definitions
8. **Version**: Manage standard versions
9. **Profile**: Manage standard profiles
10. **Import**: Import standards from external sources
11. **Export**: Export standards for sharing

### Existing Handler Implementations

**Currently Implemented** in `standards_cli.rs`:

- `handle_list()` - Lists standards with basic table output
- `handle_enable()` - Enables a standard with validation
- `handle_disable()` - Disables a standard with validation
- `handle_audit_query()` - Queries audit logs
- `handle_compliance_report()` - Generates compliance report with export

**Partially Implemented** in `router.rs`:

- `handle_standards_define()` - Stub for standard definition
- `handle_standards_validate()` - Stub for validation
- `handle_standards_version()` - Stub for version management
- `handle_standards_profile()` - Stub for profile management
- `handle_standards_import()` - Stub for import
- `handle_standards_export()` - Stub for export

### Integration Points

**1. Generation Workflow Integration**:

- Standards validation occurs after code generation
- Standards enforcement can block generation
- Location: `automation/src/commands/generation.rs`
- Integration point: Call validator/enforcer after code generation

**2. Approval Workflow Integration**:

- Standards enforcement can block generation until resolved
- Location: `automation/src/commands/generation.rs`
- Integration point: Check enforcement result before approval

**3. Audit System Integration**:

- All standards actions logged for compliance
- Location: `automation/src/standards/audit.rs`
- Integration point: Log all CLI command executions

**4. Learning System Integration**:

- Compliance data informs pattern extraction
- Location: `automation/src/learning/`
- Integration point: Feed compliance metrics to learning system

## Best Practices Researched

### CLI Design Patterns

**1. Command Hierarchy**:

- Top-level commands (project, entity, generate, standards)
- Subcommands (list, enable, disable, etc.)
- Options and flags for customization
- Consistent naming conventions

**2. Error Handling**:

- Clear error messages with context
- Suggestions for resolution
- Proper exit codes (0 for success, non-zero for failure)
- Structured error output (text or JSON)

**3. Output Formatting**:

- Human-readable text output by default
- JSON output for machine parsing
- CSV output for data export
- Consistent table formatting

**4. User Feedback**:

- Progress indicators for long operations
- Confirmation prompts for destructive actions
- Summary of actions taken
- Audit trail of changes

### Standards CLI Best Practices

**1. Standards Management**:

- List standards with status and severity
- Enable/disable standards for projects
- Define standards interactively or from files
- Validate standard definitions before use

**2. Compliance Reporting**:

- Generate reports with filtering options
- Export reports in multiple formats
- Track trends over time
- Identify non-compliant projects

**3. Exception Management**:

- Request exceptions with rationale
- Approve/reject with audit trail
- Enforce exception scope
- Track usage and expiration

**4. Audit Logging**:

- Log all standards actions
- Query logs with filters
- Verify audit trail integrity
- Export audit logs for compliance

## Recommended Approach

### Phase 1: Complete Handler Implementations

**Objective**: Implement all handler methods in `router.rs` and `standards_cli.rs`

**Tasks**:

1. Implement `handle_standards_define()` - Support interactive and file-based definition
2. Implement `handle_standards_validate()` - Validate standard definitions
3. Implement `handle_standards_version()` - Manage versions and deprecation
4. Implement `handle_standards_profile()` - Create and manage profiles
5. Implement `handle_standards_import()` - Import from various sources
6. Implement `handle_standards_export()` - Export with documentation

**Approach**:

- Use existing patterns from other command handlers
- Delegate to library functions in `automation/src/standards/`
- Provide clear user feedback and error messages
- Support both text and JSON output formats

### Phase 2: Integration with Generation Workflow

**Objective**: Integrate standards validation and enforcement into generation workflow

**Tasks**:

1. Call validator after code generation
2. Call enforcer to check for blocking violations
3. Log validation and enforcement actions
4. Provide user feedback on violations

**Approach**:

- Modify `automation/src/commands/generation.rs`
- Call standards validator/enforcer functions
- Handle violations appropriately (warn or block)
- Update audit logs

### Phase 3: Integration with Approval Workflow

**Objective**: Integrate standards enforcement into approval workflow

**Tasks**:

1. Check enforcement result before approval
2. Block approval if critical violations exist
3. Provide remediation guidance
4. Log approval decisions

**Approach**:

- Modify approval workflow in `automation/src/commands/generation.rs`
- Check exception status for violations
- Provide clear guidance on resolution
- Update audit logs

### Phase 4: CLI Command Implementation

**Objective**: Implement all CLI commands for standards management

**Tasks**:

1. Implement `wst standards list` - List standards
2. Implement `wst standards enable` - Enable standard
3. Implement `wst standards disable` - Disable standard
4. Implement `wst standards define` - Define standard
5. Implement `wst standards validate` - Validate standards
6. Implement `wst standards version` - Manage versions
7. Implement `wst standards profile` - Manage profiles
8. Implement `wst standards import` - Import standards
9. Implement `wst standards export` - Export standards
10. Implement `wst standards audit` - Query audit logs
11. Implement `wst standards report` - Generate reports

**Approach**:

- Use existing handler implementations as base
- Add missing functionality
- Test each command thoroughly
- Provide comprehensive help text

## Implementation Considerations

### 1. Error Handling

- Validate all inputs before processing
- Provide clear error messages with context
- Suggest remediation steps
- Use appropriate exit codes

### 2. Output Formatting

- Support text and JSON output formats
- Use consistent table formatting
- Include timestamps and metadata
- Provide summary statistics

### 3. User Experience

- Provide progress indicators for long operations
- Ask for confirmation on destructive actions
- Show audit trail of changes
- Provide helpful error messages

### 4. Performance

- Cache standards definitions
- Optimize validation performance
- Batch operations where possible
- Provide progress feedback

### 5. Security

- Validate all inputs
- Check permissions for sensitive operations
- Log all actions for audit trail
- Protect sensitive data in output

## Key Findings

### 1. CLI Architecture is Well-Established

- Clear separation of concerns (parser, router, handlers)
- Consistent command patterns
- Hierarchical command structure
- Support for multiple output formats

### 2. Standards Commands Already Defined

- All major commands already in `standards_commands.rs`
- Basic handlers already in `standards_cli.rs`
- Router already routes standards commands
- Integration points identified

### 3. Integration Points Identified

- Generation workflow (after code generation)
- Approval workflow (before approval)
- Audit system (log all actions)
- Learning system (feed compliance metrics)

### 4. Best Practices Established

- Use Clap for command parsing
- Delegate to library functions
- Provide clear user feedback
- Support multiple output formats
- Log all actions for audit trail

## Gaps and Concerns

### 1. Handler Implementations Incomplete

- Many handlers are stubs or placeholders
- Need to implement full functionality
- Need to integrate with library functions
- Need to add error handling

### 2. Integration with Library Functions

- Standards library functions need to be called
- Need to handle library errors appropriately
- Need to map library types to CLI output
- Need to provide user-friendly error messages

### 3. Testing Coverage

- Need unit tests for each handler
- Need integration tests for workflows
- Need end-to-end tests for CLI commands
- Need error case testing

### 4. Documentation

- Need help text for each command
- Need examples for common use cases
- Need troubleshooting guide
- Need API documentation

## Recommendations

### 1. Complete Handler Implementations

Implement all handler methods with full functionality, error handling, and user feedback.

### 2. Integrate with Library Functions

Call standards library functions from handlers, with proper error handling and type mapping.

### 3. Add Comprehensive Testing

Write unit tests for handlers, integration tests for workflows, and end-to-end tests for CLI commands.

### 4. Provide Clear Documentation

Add help text, examples, and troubleshooting guide for all commands.

### 5. Implement Audit Logging

Log all CLI command executions for compliance and debugging.

## Sources

- **CLI Architecture**: `automation/src/cli/` (parser.rs, router.rs, standards_commands.rs)
- **Standards Commands**: `automation/src/cli/standards_commands.rs`
- **Standards Handlers**: `automation/src/commands/standards_cli.rs`
- **Design Document**: `.kiro/specs/automation-completion/milestones/m4-standards-system/design.md`
- **Requirements**: `.kiro/specs/automation-completion/milestones/m4-standards-system/requirements.md`

## Conclusion

The CLI architecture is well-established with clear patterns for command parsing, routing, and handling. Standards commands are already defined in the CLI framework, and basic handlers are in place. The main work involves:

1. Completing handler implementations with full functionality
2. Integrating with library functions
3. Adding comprehensive error handling and user feedback
4. Implementing audit logging
5. Adding comprehensive testing

The existing architecture provides a solid foundation for implementing standards CLI commands following established patterns and best practices.

---

**Research Completed**: November 20, 2025  
**Researcher**: Kiro AI Assistant  
**Status**: Ready for Implementation
