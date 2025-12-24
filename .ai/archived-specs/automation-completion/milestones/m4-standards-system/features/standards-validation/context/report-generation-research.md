# Research Summary: Report Generation and Critical Violation Blocking

## Design Sections Reviewed

### Report Generator Component

- **Location**: Design Document, Components and Interfaces section
- **Responsibility**: Format and present violation reports
- **Key Functions**:
  - Generate human-readable violation reports
  - Support multiple output formats (text, JSON, HTML, Markdown)
  - Include violation details, suggestions, and statistics
  - Provide clear categorization and sorting
  - Support filtering and searching

**Key Insights**:

- Must support at least 4 output formats
- Reports should include summary statistics
- Violations should be categorized by file and severity
- Correction suggestions should be included when available

### Standards Enforcer Component

- **Location**: Design Document, Components and Interfaces section
- **Responsibility**: Check for critical violations and block generation
- **Key Functions**:
  - Check for critical violations
  - Implement blocking logic
  - Generate error messages with remediation steps
  - Implement non-zero exit status on critical violations
  - Add logging of enforcement actions

**Key Insights**:

- Must prevent generation if critical violations exist
- Must return non-zero exit status
- Error messages must be clear and actionable
- Must log enforcement actions for audit trail

### Integration Points

- **Code Generation Pipeline**: Validation integrates after code generation
- **Configuration Management**: Standards configuration is loaded from workspace settings
- **Reporting System**: Violation reports integrate with CLI output, logs, dashboards, and notifications

## Requirements Reviewed

### REQ-F4-1-2.3: Report Violations

**Requirement**: WHEN a violation report is generated, THE system SHALL present violations in a human-readable format with clear categorization by file and severity level

**Key Constraints**:

- Must be human-readable (not just machine-readable)
- Must categorize by file
- Must categorize by severity level
- Must be clear and organized

### REQ-F4-1-4.1: Block on Critical Violations

**Requirement**: IF violations are classified as critical, THEN THE system SHALL prevent code generation from completing and return a non-zero exit status

**Key Constraints**:

- Must detect critical violations
- Must prevent generation from completing
- Must return non-zero exit status
- Must work regardless of non-critical violations

### REQ-F4-1-4.2: Critical Violation Error Messaging

**Requirement**: WHEN generation is blocked due to critical violations, THE system SHALL provide a clear error message indicating which violations must be resolved before generation can proceed

**Key Constraints**:

- Error message must be clear
- Must indicate which violations are blocking
- Must provide remediation guidance
- Must be actionable

## Best Practices Researched

### Report Formatting Approaches

#### 1. Plain Text Reports

**Characteristics**:

- Simple, human-readable format
- Suitable for CLI output and logs
- Universal compatibility
- Easy to parse and search

**Advantages**:

- Works in any terminal
- Easy to read in logs
- Good for quick feedback
- Supports color coding for severity

**Disadvantages**:

- Limited formatting options
- Harder to scan large reports
- No interactive features

**Best For**: CLI tools, log files, quick feedback, email reports

**Example Format**:

```
VIOLATIONS REPORT
=================

Summary:
  Total Violations: 5
  Critical: 1
  Warnings: 3
  Info: 1

File: src/services/user.service.ts
  Line 42, Col 8 [WARNING] ts-naming-convention
    Variable name should use camelCase
    > const UserName = 'John';
    Suggestion: const userName = 'John';
```

#### 2. JSON Reports

**Characteristics**:

- Structured, machine-readable format
- Supports complex nesting
- Easy to parse and integrate
- Suitable for APIs and tool integration

**Advantages**:

- Machine-readable
- Supports complex data structures
- Easy to parse in any language
- Suitable for programmatic access

**Disadvantages**:

- Less human-readable
- Verbose format
- Requires JSON viewer for readability

**Best For**: API responses, tool integration, dashboards, programmatic processing

**Example Structure**:

