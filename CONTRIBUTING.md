# Contributing to the Workspace

Thank you for your interest in contributing to this workspace! This document provides guidelines for contributing boilerplates, templates, documentation, and improvements.

## Code of Conduct

We are committed to providing a welcoming and inclusive environment for all contributors. Please:

- Be respectful and professional
- Welcome diverse perspectives
- Provide constructive feedback
- Report inappropriate behavior to maintainers

## Getting Started

### Prerequisites

- Git knowledge
- Understanding of the workspace structure
- Familiarity with relevant technologies (Spring Boot, Flutter, PostgreSQL, etc.)

### Setting Up Your Environment

1. **Fork the Repository**
   ```bash
   git clone https://github.com/your-username/workspace.git
   cd workspace
   ```

2. **Create a Feature Branch**
   ```bash
   git checkout -b feature/your-feature-name
   ```

3. **Make Your Changes**
   - Follow the guidelines below
   - Test your changes
   - Update documentation

4. **Commit Your Changes**
   ```bash
   git add .
   git commit -m "feat: add new feature"
   ```

5. **Push to Your Fork**
   ```bash
   git push origin feature/your-feature-name
   ```

6. **Create a Pull Request**
   - Provide clear description
   - Reference related issues
   - Include testing information

## Contribution Types

### 1. New Boilerplates

**When to Contribute**:
- New framework or language support
- New architectural pattern
- New domain-specific template

**Requirements**:
- [ ] Complete project structure
- [ ] README.md with setup instructions
- [ ] Example code demonstrating key features
- [ ] Tests for core functionality
- [ ] Documentation of architecture decisions
- [ ] Compatibility matrix (frameworks, versions)
- [ ] Docker/deployment configuration

**Checklist**:
```markdown
## Boilerplate Contribution Checklist

- [ ] Project structure follows workspace conventions
- [ ] README.md is comprehensive and clear
- [ ] Code follows style guide for the language
- [ ] Tests pass and cover core functionality
- [ ] Documentation is complete
- [ ] No hardcoded credentials or secrets
- [ ] Dependencies are up-to-date
- [ ] Dockerfile/deployment config included
- [ ] Examples demonstrate key features
```

### 2. Knowledge Base Articles

**When to Contribute**:
- New technical pattern or best practice
- Integration guide for new technology
- Troubleshooting guide
- Architecture decision record

**Requirements**:
- [ ] Clear, well-structured Markdown
- [ ] Code examples in relevant languages
- [ ] Links to authoritative sources
- [ ] Practical, actionable content
- [ ] Tested examples (if applicable)

**Checklist**:
```markdown
## Knowledge Base Contribution Checklist

- [ ] Article is well-organized with clear sections
- [ ] Code examples are correct and tested
- [ ] Links to sources are included
- [ ] Content is practical and actionable
- [ ] Markdown formatting is consistent
- [ ] No typos or grammatical errors
- [ ] Examples follow workspace conventions
- [ ] Related articles are linked
```

### 3. Templates and Examples

**When to Contribute**:
- New code template
- New configuration example
- New workflow or process template

**Requirements**:
- [ ] Clear purpose and use case
- [ ] Well-commented code
- [ ] README explaining usage
- [ ] Example output or result
- [ ] Customization instructions

**Checklist**:
```markdown
## Template Contribution Checklist

- [ ] Template has clear purpose
- [ ] Code is well-commented
- [ ] README explains how to use
- [ ] Example output is provided
- [ ] Customization instructions included
- [ ] Follows workspace conventions
- [ ] No hardcoded values (use placeholders)
```

### 4. Bug Fixes

**When to Contribute**:
- Fix in boilerplate code
- Documentation error
- Broken example
- Security issue

**Requirements**:
- [ ] Clear description of the bug
- [ ] Steps to reproduce
- [ ] Expected vs actual behavior
- [ ] Fix with tests
- [ ] Updated documentation if needed

**Checklist**:
```markdown
## Bug Fix Contribution Checklist

- [ ] Bug is clearly described
- [ ] Reproduction steps provided
- [ ] Fix is minimal and focused
- [ ] Tests verify the fix
- [ ] No new issues introduced
- [ ] Documentation updated if needed
- [ ] Changelog entry added
```

### 5. Documentation Improvements

**When to Contribute**:
- Clarify existing documentation
- Add missing information
- Fix typos or errors
- Improve examples

**Requirements**:
- [ ] Clear, concise writing
- [ ] Consistent with existing style
- [ ] Accurate and tested
- [ ] Properly formatted

**Checklist**:
```markdown
## Documentation Contribution Checklist

- [ ] Writing is clear and concise
- [ ] Consistent with existing documentation
- [ ] Technically accurate
- [ ] Properly formatted Markdown
- [ ] No typos or grammatical errors
- [ ] Examples are correct
- [ ] Links are working
```

## Quality Standards

### Code Quality

