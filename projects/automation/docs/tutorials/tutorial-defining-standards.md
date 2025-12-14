# Tutorial: Defining Standards for Your Project

## Overview

This tutorial walks you through the process of defining and implementing coding standards for your project. By the end of this tutorial, you'll have a working standards configuration that validates your code.

**Time Required**: 30-45 minutes
**Prerequisites**: Basic understanding of YAML syntax
**Tools Required**: `wst` CLI tool

## Table of Contents

1. [Part 1: Understanding Standards](#part-1-understanding-standards)
2. [Part 2: Planning Your Standards](#part-2-planning-your-standards)
3. [Part 3: Creating Your First Standard](#part-3-creating-your-first-standard)
4. [Part 4: Adding More Standards](#part-4-adding-more-standards)
5. [Part 5: Testing Your Standards](#part-5-testing-your-standards)
6. [Part 6: Enforcing Your Standards](#part-6-enforcing-your-standards)
7. [Next Steps](#next-steps)

---

## Part 1: Understanding Standards

### What is a Standard?

A standard is a rule that your code must follow. Standards help ensure consistency, quality, and maintainability across your project.

**Examples of Standards**:

- Naming conventions (e.g., "variables must use camelCase")
- Formatting rules (e.g., "lines must not exceed 100 characters")
- Documentation requirements (e.g., "public functions must have JSDoc comments")
- Architecture rules (e.g., "no circular dependencies")

### Components of a Standard

Each standard has several components:

```yaml
standards:
  - id: my-standard                    # Unique identifier
    name: "My Standard"                # Human-readable name
    description: "What this does"      # Description
    enabled: true                      # Is it active?
    severity: critical                 # How serious are violations?
    applies_to:                        # Which languages?
      - typescript
      - javascript
    rules:                             # The actual rules
      - id: my-rule
        pattern: "^[a-z].*$"           # Pattern to match
        applies_to:                    # What does this apply to?
          - variable
          - function
        message: "Error message"        # What to show when violated
        remediation_suggestion: "How to fix it"
```

### Severity Levels

Standards have three severity levels:

- **Critical**: Violations block code generation
- **Warning**: Violations are reported but don't block
- **Info**: Violations are noted for information only

---

## Part 2: Planning Your Standards

### Step 1: Identify Your Project Type

First, identify what type of project you're working on:

- **Frontend**: React, Vue, Angular, Svelte
- **Backend**: Node.js, Rust, Python, Java
- **Full-Stack**: Combination of frontend and backend
- **Library**: Reusable code library
- **CLI Tool**: Command-line application

**For this tutorial**, we'll use a **TypeScript/Node.js backend project**.

### Step 2: Identify Your Standards

Think about what standards are important for your project. Common categories include:

1. **Naming Conventions**: How should variables, functions, and classes be named?
2. **Formatting**: How should code be formatted (indentation, line length)?
3. **Documentation**: What documentation is required?
4. **Architecture**: What architectural patterns should be followed?
5. **Security**: What security practices should be enforced?

**For this tutorial**, we'll focus on:

1. Naming conventions
2. Formatting
3. Documentation

### Step 3: Define Your Standards

For each standard, define:

- **What**: What should the code do?
- **Why**: Why is this important?
- **How**: How should developers fix violations?

**Example**:

| Standard | What | Why | How |
|----------|------|-----|-----|
| camelCase variables | Variables must use camelCase | Consistency with JavaScript conventions | Rename variable to use camelCase |
| Max line length | Lines must not exceed 100 characters | Readability | Break long lines into multiple statements |
| Public function docs | Public functions must have JSDoc | API clarity | Add JSDoc comment above function |

---

## Part 3: Creating Your First Standard

### Step 1: Create the Configuration File

Create a `.kiro/standards.yaml` file in your project root:

```bash
mkdir -p .kiro
touch .kiro/standards.yaml
```

### Step 2: Add the Enforcement Policy

Start with the enforcement policy that defines how violations are handled:

```yaml
# .kiro/standards.yaml
enforcement:
  critical_violations: block      # Block generation on critical violations
  warnings: warn                  # Warn on warnings
  info_messages: report           # Report info messages
  auto_fix_enabled: false         # Don't auto-fix (we'll do it manually)
```

### Step 3: Add Your First Standard

Add a standard for naming conventions:

```yaml
# .kiro/standards.yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false

standards:
  - id: naming-conventions
    name: "Naming Conventions"
    description: "Enforce consistent naming patterns"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - javascript
    rules:
      - id: camel-case-variables
        pattern: "^[a-z][a-zA-Z0-9]*$"
        applies_to:
          - variable
          - function
          - method
        message: "Variables and functions must use camelCase"
        remediation_suggestion: "Rename to use camelCase format (e.g., userName instead of user_name)"
```

### Step 4: Validate Your Configuration

Validate that your configuration is correct:

```bash
wst standards validate .kiro/standards.yaml
```

**Expected Output**:

```
✓ Configuration is valid
  Standards: 1
  Rules: 1
  Enforcement Policy: block on critical, warn on warnings
```

### Step 5: Test Against Your Code

Test your standard against your existing code:

```bash
wst validate
```

**Example Output**:

```
Validation Results:

File: src/services/user.service.ts
  Line 42: naming-conventions violation
    Function 'get_user_by_id' uses snake_case instead of camelCase
    Suggestion: Rename to 'getUserById'

File: src/utils/helpers.ts
  Line 15: naming-conventions violation
    Variable 'max_retries' uses snake_case instead of camelCase
    Suggestion: Rename to 'maxRetries'

Summary:
  Total Violations: 2
  Critical: 2
  Warnings: 0
  Info: 0
```

### Step 6: Fix Violations

Fix the violations in your code:

```typescript
// Before
function get_user_by_id(id: string) {
  const max_retries = 3;
  // ...
}

// After
function getUserById(id: string) {
  const maxRetries = 3;
  // ...
}
```

### Step 7: Validate Again

Validate your code again to confirm the violations are fixed:

```bash
wst validate
```

**Expected Output**:

```
✓ Validation passed
  No violations found
```

---

## Part 4: Adding More Standards

### Step 1: Add Formatting Standard

Add a standard for code formatting:

```yaml
# .kiro/standards.yaml
standards:
  # ... existing naming-conventions standard ...

  - id: formatting
    name: "Code Formatting"
    description: "Enforce consistent code formatting"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
    rules:
      - id: max-line-length
        type: line_length
        max_length: 100
        message: "Lines must not exceed 100 characters"
        remediation_suggestion: "Break long lines into multiple statements"

      - id: indent-size
        type: indentation
        indent_size: 2
        message: "Use 2-space indentation"
        remediation_suggestion: "Replace indentation with 2 spaces"
```

### Step 2: Add Documentation Standard

Add a standard for documentation:

```yaml
# .kiro/standards.yaml
standards:
  # ... existing standards ...

  - id: documentation
    name: "Documentation"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
    rules:
      - id: public-function-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
          - public_method
        message: "Public functions must have JSDoc documentation"
        remediation_suggestion: |
          Add JSDoc comment above function:
          /**
           * Brief description of what the function does.
           * @param paramName - Description of parameter
           * @returns Description of return value
           */
```

### Step 3: Validate Your Updated Configuration

```bash
wst standards validate .kiro/standards.yaml
```

**Expected Output**:

```
✓ Configuration is valid
  Standards: 3
  Rules: 5
  Enforcement Policy: block on critical, warn on warnings
```

### Step 4: Test Against Your Code

```bash
wst validate
```

This will now show violations for formatting and documentation as well.

### Step 5: Fix Violations

Fix the violations in your code:

```typescript
// Before
function getUserById(id: string) {
  const user = database.query("SELECT * FROM users WHERE id = ?", [id]);
  return user;
}

// After
/**
 * Retrieves a user by their ID.
 * @param id - The user's ID
 * @returns The user object, or null if not found
 */
function getUserById(id: string) {
  const user = database.query(
    "SELECT * FROM users WHERE id = ?",
    [id]
  );
  return user;
}
```

---

## Part 5: Testing Your Standards

### Step 1: Create Test Code

Create a test file to verify your standards work correctly:

```typescript
// test-standards.ts

// ✓ This should pass
function getUserById(id: string) {
  /**
   * Retrieves a user by their ID.
   * @param id - The user's ID
   * @returns The user object
   */
  return database.query("SELECT * FROM users WHERE id = ?", [id]);
}

// ✗ This should fail (snake_case)
function get_user_by_id(id: string) {
  return database.query("SELECT * FROM users WHERE id = ?", [id]);
}

// ✗ This should fail (no documentation)
function getUserByEmail(email: string) {
  return database.query("SELECT * FROM users WHERE email = ?", [email]);
}

// ✗ This should fail (line too long)
function createUser(firstName: string, lastName: string, email: string, phone: string, address: string, city: string, state: string, zipCode: string) {
  // ...
}
```

### Step 2: Run Validation

```bash
wst validate test-standards.ts
```

**Expected Output**:

```
Validation Results:

File: test-standards.ts
  Line 12: naming-conventions violation
    Function 'get_user_by_id' uses snake_case instead of camelCase
    Suggestion: Rename to 'getUserById'

  Line 18: documentation violation
    Function 'getUserByEmail' lacks documentation
    Suggestion: Add JSDoc comment above function

  Line 23: formatting violation
    Line 23 exceeds 100 characters (currently 145)
    Suggestion: Break long lines into multiple statements

Summary:
  Total Violations: 3
  Critical: 1
  Warnings: 2
  Info: 0
```

### Step 3: Verify Standards Work

Confirm that:

- ✓ Violations are detected correctly
- ✓ Severity levels are correct
- ✓ Error messages are clear
- ✓ Remediation suggestions are helpful

### Step 4: Clean Up

Delete the test file:

```bash
rm test-standards.ts
```

---

## Part 6: Enforcing Your Standards

### Step 1: Review Your Configuration

Review your final configuration:

```bash
cat .kiro/standards.yaml
```

### Step 2: Adjust Enforcement Policy

Decide how strict you want to be:

**Option 1: Strict (Recommended for new projects)**

```yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
```

**Option 2: Moderate (Recommended for existing projects)**

```yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
```

**Option 3: Lenient (For legacy projects)**

```yaml
enforcement:
  critical_violations: warn
  warnings: report
  info_messages: report
```

### Step 3: Enable Auto-Fix (Optional)

If you want to automatically fix formatting and naming issues:

```yaml
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: true
  auto_fix_standards:
    - formatting
    - naming-conventions
```

### Step 4: Integrate with Generation Workflow

Standards are automatically validated during code generation:

```bash
wst generate --template entity --name User
```

If there are critical violations, generation will be blocked:

```
Error: Standards validation failed
  Critical violations: 1
  Fix violations before generating code
```

### Step 5: Create Exceptions (If Needed)

If you have legitimate reasons to violate a standard, create an exception:

```bash
wst exception request \
  --standard naming-conventions \
  --file src/integrations/external-api.ts \
  --scope single-file \
  --duration permanent \
  --rationale "This file integrates with an external API that requires snake_case naming"
```

---

## Next Steps

### 1. Share Your Standards

Share your standards configuration with your team:

```bash
# Commit to version control
git add .kiro/standards.yaml
git commit -m "Add coding standards"
```

### 2. Document Your Standards

Create a document explaining your standards:

```markdown
# Our Coding Standards

## Naming Conventions
- Variables and functions use camelCase
- Classes and types use PascalCase
- Constants use UPPER_SNAKE_CASE

## Formatting
- Lines must not exceed 100 characters
- Use 2-space indentation
- No trailing whitespace

## Documentation
- Public functions must have JSDoc comments
- Include parameter descriptions
- Include return value descriptions
```

### 3. Add More Standards

As your project evolves, add more standards:

- Architecture standards
- Security standards
- Testing standards
- Performance standards

### 4. Create Profiles

Create profiles for different project types:

```bash
wst standards profile create my-backend-profile \
  --description "Standards for backend projects" \
  --technology-stack typescript,nodejs \
  --standards naming-conventions,formatting,documentation
```

### 5. Monitor Compliance

Monitor how well your team follows the standards:

```bash
wst standards report compliance
```

---

## Troubleshooting

### Problem: "Configuration is invalid"

**Solution**: Check your YAML syntax:

- Ensure proper indentation (2 spaces)
- Check for missing colons
- Verify all required fields are present

```bash
wst standards validate .kiro/standards.yaml --verbose
```

### Problem: "No violations found" (but I expected some)

**Solution**: Check your patterns:

- Verify the pattern is correct
- Test the pattern against your code
- Check that the rule applies to the right elements

### Problem: "Too many violations"

**Solution**: Adjust your standards:

- Lower severity levels (from critical to warning)
- Adjust patterns to be less strict
- Create exceptions for existing code
- Gradually enforce standards over time

### Problem: "Standards not being enforced"

**Solution**: Check your configuration:

- Verify standards are enabled
- Check enforcement policy
- Verify applies_to includes your language
- Run validation manually: `wst validate`

---

## Summary

You've successfully:

1. ✓ Understood what standards are
2. ✓ Planned standards for your project
3. ✓ Created your first standard
4. ✓ Added multiple standards
5. ✓ Tested your standards
6. ✓ Enforced your standards

Your project now has a working standards configuration that validates code and ensures consistency!

---

## Related Documentation

- [Standards Definitions](../examples/standards-definitions.md) — Example standards definitions
- [Standards Profiles](../examples/standards-profiles.md) — Pre-configured standard profiles
- [Configuration Examples](../m4-standards-configuration-examples.md) — More configuration examples
- [Best Practices](../m4-standards-validation-best-practices.md) — Best practices for standards
- [API Reference](../m4-standards-system-api-reference.md) — Complete API documentation

---

**Last Updated**: November 20, 2025