```json
{
  "report_id": "uuid",
  "generated_at": "2024-11-19T10:30:00Z",
  "total_violations": 5,
  "violations_by_severity": {
    "error": 1,
    "warning": 3,
    "info": 1
  },
  "violations": [
    {
      "rule_id": "ts-naming-convention",
      "severity": "warning",
      "file": "src/services/user.service.ts",
      "line": 42,
      "column": 8,
      "message": "Variable name should use camelCase",
      "suggestion": {
        "corrected_code": "const userName = 'John';",
        "is_deterministic": true
      }
    }
  ]
}
```

#### 3. HTML Reports

**Characteristics**:

- Rich formatting for web display
- Interactive and visual
- Supports styling and filtering
- Suitable for dashboards and documentation

**Advantages**:

- Rich visual formatting
- Interactive features (filtering, sorting)
- Can include charts and graphs
- Professional appearance

**Disadvantages**:

- Requires browser to view
- Larger file size
- More complex to generate
- Not suitable for terminals

**Best For**: Web dashboards, detailed analysis, sharing with teams, documentation

**Features**:

- Color-coded severity levels
- Expandable/collapsible sections
- Search and filter functionality
- Syntax-highlighted code snippets
- Summary statistics with charts

#### 4. Markdown Reports

**Characteristics**:

- Balanced format for documentation
- Human-readable and version-control friendly
- Supports formatting and links
- Suitable for GitHub issues and documentation

**Advantages**:

- Human-readable
- Version-control friendly
- Supports formatting
- Easy to embed in documentation
- Good for email reports

**Disadvantages**:

- Limited interactivity
- Requires rendering for full formatting
- Not ideal for large datasets

**Best For**: Documentation, GitHub issues, email reports, version control

**Example Format**:

```markdown
# Violations Report

## Summary
- **Total Violations**: 5
- **Critical**: 1
- **Warnings**: 3
- **Info**: 1

## Violations by File

### src/services/user.service.ts

#### Line 42, Column 8 - WARNING
**Rule**: ts-naming-convention  
**Message**: Variable name should use camelCase

```typescript
const UserName = 'John';
```

**Suggestion**:

```typescript
const userName = 'John';
```

```

### Critical Violation Detection Strategies

#### 1. Rule-Based Classification
**Approach**: Mark specific rules as critical in configuration

**Implementation**:
- Maintain list of critical rule IDs in configuration
- Check rule ID against critical list during violation aggregation
- Mark violation as critical if rule ID matches

**Advantages**:
- Explicit control over which rules are critical
- Easy to understand and configure
- Allows fine-grained control

**Disadvantages**:
- Requires manual configuration
- Can be inconsistent across projects

**Best For**: Security rules, compilation errors, type errors

**Configuration Example**:
```yaml
critical_rules:
  - "security-*"
  - "compilation-error"
  - "type-error"
  - "memory-safety-*"
```

#### 2. Severity-Based Classification

**Approach**: Treat all violations above certain severity as critical

**Implementation**:

- Define severity levels (Error, Warning, Info)
- Treat all violations with severity >= Error as critical
- Configurable severity threshold

**Advantages**:

- Automatic classification
- Consistent across all rules
- Simple to implement

**Disadvantages**:

- Less granular control
- May mark non-critical warnings as critical

**Best For**: Consistent enforcement across all rules

**Configuration Example**:

```yaml
critical_severity_level: "error"
severity_levels:
  error:
    blocks_generation: true
  warning:
    blocks_generation: false
  info:
    blocks_generation: false
```

#### 3. Hybrid Approach (Recommended)

**Approach**: Combine rule-based and severity-based classification

**Implementation**:

1. Check if rule ID is in critical rules list
2. If not in list, check severity level
3. Mark as critical if either condition is true

**Advantages**:

- Flexible and powerful
- Allows exceptions to severity rules
- Suitable for most real-world scenarios

**Disadvantages**:

- More complex configuration
- Requires careful management

**Best For**: Most real-world scenarios with mixed requirements

**Configuration Example**:

