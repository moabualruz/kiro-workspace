# Standard: Code Review

## Description

Code Review is a process where peers examine code changes before merging. It improves code quality, shares knowledge, and catches bugs early.

## Applicability

This standard applies to:

- All projects
- Team collaboration
- Quality assurance
- Knowledge sharing
- Continuous improvement

## Requirements

1. **Require Peer Review**
   - All changes require review
   - Support multiple reviewers
   - Track review status
   - Support approval workflows

2. **Define Review Criteria**
   - Code quality
   - Test coverage
   - Documentation
   - Security
   - Performance

3. **Support Automated Checks**
   - Run linters
   - Run tests
   - Check coverage
   - Verify formatting

4. **Track Review Metrics**
   - Review time
   - Reviewer count
   - Comment count
   - Approval rate

## Implementation

### Step 1: Set Up Code Review Tool

- GitHub Pull Requests
- GitLab Merge Requests
- Gerrit
- Phabricator

### Step 2: Define Review Process

Create review guidelines.

### Step 3: Configure Automated Checks

Set up CI/CD checks.

### Step 4: Track Metrics

Monitor review metrics.

## Examples

### Code Review Checklist

- [ ] Code follows style guide
- [ ] Tests are included
- [ ] Documentation is updated
- [ ] No security issues
- [ ] Performance is acceptable
- [ ] No breaking changes

## Related Standards

- [Linting](./linting-standard.md)
- [Testing](../testing/unit-testing-standard.md)

## Sources

- **Pattern**: Code Review
- **Extracted from**: Workspace documents
- **Industry Standard**: Essential for quality
- **References**:
  - Code Review Best Practices
  - GitHub Code Review Guide

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
