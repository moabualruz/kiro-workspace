# M4: Standards System — Example Standard Profiles

## Overview

This document provides practical examples of standard profiles that can be used as templates for your own profiles. Profiles are pre-configured collections of standards tailored for specific technology stacks and project types.

## Table of Contents

1. [What are Standard Profiles?](#what-are-standard-profiles)
2. [Frontend Development Profiles](#frontend-development-profiles)
3. [Backend Development Profiles](#backend-development-profiles)
4. [Full-Stack Development Profiles](#full-stack-development-profiles)
5. [Enterprise Profiles](#enterprise-profiles)
6. [How to Use Profiles](#how-to-use-profiles)

---

## What are Standard Profiles?

A standard profile is a pre-configured collection of standards designed for a specific technology stack or project type. Profiles make it easy to apply consistent standards across similar projects without having to configure each standard individually.

**Benefits of Profiles**:

- Quick setup for new projects
- Consistency across similar projects
- Easy to share across teams
- Reduces configuration errors
- Simplifies standards management

---

## Frontend Development Profiles

### Profile 1: React/TypeScript Frontend

This profile is designed for React projects using TypeScript.

**Profile Definition**:

```yaml
# .kiro/standards.yaml
profiles:
  - id: react-typescript-frontend
    name: "React/TypeScript Frontend"
    description: "Standards for React projects using TypeScript"
    technology_stack:
      - typescript
      - react
      - jest
      - eslint
    standards:
      - naming-conventions
      - formatting
      - documentation
      - react-best-practices
      - accessibility-standards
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
        remediation_suggestion: "Rename to use camelCase format"

      - id: pascal-case-components
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - react_component
        message: "React components must use PascalCase"
        remediation_suggestion: "Rename component to use PascalCase"

  - id: formatting
    name: "Code Formatting"
    description: "Enforce consistent code formatting"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
      - jsx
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

  - id: documentation
    name: "Documentation"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
    rules:
      - id: component-doc
        type: documentation
        requires_doc: true
        applies_to:
          - react_component
        message: "React components must have JSDoc documentation"
        remediation_suggestion: "Add JSDoc comment describing component props and behavior"

  - id: react-best-practices
    name: "React Best Practices"
    description: "Enforce React best practices"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
      - jsx
    rules:
      - id: no-direct-dom-manipulation
        type: react_pattern
        applies_to:
          - react_component
        message: "Avoid direct DOM manipulation in React components"
        remediation_suggestion: "Use React state and refs instead of direct DOM manipulation"

      - id: use-hooks
        type: react_pattern
        applies_to:
          - react_component
        message: "Use React hooks instead of class components"
        remediation_suggestion: "Convert class component to functional component with hooks"

  - id: accessibility-standards
    name: "Accessibility Standards"
    description: "Enforce accessibility best practices"
    enabled: true
    severity: warning
    applies_to:
      - jsx
      - html
    rules:
      - id: alt-text-required
        type: accessibility
        applies_to:
          - img_tag
        message: "Images must have alt text"
        remediation_suggestion: "Add descriptive alt text to image tags"

      - id: semantic-html
        type: accessibility
        applies_to:
          - html_element
        message: "Use semantic HTML elements"
        remediation_suggestion: "Use semantic elements like <button>, <nav>, <article> instead of <div>"
```

**Usage**:

```bash
# Apply the profile to your project
wst standards profile apply react-typescript-frontend

# Validate your code against the profile
wst validate
```

### Profile 2: Vue.js Frontend

This profile is designed for Vue.js projects.

```yaml
profiles:
  - id: vue-frontend
    name: "Vue.js Frontend"
    description: "Standards for Vue.js projects"
    technology_stack:
      - typescript
      - vue
      - jest
      - eslint
    standards:
      - naming-conventions
      - formatting
      - documentation
      - vue-best-practices
      - accessibility-standards
    enforcement:
      critical_violations: block
      warnings: warn
      info_messages: report

standards:
  - id: vue-best-practices
    name: "Vue.js Best Practices"
    description: "Enforce Vue.js best practices"
    enabled: true
    severity: warning
    applies_to:
      - typescript
      - javascript
      - vue
    rules:
      - id: component-naming
        pattern: "^[A-Z][a-zA-Z0-9]*\\.vue$"
        applies_to:
          - vue_component
        message: "Vue components must use PascalCase in filenames"
        remediation_suggestion: "Rename component file to use PascalCase"

      - id: use-composition-api
        type: vue_pattern
        applies_to:
          - vue_component
        message: "Use Composition API instead of Options API"
        remediation_suggestion: "Refactor component to use Composition API"

      - id: reactive-data
        type: vue_pattern
        applies_to:
          - vue_component
        message: "Use reactive() or ref() for reactive data"
        remediation_suggestion: "Use reactive() or ref() to define reactive data"
```

---

## Backend Development Profiles

### Profile 1: Node.js/Express Backend

This profile is designed for Node.js/Express projects.

```yaml
profiles:
  - id: nodejs-express-backend
    name: "Node.js/Express Backend"
    description: "Standards for Node.js/Express projects"
    technology_stack:
      - typescript
      - nodejs
      - express
      - jest
      - eslint
    standards:
      - naming-conventions
      - formatting
      - documentation
      - api-standards
      - error-handling
      - security-standards
    enforcement:
      critical_violations: block
      warnings: warn
      info_messages: report

standards:
  - id: api-standards
    name: "API Standards"
    description: "Enforce API-specific standards"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - javascript
    rules:
      - id: endpoint-versioning
        pattern: "^/api/v[0-9]+/.*$"
        applies_to:
          - api_endpoint
        message: "API endpoints must follow versioning pattern"
        remediation_suggestion: "Use /api/v1/ prefix for endpoints"

      - id: endpoint-naming
        pattern: "^/api/v[0-9]+/[a-z][a-z0-9-]*(/[a-z][a-z0-9-]*)*$"
        applies_to:
          - api_endpoint
        message: "API endpoints must use kebab-case"
        remediation_suggestion: "Use kebab-case for endpoint paths"

  - id: error-handling
    name: "Error Handling"
    description: "Enforce proper error handling"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - javascript
    rules:
      - id: async-error-handling
        type: error_handling
        applies_to:
          - async_function
        message: "Async functions must have error handling"
        remediation_suggestion: "Add try-catch block or error handler"

      - id: error-response
        type: error_handling
        applies_to:
          - api_endpoint
        message: "API endpoints must return proper error responses"
        remediation_suggestion: "Return error response with status code and message"

  - id: security-standards
    name: "Security Standards"
    description: "Enforce security best practices"
    enabled: true
    severity: critical
    applies_to:
      - typescript
      - javascript
    rules:
      - id: no-hardcoded-secrets
        pattern: "^(password|secret|api_key|token)\\s*=\\s*['\"].*['\"]"
        applies_to:
          - code
        message: "Hardcoded secrets are not allowed"
        remediation_suggestion: "Use environment variables for secrets"

      - id: input-validation
        type: security
        applies_to:
          - api_endpoint
        message: "API endpoints must validate input"
        remediation_suggestion: "Add input validation middleware"
```

### Profile 2: Rust Backend

This profile is designed for Rust backend projects.

```yaml
profiles:
  - id: rust-backend
    name: "Rust Backend"
    description: "Standards for Rust backend projects"
    technology_stack:
      - rust
      - tokio
      - axum
      - sqlx
    standards:
      - naming-conventions
      - formatting
      - documentation
      - api-standards
      - error-handling
      - security-standards
    enforcement:
      critical_violations: block
      warnings: warn
      info_messages: report

standards:
  - id: naming-conventions
    name: "Rust Naming Conventions"
    description: "Enforce Rust naming standards"
    enabled: true
    severity: critical
    applies_to:
      - rust
    rules:
      - id: snake-case-functions
        pattern: "^[a-z][a-z0-9_]*$"
        applies_to:
          - function
          - method
          - variable
        message: "Functions and variables must use snake_case"
        remediation_suggestion: "Rename to use snake_case format"

      - id: pascal-case-types
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - struct
          - enum
          - trait
        message: "Types must use PascalCase"
        remediation_suggestion: "Rename to use PascalCase format"

  - id: documentation
    name: "Rust Documentation"
    description: "Require documentation for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - rust
    rules:
      - id: public-function-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
        message: "Public functions must have doc comments"
        remediation_suggestion: "Add doc comment with description and examples"

      - id: example-in-doc
        type: documentation
        requires_examples: true
        applies_to:
          - public_function
        message: "Public functions should include examples"
        remediation_suggestion: "Add # Examples section with code examples"
```

### Profile 3: Python Backend

This profile is designed for Python backend projects.

```yaml
profiles:
  - id: python-backend
    name: "Python Backend"
    description: "Standards for Python backend projects"
    technology_stack:
      - python
      - fastapi
      - sqlalchemy
      - pytest
    standards:
      - naming-conventions
      - formatting
      - documentation
      - api-standards
      - error-handling
      - security-standards
    enforcement:
      critical_violations: block
      warnings: warn
      info_messages: report

standards:
  - id: naming-conventions
    name: "Python Naming Conventions"
    description: "Enforce PEP 8 naming standards"
    enabled: true
    severity: critical
    applies_to:
      - python
    rules:
      - id: snake-case-functions
        pattern: "^[a-z][a-z0-9_]*$"
        applies_to:
          - function
          - method
          - variable
        message: "Functions and variables must use snake_case"
        remediation_suggestion: "Rename to use snake_case format"

      - id: pascal-case-classes
        pattern: "^[A-Z][a-zA-Z0-9]*$"
        applies_to:
          - class
        message: "Classes must use PascalCase"
        remediation_suggestion: "Rename to use PascalCase format"

  - id: documentation
    name: "Python Documentation"
    description: "Require docstrings for public APIs"
    enabled: true
    severity: warning
    applies_to:
      - python
    rules:
      - id: public-function-docstring
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
        message: "Public functions must have docstrings"
        remediation_suggestion: "Add docstring with description, args, and returns"
```

---

## Full-Stack Development Profiles

### Profile: MERN Stack (MongoDB, Express, React, Node.js)

This profile combines standards for both frontend and backend in a MERN stack project.

```yaml
profiles:
  - id: mern-stack
    name: "MERN Stack"
    description: "Standards for MERN stack projects"
    technology_stack:
      - typescript
      - react
      - nodejs
      - express
      - mongodb
      - jest
      - eslint
    standards:
      - naming-conventions
      - formatting
      - documentation
      - react-best-practices
      - api-standards
      - error-handling
      - security-standards
      - accessibility-standards
    enforcement:
      critical_violations: block
      warnings: warn
      info_messages: report
```

### Profile: Rust Full-Stack (Axum + SvelteKit)

This profile combines standards for Rust backend and SvelteKit frontend.

```yaml
profiles:
  - id: rust-sveltekit-fullstack
    name: "Rust + SvelteKit Full-Stack"
    description: "Standards for Rust backend with SvelteKit frontend"
    technology_stack:
      - rust
      - axum
      - typescript
      - svelte
      - sveltekit
    standards:
      - rust-naming
      - rust-documentation
      - typescript-naming
      - typescript-formatting
      - api-standards
      - error-handling
      - security-standards
    enforcement:
      critical_violations: block
      warnings: warn
      info_messages: report
```

---

## Enterprise Profiles

### Profile: Enterprise TypeScript

This profile is designed for large enterprise TypeScript projects with strict quality requirements.

```yaml
profiles:
  - id: enterprise-typescript
    name: "Enterprise TypeScript"
    description: "Strict standards for enterprise TypeScript projects"
    technology_stack:
      - typescript
      - nodejs
      - jest
      - eslint
      - sonarqube
    standards:
      - strict-naming
      - strict-formatting
      - strict-documentation
      - strict-error-handling
      - strict-security
      - strict-testing
    enforcement:
      critical_violations: block
      warnings: block
      info_messages: report
      auto_fix_enabled: false

standards:
  - id: strict-naming
    name: "Strict Naming Conventions"
    description: "Enforce strict naming conventions"
    enabled: true
    severity: critical
    applies_to:
      - typescript
    rules:
      - id: no-single-letter-vars
        pattern: "^[a-z][a-zA-Z0-9]{2,}$"
        applies_to:
          - variable
        message: "Variables must be at least 3 characters long"
        remediation_suggestion: "Use descriptive variable names"

      - id: private-prefix
        pattern: "^_[a-z][a-zA-Z0-9]*$"
        applies_to:
          - private_property
          - private_method
        message: "Private members must start with underscore"
        remediation_suggestion: "Add underscore prefix to private members"

  - id: strict-documentation
    name: "Strict Documentation"
    description: "Require comprehensive documentation"
    enabled: true
    severity: critical
    applies_to:
      - typescript
    rules:
      - id: all-public-api-doc
        type: documentation
        requires_doc: true
        applies_to:
          - public_function
          - public_class
          - public_property
        message: "All public APIs must have documentation"
        remediation_suggestion: "Add JSDoc comment with description, parameters, and return type"

  - id: strict-testing
    name: "Strict Testing"
    description: "Require comprehensive test coverage"
    enabled: true
    severity: critical
    applies_to:
      - typescript
    rules:
      - id: test-coverage
        type: testing
        min_coverage: 80
        applies_to:
          - module
        message: "Code must have at least 80% test coverage"
        remediation_suggestion: "Add unit tests to increase coverage"
```

### Profile: Enterprise Rust

This profile is designed for large enterprise Rust projects with strict quality requirements.

```yaml
profiles:
  - id: enterprise-rust
    name: "Enterprise Rust"
    description: "Strict standards for enterprise Rust projects"
    technology_stack:
      - rust
      - tokio
      - sqlx
      - cargo
    standards:
      - strict-naming
      - strict-documentation
      - strict-error-handling
      - strict-security
      - strict-testing
    enforcement:
      critical_violations: block
      warnings: block
      info_messages: report
      auto_fix_enabled: false
```

---

## How to Use Profiles

### Step 1: List Available Profiles

View all available profiles:

```bash
wst standards profile list
```

**Output**:

```
Available Profiles:

1. react-typescript-frontend
   Description: Standards for React projects using TypeScript
   Technology Stack: typescript, react, jest, eslint
   Standards: 5

2. nodejs-express-backend
   Description: Standards for Node.js/Express projects
   Technology Stack: typescript, nodejs, express, jest, eslint
   Standards: 6

3. mern-stack
   Description: Standards for MERN stack projects
   Technology Stack: typescript, react, nodejs, express, mongodb, jest, eslint
   Standards: 8

... (more profiles)
```

### Step 2: View Profile Details

View details about a specific profile:

```bash
wst standards profile show react-typescript-frontend
```

**Output**:

```
Profile: react-typescript-frontend
Name: React/TypeScript Frontend
Description: Standards for React projects using TypeScript

Technology Stack:
  - typescript
  - react
  - jest
  - eslint

Standards Included:
  1. naming-conventions
  2. formatting
  3. documentation
  4. react-best-practices
  5. accessibility-standards

Enforcement Policy:
  Critical Violations: block
  Warnings: warn
  Info Messages: report
  Auto-Fix Enabled: false
```

### Step 3: Apply a Profile

Apply a profile to your project:

```bash
wst standards profile apply react-typescript-frontend
```

**Output**:

```
Profile applied successfully
Profile: react-typescript-frontend
Standards Applied: 5
Configuration File: .kiro/standards.yaml

Next steps:
1. Review the configuration: cat .kiro/standards.yaml
2. Validate your code: wst validate
3. Adjust standards as needed for your project
```

### Step 4: Customize the Profile

After applying a profile, you can customize it for your specific needs:

```yaml
# .kiro/standards.yaml
# Customize the applied profile

# Adjust enforcement policy
enforcement:
  critical_violations: block
  warnings: warn
  info_messages: report
  auto_fix_enabled: false

# Modify or add standards
standards:
  # ... existing standards ...

  # Add custom standards
  - id: custom-standards
    name: "Custom Standards"
    description: "Project-specific standards"
    enabled: true
    severity: warning
    applies_to:
      - typescript
    rules:
      - id: custom-rule
        pattern: "^custom_.*$"
        applies_to:
          - variable
        message: "Custom variables must start with 'custom_'"
        remediation_suggestion: "Rename variable to start with 'custom_'"
```

### Step 5: Validate Your Code

Validate your code against the profile:

```bash
wst validate
```

### Step 6: Create a Custom Profile

Create your own profile based on existing profiles:

```bash
wst standards profile create my-custom-profile \
  --description "Custom standards for my project" \
  --technology-stack typescript,react,nodejs \
  --standards naming-conventions,formatting,documentation
```

---

## Best Practices

1. **Start with a Profile**: Use an existing profile as a starting point
2. **Customize Gradually**: Adjust the profile to match your project's needs
3. **Document Changes**: Document why you customized the profile
4. **Share Profiles**: Share profiles across your team
5. **Version Profiles**: Track changes to profiles over time
6. **Review Regularly**: Review and update profiles as your project evolves
7. **Test Profiles**: Test profiles against existing code before enforcing

---

## Related Documentation

- [Standards Definitions](./standards-definitions.md) — Example standards definitions
- [Configuration Examples](./m4-standards-configuration-examples.md) — More configuration examples
- [Best Practices](./m4-standards-validation-best-practices.md) — Best practices for standards
- [API Reference](./m4-standards-system-api-reference.md) — Complete API documentation

---

**Last Updated**: November 20, 2025