**Requirements**:
- Follow language-specific style guide (see `/style-guides/`)
- Use meaningful variable and function names
- Include comments for complex logic
- Keep functions small and focused
- DRY principle (Don't Repeat Yourself)
- SOLID principles where applicable

**Tools**:
- Use linters (eslint, pylint, ktlint, etc.)
- Use formatters (prettier, black, ktfmt, etc.)
- Run type checkers (TypeScript, mypy, etc.)

### Testing

**Requirements**:
- Unit tests for core functionality
- Integration tests for complex features
- Tests pass locally before submitting PR
- Test coverage for new code

**Guidelines**:
- Tests should be focused and minimal
- Use descriptive test names
- Test both happy path and error cases
- Mock external dependencies
- Use fixtures for test data

### Documentation

**Requirements**:
- README for new boilerplates
- Code comments for complex logic
- Architecture decision records for major changes
- Examples demonstrating usage
- Links to related resources

**Guidelines**:
- Use clear, concise language
- Include code examples
- Provide step-by-step instructions
- Link to authoritative sources
- Keep documentation up-to-date

## Code Review Process

### Review Criteria

Reviewers will check:

1. **Alignment with Workspace Goals**
   - Fits workspace purpose
   - Follows workspace conventions
   - Doesn't duplicate existing content

2. **Quality**
   - Code quality and style
   - Test coverage
   - Documentation completeness

3. **Correctness**
   - No bugs or security issues
   - Examples work correctly
   - Documentation is accurate

4. **Compatibility**
   - Works with supported versions
   - No breaking changes (unless intentional)
   - Backward compatible where possible

### Review Timeline

- **Initial Review**: 3-5 business days
- **Feedback Response**: 2-3 business days
- **Final Approval**: 1-2 business days

### Addressing Feedback

1. **Understand the Feedback**
   - Ask clarifying questions if needed
   - Review related guidelines

2. **Make Changes**
   - Update your branch
   - Commit with clear messages
   - Push changes

3. **Respond to Comments**
   - Explain your changes
   - Link to relevant documentation
   - Ask for re-review

## Commit Message Guidelines

### Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Types

- `feat`: New feature or boilerplate
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Test additions or changes
- `chore`: Build, dependencies, etc.

### Examples

```
feat(boilerplate): add Spring Boot 3.4 enterprise boilerplate

- Modular monolith architecture
- Multi-tenancy support
- Event-driven architecture
- Comprehensive observability

Closes #123
```

```
fix(docs): correct PostgreSQL multi-tenant example

The schema-per-tenant example had incorrect SQL syntax.

Fixes #456
```

## Pull Request Guidelines

### PR Title

- Clear and descriptive
- Use conventional commit format
- Reference issue number if applicable

### PR Description

```markdown
## Description
[Brief description of changes]

## Type of Change
- [ ] New boilerplate
- [ ] New documentation
- [ ] Bug fix
- [ ] Enhancement
- [ ] Breaking change

## Related Issues
Closes #[issue number]

## Testing
[Describe how you tested this]

## Checklist
- [ ] Code follows style guidelines
- [ ] Tests pass locally
- [ ] Documentation is updated
- [ ] No new warnings generated
- [ ] Changes are backward compatible
```

### PR Size

- Keep PRs focused and reasonably sized
- Large changes should be broken into multiple PRs
- Aim for 200-400 lines of changes per PR

## Workspace Conventions

### Directory Structure

Follow the workspace directory structure:

```
workspace/
├── boilerplates/          # Project templates
├── knowledge-base/        # Technical documentation
├── templates/             # Code templates
├── best-practices/        # Guidelines and patterns
├── operations/            # Operational procedures
├── checklists/            # Development checklists
├── style-guides/          # Language-specific guides
└── .kiro/                 # Workspace configuration
```

### Naming Conventions

- **Directories**: kebab-case (e.g., `kotlin-spring-boot-enterprise`)
- **Files**: kebab-case for documentation (e.g., `multi-tenant-patterns.md`)
- **Code**: Follow language conventions (camelCase for Java/Kotlin, snake_case for Python, etc.)

### Documentation Format

- Use Markdown for all documentation
- Include clear section headers
- Use code blocks with language specification
- Include links to related resources
- Keep line length reasonable (80-100 characters)

## Licensing

By contributing to this workspace, you agree that your contributions will be licensed under the same license as the workspace (typically MIT or Apache 2.0).

## Getting Help

### Questions

- Check existing documentation
- Search closed issues for similar questions
- Create a discussion or issue with your question

### Issues

- Search for existing issues first
- Provide clear reproduction steps
- Include relevant configuration and versions
- Include error messages and logs

### Discussions

- Use discussions for questions and ideas
- Use issues for bugs and feature requests

## Recognition

Contributors will be recognized in:

- CHANGELOG.md (for significant contributions)
- Contributors list (if maintained)
- Release notes (for major contributions)

## Additional Resources

- [GOVERNANCE.md](./GOVERNANCE.md) - Governance model
- [WORKSPACE-VERSIONING.md](./WORKSPACE-VERSIONING.md) - Versioning strategy
- [BREAKING-CHANGES.md](./BREAKING-CHANGES.md) - Breaking change policy
- [Style Guides](./style-guides/) - Language-specific guidelines
- [Best Practices](./best-practices/) - Architectural patterns

## Questions?

If you have questions about contributing, please:

1. Check this document
2. Review related documentation
3. Create an issue with your question
4. Contact maintainers

Thank you for contributing!
