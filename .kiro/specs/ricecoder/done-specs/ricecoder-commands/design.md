# Custom Commands - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

**Parent Spec**: `.kiro/specs/ricecoder-cli/`

---

## Overview

Custom Commands provides a template-based system for defining user commands with argument substitution, shell output injection, and file references. Custom Commands is implemented as a module within ricecoder-cli, extending the CLI command system.

**Inspired by**: [OpenCode Commands](https://opencode.ai/docs/commands/)

**Implementation Location**: `ricecoder-cli/src/commands/custom.rs`

---

## Architecture

Custom Commands is implemented as a module within ricecoder-cli:

```text
ricecoder-cli/
├── src/
│   ├── lib.rs
│   ├── router.rs (Command routing)
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── auth.rs
│   │   ├── gen.rs
│   │   ├── refactor.rs
│   │   └── custom.rs        ← Custom Commands module
│   ├── parser.rs
│   └── prompts.rs
```

Command execution pipeline: Parse → Validate → Substitute → Execute → Return

---

## Components and Interfaces

### Command Parser

Parses command definitions from JSON and Markdown formats:

- Parse JSON configuration files
- Parse Markdown code blocks with command metadata
- Validate command structure and required fields
- Extract metadata (name, description, template, agent, model)
- Report parsing errors with clear messages

### Template Engine

Processes command templates with placeholder substitution:

- Substitute `$ARGUMENTS` with all provided arguments
- Substitute `$1`, `$2`, etc. with specific positional arguments
- Inject shell command output via `!command` syntax
- Include file content via `@filename` syntax
- Escape special characters in arguments and output
- Truncate large outputs (shell and file content)
- Handle missing or invalid placeholders

### Command Executor

Executes commands and manages their lifecycle:

- Execute shell commands safely with timeout protection
- Capture and return command output
- Handle command failures and timeouts gracefully
- Prevent shell injection attacks
- Restrict file access to project directory
- Return execution results with status and output

### Command Registry

Manages command definitions and discovery:

- Store command definitions in memory
- Load commands from configuration files
- Provide command discovery and listing
- Display command descriptions and usage information
- Manage command lifecycle (register, unregister, update)

---

## Data Models

### Command Definition

```rust
pub struct CommandDef {
    pub name: String,
    pub description: String,
    pub template: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub subtask: Option<bool>,
}
```

### Execution Context

```rust
pub struct ExecutionContext {
    pub command: CommandDef,
    pub arguments: Vec<String>,
    pub working_dir: PathBuf,
    pub timeout_secs: u64,
}
```

### Execution Result

```rust
pub struct ExecutionResult {
    pub status: ExecutionStatus,
    pub output: String,
    pub error: Option<String>,
    pub duration_ms: u64,
}

pub enum ExecutionStatus {
    Success,
    ArgumentError(String),
    FileNotFound(String),
    ShellCommandFailed(String),
    Timeout,
    InvalidTemplate(String),
}
```

---

## Error Handling

The system handles errors gracefully across all operations:

- **Configuration Errors**: Invalid command definitions reported with context
- **Argument Errors**: Missing or invalid arguments reported with usage information
- **File Errors**: Missing or unreadable files reported with path information
- **Shell Errors**: Command failures reported with exit code and stderr
- **Timeout Errors**: Long-running commands interrupted with timeout notification
- **Template Errors**: Invalid placeholders reported with suggestions

All errors are user-friendly and include actionable guidance.

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Argument Substitution Correctness

*For any* command template with argument placeholders and any set of provided arguments, substitution SHALL replace all placeholders with corresponding argument values, and the resulting template SHALL contain no unsubstituted placeholders.

**Validates: Requirements 2.1, 2.2, 2.3**

**Rationale**: Argument substitution is the core feature of custom commands. This property ensures that all placeholders are correctly replaced and no partial substitutions occur.

### Property 2: Argument Validation

*For any* command requiring N arguments, if fewer than N arguments are provided, the system SHALL report an error with the required argument count. If more than N arguments are provided, the system SHALL either ignore extra arguments or use them as specified in the template.

**Validates: Requirements 2.4, 2.5**

**Rationale**: Proper argument validation prevents silent failures and provides clear feedback to users.

### Property 3: Shell Output Injection Safety

*For any* shell command injection in a template, the system SHALL execute the command, capture its output, and inject it into the template. If the command fails or times out, the system SHALL report the error without crashing.

**Validates: Requirements 3.1, 3.2, 3.3, 3.4**

**Rationale**: Shell output injection must be safe and reliable, with proper error handling for all failure modes.

### Property 4: Shell Output Truncation

*For any* shell command output exceeding a defined size threshold, the system SHALL truncate the output and indicate truncation to the user.

**Validates: Requirements 3.5**

**Rationale**: Large outputs should not overwhelm the system or create excessively long prompts.

### Property 5: File Reference Inclusion

*For any* file reference in a template, if the file exists and is readable, the system SHALL include its content in the template. If the file doesn't exist or is unreadable, the system SHALL report an error.

**Validates: Requirements 4.1, 4.2, 4.3**

**Rationale**: File references must be reliable and provide clear feedback when files are unavailable.

### Property 6: File Content Truncation

*For any* file reference with content exceeding a defined size threshold, the system SHALL truncate the content and indicate truncation to the user.

**Validates: Requirements 4.4**

**Rationale**: Large files should not overwhelm the system or create excessively long prompts.

### Property 7: Multiple File References

*For any* template with multiple file references, the system SHALL include content from all referenced files in the order they appear in the template.

**Validates: Requirements 4.5**

**Rationale**: Multiple file references should work correctly and maintain order.

### Property 8: Command Discovery Completeness

*For any* set of registered commands, the system SHALL display all commands in the command list with their descriptions and usage information.

**Validates: Requirements 5.1, 5.2, 5.3**

**Rationale**: Command discovery must be complete and provide sufficient information for users to understand and use commands.

### Property 9: Command Execution Feedback

*For any* command execution, the system SHALL display what it's doing during execution and display results upon completion.

**Validates: Requirements 5.4, 5.5**

**Rationale**: Users need visibility into command execution and results.

### Property 10: Configuration Parsing Round-Trip

*For any* valid command configuration in JSON or Markdown format, parsing and then serializing SHALL produce an equivalent configuration.

**Validates: Requirements 1.1, 1.2**

**Rationale**: Configuration parsing must be reliable and reversible.

### Property 11: Invalid Configuration Detection

*For any* invalid command configuration, the system SHALL detect the error and report it with clear context about what is invalid.

**Validates: Requirements 1.5**

**Rationale**: Invalid configurations should be caught early with helpful error messages.

---

## Testing Strategy

### Unit Testing

Unit tests verify specific examples and edge cases:

- Test argument substitution with various placeholder types
- Test argument validation with missing and extra arguments
- Test shell command execution and output capture
- Test file reading and content inclusion
- Test error handling for all failure modes
- Test configuration parsing for JSON and Markdown
- Test command discovery and listing

### Property-Based Testing

Property-based tests verify universal properties across many inputs:

- **Property 1**: Argument substitution correctness (all placeholders replaced)
- **Property 2**: Argument validation (correct error reporting)
- **Property 3**: Shell output injection safety (no crashes on failures)
- **Property 4**: Shell output truncation (large outputs handled)
- **Property 5**: File reference inclusion (files read correctly)
- **Property 6**: File content truncation (large files handled)
- **Property 7**: Multiple file references (all files included in order)
- **Property 8**: Command discovery completeness (all commands listed)
- **Property 9**: Command execution feedback (execution visible)
- **Property 10**: Configuration parsing round-trip (parse/serialize equivalence)
- **Property 11**: Invalid configuration detection (errors caught)

Property-based tests use generators to create random:

- Command templates with various placeholder combinations
- Argument lists of varying lengths
- Shell commands with different outputs and failure modes
- File paths and content of varying sizes
- Configuration formats (JSON and Markdown)

Each property-based test runs a minimum of 100 iterations to ensure robustness.

---

## Performance Targets

- Command execution: < 30 seconds
- Command discovery: < 1 second
- Argument substitution: < 100ms
- File reading: < 500ms (for typical project files)
- Shell command execution: < 30 seconds (with timeout)

---

## Security Considerations

- Shell commands executed in restricted environment with timeout protection
- File access restricted to project directory (no path traversal)
- Arguments properly escaped to prevent shell injection
- No execution of arbitrary code; only shell commands and file reads
- Sensitive data (passwords, tokens) not logged or displayed

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-commands/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-commands/tasks.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **CLI Spec**: `.kiro/specs/ricecoder-cli/requirements.md`
