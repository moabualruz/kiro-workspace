# Code Review Standards Steering

**Purpose**: Define what ricecoder's code review agent checks for and how it provides feedback.

**Scope**: Code review agent implementation and configuration

---

## Core Principles

1. **Actionable Feedback**: Every finding includes specific suggestions
2. **Severity Levels**: Findings are prioritized by severity
3. **Context-Aware**: Reviews consider project standards and conventions
4. **Extensible**: Custom rules can be added per project
5. **Non-Blocking**: Reviews are suggestions, not requirements
6. **Educational**: Findings include links to documentation and examples

---

## Review Categories

### 1. Code Quality

**Purpose**: Ensure code is maintainable, readable, and follows best practices

**Checks**:

| Check | Severity | Description | Example |
|-------|----------|-------------|---------|
| Naming Conventions | Warning | Variables/functions follow language conventions | `myVariable` vs `my_variable` |
| Function Complexity | Warning | Functions are not too complex (cyclomatic complexity < 10) | Long functions with many branches |
| Code Duplication | Info | Repeated code should be extracted | Same logic in multiple places |
| Dead Code | Info | Unused variables, imports, or functions | Unreachable code |
| Magic Numbers | Warning | Hard-coded values should be named constants | `if (x > 42)` |
| Comment Quality | Info | Comments explain why, not what | Outdated or obvious comments |
| Type Safety | Warning | Use language type system effectively | Unnecessary `any` types |
| Error Handling | Warning | All errors are handled appropriately | Unhandled exceptions |

### 2. Security

**Purpose**: Identify potential security vulnerabilities

**Checks**:

| Check | Severity | Description | Example |
|-------|----------|-------------|---------|
| Input Validation | Critical | User input is validated | Unvalidated SQL queries |
| Injection Attacks | Critical | Prevent SQL, command, code injection | String concatenation in queries |
| Authentication | Critical | Auth is implemented correctly | Hardcoded credentials |
| Authorization | Critical | Access control is enforced | Missing permission checks |
| Secrets in Code | Critical | No API keys, passwords in code | Hardcoded API keys |
| Cryptography | Warning | Secure algorithms are used | Weak encryption |
| HTTPS/TLS | Warning | Secure communication | Unencrypted connections |
| Dependency Vulnerabilities | Warning | Dependencies are up-to-date | Known CVEs in dependencies |

### 3. Performance

**Purpose**: Identify performance optimization opportunities

**Checks**:

| Check | Severity | Description | Example |
|-------|----------|-------------|---------|
| Algorithm Efficiency | Info | Use efficient algorithms | O(n²) when O(n log n) available |
| Memory Usage | Info | Avoid unnecessary allocations | Creating large objects in loops |
| Database Queries | Warning | Optimize database access | N+1 queries |
| Caching Opportunities | Info | Cache expensive operations | Repeated calculations |
| Async/Await | Info | Use async for I/O operations | Blocking I/O in async context |
| Resource Cleanup | Warning | Resources are properly released | Unclosed file handles |
| Lazy Loading | Info | Load data only when needed | Loading all data upfront |

### 4. Compliance & Standards

**Purpose**: Ensure code follows project standards and compliance requirements

**Checks**:

| Check | Severity | Description | Example |
|-------|----------|-------------|---------|
| Project Standards | Warning | Code follows project conventions | Naming, structure, patterns |
| Documentation | Warning | Public APIs are documented | Missing doc comments |
| Testing | Info | Code has appropriate tests | Untested functions |
| Logging | Info | Important operations are logged | Missing audit logs |
| Accessibility | Info | Code is accessible (if UI) | Missing alt text |
| Internationalization | Info | Code supports i18n (if applicable) | Hardcoded strings |
| HIPAA Compliance | Critical | PHI is protected (if healthcare) | Unencrypted health data |
| SOC 2 Compliance | Warning | SOC 2 requirements met (if applicable) | Missing audit trails |

---

## Severity Levels

### Critical

- **Action**: Must be fixed before merging
- **Examples**: Security vulnerabilities, data loss risks, compliance violations
- **Response**: Block merge, require fix

### Warning

- **Action**: Should be fixed before merging
- **Examples**: Performance issues, error handling gaps, missing documentation
- **Response**: Request changes, allow override with justification

### Info

- **Action**: Consider fixing
- **Examples**: Code duplication, optimization opportunities, style suggestions
- **Response**: Informational, no action required

---

## Finding Format

Each finding includes:

```rust
pub struct Finding {
    pub id: String,                      // Unique ID (e.g., "quality-001")
    pub severity: Severity,              // Critical, Warning, Info
    pub category: String,                // Category (quality, security, performance)
    pub title: String,                   // Short title
    pub message: String,                 // Detailed explanation
    pub location: CodeLocation,          // File, line, column
    pub suggestion: Option<String>,      // How to fix
    pub example: Option<String>,         // Example of fix
    pub documentation: Option<String>,   // Link to docs
    pub auto_fixable: bool,              // Can be auto-fixed
}
```

### Example Finding

```json
{
  "id": "quality-naming-001",
  "severity": "warning",
  "category": "quality",
  "title": "Variable name doesn't follow conventions",
  "message": "Variable 'myVar' should use snake_case naming convention",
  "location": {
    "file": "src/main.rs",
    "line": 42,
    "column": 5
  },
  "suggestion": "Rename 'myVar' to 'my_var'",
  "example": "let my_var = 42;",
  "documentation": "https://docs.ricecoder.io/naming-conventions",
  "auto_fixable": true
}
```

---

## Configuration