```yaml
critical_rules:
  - "security-*"
  - "compilation-error"

critical_severity_level: "error"

# Rule "type-warning" is normally warning severity,
# but marked as critical due to explicit rule
```

### Blocking Strategies

#### 1. Hard Block (Recommended)

**Approach**: Prevent generation entirely if critical violations exist

**Implementation**:

- Check for critical violations after aggregation
- If any critical violations found, return error
- Return non-zero exit status
- Provide detailed error message

**Advantages**:

- Ensures compliance
- Prevents bad code from being generated
- Clear and predictable behavior

**Disadvantages**:

- Can be frustrating for developers
- May slow down development workflow
- No flexibility for emergency situations

**Best For**: Security-critical systems, strict compliance requirements

**Exit Codes**:

- 0: Success, no violations
- 1: Critical violations found, generation blocked
- 2: Configuration error
- 3: Validation error

#### 2. Soft Block with Override

**Approach**: Allow override with explicit flag

**Implementation**:

- Check for critical violations
- If found, check for override flag
- If override flag present, allow generation with warning
- Log override action for audit trail

**Advantages**:

- Flexibility for emergency situations
- Allows developers to proceed if needed
- Maintains audit trail

**Disadvantages**:

- Can bypass safety measures
- Requires discipline to use correctly
- May lead to compliance issues

**Best For**: Development environments, optional enforcement

**Example**:

```bash
# Normal: blocked by critical violations
wst generate --template user-entity

# With override: allowed but logged
wst generate --template user-entity --force-generation
```

#### 3. Staged Blocking

**Approach**: Block only specific violation categories

**Implementation**:

- Define blocking categories (security, compilation, type)
- Check violations against blocking categories
- Block only if violations in blocking categories

**Advantages**:

- Granular control
- Can allow some violations while blocking others
- Flexible for different project needs

**Disadvantages**:

- More complex configuration
- Can be confusing for developers
- Requires careful management

**Best For**: Large teams with varying standards

### Error Message Best Practices

#### 1. Clear Problem Statement

**Principle**: Explicitly state what the problem is

**Example**:

```
ERROR: Code generation blocked due to critical violations
```

#### 2. Specific Violations

**Principle**: List each critical violation with location

**Example**:

```
Critical Violations:
  1. src/services/user.service.ts:42:8 - security-sql-injection
     Potential SQL injection vulnerability detected
  
  2. src/models/user.model.ts:15:5 - type-error
     Type mismatch: expected string, got number
```

#### 3. Remediation Steps

**Principle**: Provide clear steps to fix the issues

**Example**:

```
To resolve:
  1. Review the violations listed above
  2. Fix each violation according to the rule description
  3. Re-run code generation
```

#### 4. Examples

**Principle**: Show examples of compliant code

**Example**:

```
Example of compliant code:
  // Before (violates security-sql-injection)
  const query = `SELECT * FROM users WHERE id = ${userId}`;
  
  // After (compliant)
  const query = 'SELECT * FROM users WHERE id = ?';
  db.query(query, [userId]);
```

#### 5. Documentation Links

**Principle**: Reference relevant documentation

**Example**:

```
For more information:
  - Rule documentation: https://docs.example.com/rules/security-sql-injection
  - Standards guide: https://docs.example.com/standards
  - FAQ: https://docs.example.com/faq
```

#### Complete Error Message Example

```
ERROR: Code generation blocked due to critical violations

Critical Violations Found: 2

1. src/services/user.service.ts:42:8
   Rule: security-sql-injection
   Message: Potential SQL injection vulnerability detected
   
   Violating code:
   > const query = `SELECT * FROM users WHERE id = ${userId}`;
   
   Compliant code:
   > const query = 'SELECT * FROM users WHERE id = ?';
   > db.query(query, [userId]);

2. src/models/user.model.ts:15:5
   Rule: type-error
   Message: Type mismatch: expected string, got number

To resolve:
  1. Review each violation listed above
  2. Fix the violations according to the rule descriptions
  3. Re-run code generation

For more information:
  - Rule documentation: https://docs.example.com/rules
  - Standards guide: https://docs.example.com/standards
  - Contact: standards-team@example.com
```

