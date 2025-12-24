## Section 5: Bash Execution

This section covers requirements for shell command execution, output display, and process management.

---

### Requirement 14: Bash Command Execution

**User Story**: As a user, I want to execute bash commands using `!`, so that I can run shell commands directly from the TUI.

**Priority**: 🔴 High | **Crate**: ricecoder-tools, ricecoder-bash

**Acceptance Criteria**:

14.1. WHEN the user types `!`, THE system SHALL show bash command input

- The system SHALL detect `!` prefix in input
- The system SHALL show bash command suggestions
- The system SHALL show command history
- The system SHALL support command autocomplete

14.2. WHEN a bash command is submitted, THE system SHALL execute in project directory

- The system SHALL spawn shell process
- The system SHALL set working directory to project root
- The system SHALL inherit environment variables
- The system SHALL capture stdout and stderr

14.3. WHEN a bash command executes, THE system SHALL display output

- The system SHALL stream output in real-time
- The system SHALL display stdout and stderr separately
- The system SHALL apply syntax highlighting to output
- The system SHALL show exit code on completion

14.4. WHEN a bash command is long-running, THE system SHALL show progress

- The system SHALL show execution duration
- The system SHALL show spinner/progress indicator
- The system SHALL support command interruption (Ctrl+C)
- The system SHALL handle timeout (default: 2 minutes)

14.5. WHEN a bash command fails, THE system SHALL handle gracefully

- The system SHALL display error message
- The system SHALL show exit code
- The system SHALL log error via ricecoder-logging
- The system SHALL suggest troubleshooting steps

14.6. WHEN the AI executes bash commands, THE system SHALL check permissions

- The system SHALL validate command against allowlist
- The system SHALL check for dangerous commands
- The system SHALL prompt user for confirmation (configurable)
- The system SHALL log permission checks via ricecoder-logging

14.7. WHEN parsing bash commands, THE system SHALL use tree-sitter

- The system SHALL parse command using tree-sitter-bash
- The system SHALL extract command name and arguments
- The system SHALL detect pipes and redirections
- The system SHALL validate command syntax

14.8. WHEN executing commands, THE system SHALL manage processes

- The system SHALL track running processes
- The system SHALL support process termination
- The system SHALL handle zombie processes
- The system SHALL clean up on TUI exit

---

### Requirement 58: Batch Tool Execution

**User Story**: As a user, I want the AI to execute multiple tools efficiently, so that complex operations complete quickly.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tools

**Acceptance Criteria**:

58.1. WHEN batch execution is requested, THE system SHALL process tools sequentially

- The system SHALL validate all tool calls first
- The system SHALL execute tools in order
- The system SHALL track success/failure per tool
- The system SHALL return aggregated results

58.2. WHEN batch execution encounters error, THE system SHALL handle gracefully

- The system SHALL continue with remaining tools (configurable)
- The system SHALL track failed tools
- The system SHALL support rollback on failure
- The system SHALL return detailed error report

58.3. WHEN batch execution completes, THE system SHALL report results

- The system SHALL show tools executed count
- The system SHALL show tools failed count
- The system SHALL show total execution time
- The system SHALL log batch results via ricecoder-logging

58.4. WHEN batch execution is in progress, THE system SHALL show progress

- The system SHALL show current tool being executed
- The system SHALL show progress percentage
- The system SHALL support cancellation
- The system SHALL update UI in real-time

---

### FR-5: Bash Commands with `!` (Functional Requirement)

**Description**: The system shall support bash command execution using `!` prefix.

**Functional Behavior**:

- Detect `!` prefix in input
- Show bash command suggestions
- Execute command in project directory
- Display command output in chat area
- Show execution progress for long-running commands
- Support command interruption
- Handle command errors gracefully

**Command Execution Limits**:

| Parameter | Default Value | Configurable |
|-----------|---------------|--------------|
| Timeout | 120 seconds | Yes |
| Max output size | 30KB | Yes |
| Max concurrent | 1 | Yes |
| History size | 100 | Yes |

**Dangerous Command Detection**:

The system SHALL detect and warn about potentially dangerous commands:

- `rm -rf` - Recursive force delete
- `sudo` - Elevated privileges
- `chmod 777` - Insecure permissions
- `curl | bash` - Remote code execution
- `dd` - Disk operations
- `mkfs` - Filesystem formatting
- `shutdown` / `reboot` - System control

**Related Crates**: ricecoder-tools, ricecoder-bash, ricecoder-logging

---

### Bash Execution Security Requirements

**Security Criteria**:

S1. WHEN executing bash commands, THE system SHALL validate against security rules

- The system SHALL check command against blocklist
- The system SHALL check for shell injection patterns
- The system SHALL validate file paths in commands
- The system SHALL log security checks via ricecoder-logging

S2. WHEN a dangerous command is detected, THE system SHALL require confirmation

- The system SHALL display warning message
- The system SHALL explain the risk
- The system SHALL require explicit user confirmation
- The system SHALL log confirmation via ricecoder-logging

S3. WHEN executing commands, THE system SHALL use sandboxing (optional)

- The system SHALL support container-based execution
- The system SHALL support chroot-based execution
- The system SHALL limit resource usage
- The system SHALL isolate network access (configurable)

S4. WHEN commands access external resources, THE system SHALL validate

- The system SHALL validate URLs before fetching
- The system SHALL check for SSRF patterns
- The system SHALL limit network access scope
- The system SHALL log external access via ricecoder-logging

---