### Global Configuration

```yaml
# ~/.ricecoder/agents/code-review.yaml
code-review:
  enabled: true
  
  # Quality checks
  quality:
    enabled: true
    naming-conventions: warning
    function-complexity: warning
    code-duplication: info
    dead-code: info
    magic-numbers: warning
    comment-quality: info
    type-safety: warning
    error-handling: warning
  
  # Security checks
  security:
    enabled: true
    input-validation: critical
    injection-attacks: critical
    authentication: critical
    authorization: critical
    secrets-in-code: critical
    cryptography: warning
    https-tls: warning
    dependency-vulnerabilities: warning
  
  # Performance checks
  performance:
    enabled: true
    algorithm-efficiency: info
    memory-usage: info
    database-queries: warning
    caching-opportunities: info
    async-await: info
    resource-cleanup: warning
    lazy-loading: info
  
  # Compliance checks
  compliance:
    enabled: true
    project-standards: warning
    documentation: warning
    testing: info
    logging: info
    accessibility: info
    internationalization: info
    hipaa-compliance: critical
    soc2-compliance: warning
```

### Project Configuration

```yaml
# ./.ricecoder/agents/code-review.yaml
code-review:
  # Override global settings
  quality:
    function-complexity: error  # Stricter than global
  
  # Add custom rules
  custom-rules:
    - id: "custom-001"
      pattern: "TODO"
      severity: warning
      message: "TODO comments should be resolved before merge"
    
    - id: "custom-002"
      pattern: "console.log"
      severity: warning
      message: "Use logger instead of console.log"
```

---

## Auto-Fix Capability

Some findings can be automatically fixed:

- Naming convention violations
- Unused imports
- Formatting issues
- Simple refactorings

### Auto-Fix Process

1. **Identify fixable findings**: Check `auto_fixable` flag
2. **Generate fix**: Create corrected code
3. **Apply fix**: Write corrected code to file
4. **Verify fix**: Re-analyze to ensure fix is correct
5. **Report**: Show what was fixed

### User Control

```bash
# Review findings without fixing
ricecoder review --code-file src/main.rs

# Review and auto-fix
ricecoder review --code-file src/main.rs --auto-fix

# Review and ask before fixing
ricecoder review --code-file src/main.rs --auto-fix --confirm
```

---

## Integration with Code Generation

### Generation Pipeline

```
Spec → Generate → Review → Refine → Validate → Write
```

### Review During Generation

1. **Generate code** from spec
2. **Review generated code** with code review agent
3. **If critical findings**: Ask user to refine spec or approve override
4. **If warnings**: Show findings, allow user to refine
5. **If info**: Show findings, proceed with generation
6. **Write code** to disk

### Configuration

```yaml
generation:
  auto-review: true              # Review generated code
  block-on-critical: true        # Block on critical findings
  block-on-warning: false        # Allow warnings
  auto-fix-info: true            # Auto-fix info-level findings
```

---

## Integration with Project Standards

### Standards Detection

Code review agent detects project standards:

- Naming conventions (camelCase, snake_case, PascalCase)
- Code structure patterns
- Error handling patterns
- Logging patterns
- Testing patterns

### Standards Application

Detected standards are applied to:

- Generated code
- Reviewed code
- Refactored code

### Standards Override

Users can override detected standards:

```yaml
standards:
  naming-convention: snake_case  # Override detected convention
  error-handling: result-type    # Use Result<T, E> pattern
  logging-level: debug           # Log at debug level
```

---

## Extensibility

### Custom Rules

Projects can define custom rules:

```yaml
custom-rules:
  - id: "org-001"
    name: "No hardcoded URLs"
    pattern: "https?://"
    severity: warning
    message: "URLs should be configured, not hardcoded"
    suggestion: "Move URL to configuration"
    
  - id: "org-002"
    name: "Require error context"
    pattern: "return Err\\(.*\\)"
    severity: warning
    message: "Errors should include context"
    suggestion: "Use context::Error::new() to add context"
```

### Custom Checks

Teams can implement custom check functions:

```rust
pub fn check_custom_rule(code: &str, rule: &CustomRule) -> Vec<Finding> {
    // Implement custom check logic
    // Return findings
}
```

---

## Reporting

### Review Report

```json
{
  "timestamp": "2025-01-15T10:30:00Z",
  "file": "src/main.rs",
  "summary": {
    "total_findings": 5,
    "critical": 0,
    "warnings": 2,
    "info": 3
  },
  "findings": [
    { "id": "quality-001", "severity": "warning", ... },
    { "id": "performance-001", "severity": "info", ... }
  ],
  "auto_fixes_applied": 1,
  "status": "passed"  // or "failed" if critical findings
}
```

### Review Summary

```
Code Review Results for src/main.rs
===================================

✓ Passed (2 warnings, 3 info)

Warnings (2):
  - quality-naming-001: Variable name doesn't follow conventions (line 42)
  - security-error-handling-001: Missing error handling (line 87)

Info (3):
  - performance-caching-001: Consider caching this result (line 15)
  - quality-duplication-001: Code duplication detected (lines 23-45)
  - compliance-documentation-001: Missing documentation (line 67)

Auto-fixes applied: 1
  - Fixed naming convention on line 42
```

---

## See Also

- **Agent Architecture**: [agent-architecture.md](./agent-architecture.md)
- **Quality Standards**: [quality-standards.md](./quality-standards.md)
- **Architecture Standards**: [architecture-standards.md](./architecture-standards.md)
- **Security & Compliance**: [security-compliance.md](./security-compliance.md)

