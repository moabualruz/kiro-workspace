# Contributing to the Workspace

Thank you for your interest in contributing to the workspace! This document provides guidelines for contributing to workspace resources including templates, boilerplates, rules, and documentation.

## Table of Contents

1. [Code of Conduct](#code-of-conduct)
2. [Getting Started](#getting-started)
3. [Contribution Types](#contribution-types)
4. [Contribution Process](#contribution-process)
5. [Coding Standards](#coding-standards)
6. [Testing Requirements](#testing-requirements)
7. [Documentation Requirements](#documentation-requirements)
8. [Review Process](#review-process)
9. [Feedback and Support](#feedback-and-support)

## Code of Conduct

### Our Commitment

We are committed to providing a welcoming and inclusive environment for all contributors. We expect all contributors to:

- Be respectful and professional
- Welcome diverse perspectives and experiences
- Provide constructive feedback
- Focus on what is best for the community
- Show empathy towards other community members

### Unacceptable Behavior

The following behaviors are unacceptable:

- Harassment or discrimination
- Offensive comments or language
- Personal attacks
- Trolling or inflammatory comments
- Unwelcome sexual attention
- Any form of abuse

### Reporting Issues

If you experience or witness unacceptable behavior, please report it to the workspace administrators at [governance@workspace.local](mailto:governance@workspace.local).

## Getting Started

### Prerequisites

Before contributing, ensure you have:

- Access to the workspace repository
- Rust toolchain installed (for code contributions)
- Git installed and configured
- Understanding of workspace structure and conventions

### Setting Up Your Environment

1. **Clone the Repository**:
   ```bash
   git clone https://github.com/workspace/automation.git
   cd automation
   ```

2. **Install Dependencies**:
   ```bash
   cargo build
   ```

3. **Run Tests**:
   ```bash
   cargo test
   ```

4. **Create a Branch**:
   ```bash
   git checkout -b feature/your-feature-name
   ```

### Workspace Structure

```
workspace/
├── boilerplates/          # Project scaffolding templates
├── templates/             # Code and documentation templates
├── best-practices/        # Universal best practices
├── style-guides/          # Coding standards
├── knowledge-base/        # Technical documentation
├── operations/            # Operational procedures
├── checklists/            # Development checklists
├── automation/            # AutoHelper implementation
│   └── src/              # Rust source code
└── .kiro/                # Kiro configuration
    ├── steering/         # AI guidance files
    └── specs/            # Feature specifications
```

## Contribution Types

### 1. Template Contributions

**What**: Code templates for specific components or patterns

**Where**: `/templates/` directory

**Examples**:
- REST API endpoint template
- React component template
- Database migration template
- Configuration file template

**Requirements**:
- Clear placeholder syntax
- Comprehensive documentation
- Usage examples
- Tested with sample projects

### 2. Boilerplate Contributions

**What**: Complete project scaffolding for specific tech stacks

**Where**: `/boilerplates/` directory

**Examples**:
- NestJS microservice boilerplate
- React web app boilerplate
- Python FastAPI boilerplate
- Go microservice boilerplate

**Requirements**:
- Complete and functional
- Includes all necessary files
- Tested and verified
- Comprehensive documentation

### 3. Best Practice Contributions

**What**: Universal best practices and patterns

**Where**: `/best-practices/` directory

**Examples**:
- API design best practices
- Security best practices
- Performance optimization practices
- Testing best practices

**Requirements**:
- Evidence-based and well-researched
- Applicable across projects
- Clear examples and rationale
- Links to authoritative sources

### 4. Style Guide Contributions

**What**: Coding standards and conventions

**Where**: `/style-guides/` directory

**Examples**:
- TypeScript style guide
- Python style guide
- Rust style guide
- Go style guide

**Requirements**:
- Comprehensive and detailed
- Consistent with language conventions
- Includes examples
- Covers edge cases

### 5. Documentation Contributions

**What**: Technical documentation and guides

**Where**: `/knowledge-base/` or `/operations/` directories

**Examples**:
- Architecture documentation
- Operational procedures
- Troubleshooting guides
- Integration guides

**Requirements**:
- Clear and well-organized
- Includes examples and diagrams
- Covers common use cases
- Includes troubleshooting section

### 6. Rule Contributions

**What**: Workspace rules and governance

**Where**: `.kiro/steering/` directory

**Examples**:
- Naming convention rules
- Architecture pattern rules
- Security constraint rules
- Compliance requirement rules

**Requirements**:
- Clear and unambiguous
- Justified with rationale
- Tested with sample projects
- Includes enforcement mechanism

### 7. Code Contributions

**What**: Enhancements to AutoHelper implementation

**Where**: `/automation/src/` directory

**Examples**:
- New generator implementation
- New validator implementation
- Bug fixes
- Performance improvements

**Requirements**:
- Follows Rust best practices
- Comprehensive tests
- Documentation and comments
- Passes all checks

## Contribution Process

### Step 1: Identify Contribution

Determine what you want to contribute:

- Is it a new template, boilerplate, or best practice?
- Is it a bug fix or enhancement?
- Is it documentation or a guide?
- Is it a new rule or governance change?

### Step 2: Check for Duplicates

Before starting, check if similar contribution exists:

- Search existing templates and boilerplates
- Check best practices and style guides
- Review open pull requests
- Ask in community channels if unsure

### Step 3: Create an Issue (Optional)

For significant contributions, create an issue first:

- Describe what you want to contribute
- Explain why it's needed
- Link to related issues or discussions
- Get feedback before starting work

### Step 4: Create a Branch

Create a feature branch for your work:

```bash
git checkout -b feature/your-feature-name
```

Use descriptive branch names:
- `feature/add-graphql-template`
- `fix/improve-error-handling`
- `docs/add-deployment-guide`
- `style/update-typescript-guide`

### Step 5: Make Changes

Implement your contribution:

- Follow coding standards (see below)
- Include tests (see below)
- Include documentation (see below)
- Commit with clear messages

### Step 6: Test Your Changes

Thoroughly test your contribution:

- Run all tests: `cargo test`
- Test with sample projects
- Verify documentation builds
- Check for linting errors

### Step 7: Submit a Pull Request

Submit your changes for review:

1. Push your branch: `git push origin feature/your-feature-name`
2. Create a pull request on GitHub
3. Fill out the PR template completely
4. Link related issues
5. Request reviewers

### Step 8: Address Feedback

Respond to reviewer feedback:

- Make requested changes
- Explain any disagreements
- Update tests and documentation
- Push updates to your branch

### Step 9: Merge

Once approved, your contribution is merged:

- Maintainer merges your PR
- Your contribution is published
- You're credited as contributor

## Coding Standards

### Rust Code Standards

**Formatting**:
- Use `rustfmt` for formatting
- Run `cargo fmt` before committing
- Follow Rust naming conventions

**Style**:
- Use meaningful variable names
- Keep functions focused and small
- Use type system effectively
- Avoid unsafe code unless necessary

**Documentation**:
- Include doc comments for public items
- Provide examples in doc comments
- Document error cases
- Include rationale for complex logic

**Error Handling**:
- Use `Result` for fallible operations
- Provide context in error messages
- Don't panic in library code
- Handle all error cases

**Testing**:
- Write tests for all public functions
- Test error cases
- Test edge cases
- Aim for >80% code coverage

### Template Standards

**Syntax**:
- Use `{{placeholder}}` for substitutions
- Use `{{#if condition}}...{{/if}}` for conditionals
- Use `{{#each items}}...{{/each}}` for loops
- Document all placeholders

**Structure**:
- Organize logically
- Include comments
- Follow language conventions
- Provide complete examples

**Documentation**:
- Include usage instructions
- Document all placeholders
- Provide example output
- Include troubleshooting

### Documentation Standards

**Format**:
- Use Markdown for all documentation
- Use clear headings and structure
- Include table of contents for long docs
- Use code blocks for examples

**Content**:
- Write clearly and concisely
- Use active voice
- Avoid jargon or explain it
- Include examples
- Provide links to related docs

**Organization**:
- Group related content
- Use consistent structure
- Include navigation
- Keep files focused

## Testing Requirements

### Unit Tests

All code contributions must include unit tests:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_functionality() {
        // Test implementation
    }

    #[test]
    fn test_error_handling() {
        // Test error cases
    }

    #[test]
    fn test_edge_cases() {
        // Test edge cases
    }
}
```

### Integration Tests

For significant features, include integration tests:

```bash
tests/
├── integration_test.rs
└── fixtures/
    └── sample_data.json
```

### Template Testing

Test templates with sample projects:

1. Create sample project
2. Apply template
3. Verify output
4. Check for errors
5. Document results

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output
cargo test -- --nocapture

# Run with coverage
cargo tarpaulin
```

## Documentation Requirements

### Code Documentation

All code must include:

- **Module Documentation**: Describe module purpose
- **Function Documentation**: Describe what function does
- **Parameter Documentation**: Describe parameters
- **Return Documentation**: Describe return value
- **Error Documentation**: Describe error cases
- **Examples**: Include usage examples

### Template Documentation

All templates must include:

- **README**: Overview and usage
- **Placeholders**: Document all placeholders
- **Examples**: Show example output
- **Troubleshooting**: Common issues and solutions

### Contribution Documentation

Include in your PR:

- **Description**: What does this contribute?
- **Motivation**: Why is this needed?
- **Testing**: How was it tested?
- **Documentation**: What documentation was added?
- **Breaking Changes**: Any breaking changes?

## Review Process

### Review Criteria

Contributions are reviewed for:

1. **Correctness**: Does it work as intended?
2. **Quality**: Does it follow standards?
3. **Testing**: Is it adequately tested?
4. **Documentation**: Is it well documented?
5. **Governance**: Does it respect workspace rules?
6. **Performance**: Is it performant?
7. **Security**: Are there security concerns?

### Review Timeline

- **Initial Review**: 1-2 days
- **Feedback Response**: 1-2 days
- **Final Approval**: 1 day
- **Total**: 3-5 days

### Reviewer Roles

- **Code Reviewer**: Reviews code quality and correctness
- **Architect Reviewer**: Reviews architecture and design
- **Maintainer**: Approves and merges

### Feedback Guidelines

Reviewers provide constructive feedback:

- Be respectful and professional
- Explain the reasoning
- Suggest improvements
- Acknowledge good work
- Ask questions if unclear

## End-to-End Contribution Workflow Example

This section walks through a complete contribution from start to finish. We'll use a real example: adding a new TypeScript template.

### Example: Adding a New TypeScript Template

#### Step 1: Fork and Clone

```bash
# Fork the repository on GitHub (click "Fork" button)

# Clone your fork
git clone https://github.com/YOUR-USERNAME/automation.git
cd automation

# Add upstream remote
git remote add upstream https://github.com/workspace/automation.git
```

#### Step 2: Create a Feature Branch

```bash
# Update main branch
git checkout main
git pull upstream main

# Create feature branch with descriptive name
git checkout -b feature/add-typescript-react-template
```

#### Step 3: Make Your Changes

Create the new template file:

```bash
# Create template directory
mkdir -p templates/ui-compositions/react-typescript

# Create template files
cat > templates/ui-compositions/react-typescript/component-template.tsx << 'EOF'
import React from 'react';

/**
 * {{ComponentName}} Component
 * 
 * Description: {{description}}
 * 
 * @example
 * ```tsx
 * <{{ComponentName}} prop1="value" />
 * ```
 */
export interface {{ComponentName}}Props {
  /** Prop description */
  prop1: string;
  /** Optional prop */
  prop2?: number;
}

export const {{ComponentName}}: React.FC<{{ComponentName}}Props> = ({
  prop1,
  prop2 = 0,
}) => {
  return (
    <div className="{{component-name}}">
      {prop1}
    </div>
  );
};

export default {{ComponentName}};
EOF

# Create example file
cat > templates/ui-compositions/react-typescript/component-example.tsx << 'EOF'
import React from 'react';
import { Button } from './component-template';

/**
 * Example usage of Button component
 */
export const ButtonExample: React.FC = () => {
  const handleClick = () => {
    console.log('Button clicked');
  };

  return (
    <div>
      <Button label="Click me" onClick={handleClick} />
      <Button label="Disabled" disabled />
    </div>
  );
};
EOF

# Create README
cat > templates/ui-compositions/react-typescript/README.md << 'EOF'
# React TypeScript Component Template

Template for creating React components with TypeScript.

## Usage

Replace placeholders:
- `{{ComponentName}}`: Component name (PascalCase)
- `{{description}}`: Component description
- `{{component-name}}`: Component name (kebab-case)

## Example

See `component-example.tsx` for usage example.
EOF
```

#### Step 4: Test Your Changes

```bash
# Verify files are created
ls -la templates/ui-compositions/react-typescript/

# Check TypeScript syntax (if you have TypeScript installed)
npx tsc --noEmit templates/ui-compositions/react-typescript/component-template.tsx

# Run any existing tests
cargo test

# Verify documentation builds
# (if applicable to your contribution)
```

#### Step 5: Commit Your Changes

```bash
# Stage your changes
git add templates/ui-compositions/react-typescript/

# Commit with clear message
git commit -m "feat: add React TypeScript component template

- Add component template with TypeScript support
- Include example usage and documentation
- Support for props interface and default exports

Closes #123"
```

**Commit Message Format**:
- Type: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`
- Scope: `templates`, `boilerplates`, `docs`, etc.
- Subject: Clear, concise description
- Body: Detailed explanation (optional)
- Footer: Issue references (optional)

#### Step 6: Push and Create Pull Request

```bash
# Push to your fork
git push origin feature/add-typescript-react-template

# Go to GitHub and create a pull request
# - Title: "Add React TypeScript component template"
# - Description: Fill out the PR template completely
# - Link related issues
# - Request reviewers
```

**PR Template Example**:

```markdown
## Description
Adds a new React TypeScript component template for creating type-safe React components.

## Type of Change
- [x] New template
- [ ] Bug fix
- [ ] Enhancement
- [ ] Documentation

## Related Issues
Closes #123

## Testing
- [x] Verified TypeScript syntax
- [x] Tested with sample project
- [x] Documentation reviewed

## Checklist
- [x] Follows coding standards
- [x] Includes documentation
- [x] Tested thoroughly
- [x] No breaking changes
```

#### Step 7: Address Feedback

```bash
# Make requested changes
# Edit files as needed

# Stage and commit changes
git add templates/ui-compositions/react-typescript/
git commit -m "refactor: improve component template based on feedback

- Add JSDoc comments
- Improve prop documentation
- Add error handling example"

# Push updates
git push origin feature/add-typescript-react-template
```

#### Step 8: Merge

Once approved:

```bash
# Maintainer merges your PR on GitHub
# Your branch is deleted
# Your contribution is published!

# Update your local main branch
git checkout main
git pull upstream main

# Delete local feature branch
git branch -d feature/add-typescript-react-template
```

### Key Takeaways

1. **Branch naming**: Use descriptive names (`feature/`, `fix/`, `docs/`)
2. **Commit messages**: Clear, concise, with context
3. **Testing**: Always test before submitting
4. **Documentation**: Include README and examples
5. **Communication**: Respond to feedback promptly
6. **Patience**: Review takes time, be patient

## Feedback and Support

### Getting Help

If you need help:

- **Questions**: Ask in community channels
- **Issues**: Report issues on GitHub
- **Discussions**: Join GitHub discussions
- **Mentoring**: Request mentoring from maintainers

### Community Channels

- **Slack**: #workspace-contributors
- **Discord**: Workspace Community Server
- **GitHub Discussions**: https://github.com/workspace/automation/discussions
- **Email**: contributors@workspace.local

### Recognition

We recognize and credit all contributors:

- Listed in CONTRIBUTORS.md
- Mentioned in release notes
- Recognized in community
- Invited to contributor meetings

### Contributor License Agreement

By contributing, you agree that:

- Your contribution is your original work
- You grant the workspace a license to use your contribution
- You understand the workspace license terms
- You have the right to make this contribution

## Questions?

If you have questions about contributing:

1. Check this document
2. Check existing issues and PRs
3. Ask in community channels
4. Contact maintainers

---

**Last Updated**: 2024-11-29
**Version**: 1.1.0
**Maintained By**: Workspace Maintainers

Thank you for contributing to the workspace!