## Recommended Approach

### Report Generation Strategy

**Multi-Format Support**:

1. Implement all four formats (text, JSON, HTML, Markdown)
2. Default to plain text for CLI output
3. Support JSON for programmatic access and tool integration
4. Generate HTML for web dashboards
5. Support Markdown for documentation and version control

**Report Structure**:

1. Summary section with statistics (total, by severity, by file)
2. Violations grouped by file
3. Within each file, sorted by severity (critical first) then line number
4. Include correction suggestions where available
5. Include rule descriptions and documentation links

**Report Generation Flow**:

```
Violations → Group by File → Sort by Severity/Line → Format → Output
```

### Critical Violation Detection Strategy

**Hybrid Approach** (Recommended):

1. Check if rule ID is in critical rules list (explicit control)
2. If not in list, check severity level (automatic classification)
3. Mark as critical if either condition is true
4. Allow configuration of both critical rules and critical severity level

**Configuration**:

```yaml
critical_rules:
  - "security-*"
  - "compilation-error"
  - "type-error"

critical_severity_level: "error"
```

### Blocking Implementation

**Hard Block Approach** (Recommended):

1. After violation aggregation, check for critical violations
2. If critical violations found:
   - Set generation status to failed
   - Return non-zero exit status (1)
   - Generate detailed error message
   - Log blocking action
3. If no critical violations:
   - Allow generation to proceed
   - Return zero exit status (0)
   - Include warning report if non-critical violations exist

**Error Message Format**:

```
ERROR: Code generation blocked due to critical violations

Critical Violations Found: N

[List each violation with location, rule, and message]

To resolve:
  1. Review each violation listed above
  2. Fix the violations according to the rule descriptions
  3. Re-run code generation

For more information: [documentation link]
```

### Implementation Considerations

1. **Performance**: Report generation should complete in < 200ms
2. **Memory**: Handle large reports efficiently (support streaming for large reports)
3. **Extensibility**: Support custom report formats via plugin interface
4. **Accessibility**: Ensure reports are readable for all users (color-blind friendly, screen reader compatible)
5. **Integration**: Reports should integrate with existing logging and monitoring systems
6. **Caching**: Cache report templates and formatters for performance
7. **Localization**: Support multiple languages for error messages and reports

### Gaps or Concerns

1. **Report Filtering**: May need to support filtering violations by rule, severity, or file
2. **Report Comparison**: May need to compare reports across generations to track improvements
3. **Report Archival**: May need to store historical reports for compliance and audit trails
4. **Customization**: May need to support custom report templates and formats
5. **Performance at Scale**: Need to test with large numbers of violations (1000+)
6. **Report Compression**: May need to compress large reports for storage

## Sources

- **ESLint**: Popular JavaScript linter with comprehensive error reporting
  - Reference: <https://eslint.org/docs/rules/>
  - Error message design patterns

- **Clippy**: Rust linter with helpful error messages
  - Reference: <https://github.com/rust-lang/rust-clippy>
  - Error message and suggestion patterns

- **Pylint**: Python linter with detailed violation reporting
  - Reference: <https://pylint.pycstatic.com/>
  - Report formatting and categorization

- **Unix Philosophy**: Error handling and messaging principles
  - Reference: "The Art of Unix Programming" by Eric S. Raymond
  - Clear, actionable error messages

- **Web Accessibility Guidelines**: WCAG 2.1
  - Reference: <https://www.w3.org/WAI/WCAG21/quickref/>
  - Color-blind friendly design, screen reader compatibility

- **Rust Error Handling**: Best practices from Rust ecosystem
  - Reference: <https://doc.rust-lang.org/book/ch09-00-error-handling.html>
  - Error types and recovery strategies

---

**Research Completed**: November 20, 2025
**Researcher**: Kiro AI Assistant
