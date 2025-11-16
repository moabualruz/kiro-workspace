# Extension Guidelines

## Overview

This document provides guidelines for safely extending the workspace without introducing breaking changes or conflicts. Extensions include new boilerplates, templates, documentation, and features.

## Core Principles

1. **Backward Compatibility**: Extensions must not break existing functionality
2. **Isolation**: Extensions should be self-contained and not affect other areas
3. **Consistency**: Extensions should follow workspace conventions
4. **Documentation**: Extensions must be well-documented
5. **Testing**: Extensions must be tested and verified
6. **Discoverability**: Extensions must be discoverable and easy to find

## Types of Extensions

### Type 1: New Boilerplates

**Purpose**: Project templates for new frameworks or domains

**Guidelines**:
- [ ] Follow modular monolith architecture (if applicable)
- [ ] Include comprehensive README
- [ ] Include example features
- [ ] Include tests
- [ ] Include Docker support
- [ ] Document architecture decisions
- [ ] Provide migration path to microservices (if applicable)
- [ ] Use latest stable framework versions
- [ ] Include security best practices
- [ ] Include observability integration

**Naming Convention**:
```
boilerplates/[language]-[framework]-[optional-domain]/
Examples:
- boilerplates/kotlin-spring-boot-enterprise/
- boilerplates/flutter-melos-monorepo/
- boilerplates/python-fastapi-healthcare/
```

**Checklist**:
```markdown
## New Boilerplate Checklist

- [ ] Project structure follows conventions
- [ ] README is comprehensive
- [ ] Code follows style guide
- [ ] Tests pass and cover core functionality
- [ ] Documentation is complete
- [ ] No hardcoded credentials
- [ ] Dependencies are up-to-date
- [ ] Docker/deployment config included
- [ ] Examples demonstrate key features
- [ ] Architecture decisions documented
- [ ] Security best practices implemented
- [ ] Observability integrated
```

### Type 2: New Knowledge Base Articles

**Purpose**: Technical documentation and guides

**Guidelines**:
- [ ] Clear, well-structured Markdown
- [ ] Code examples in relevant languages
- [ ] Links to authoritative sources
- [ ] Practical, actionable content
- [ ] Tested examples (if applicable)
- [ ] Related articles linked
- [ ] No duplication of existing content
- [ ] Consistent with existing documentation style

**Naming Convention**:
```
knowledge-base/[category]/[topic].md
Examples:
- knowledge-base/architecture/multi-tenancy.md
- knowledge-base/databases/postgresql-multi-tenant.md
- knowledge-base/healthcare/fhir-fundamentals.md
```

**Checklist**:
```markdown
## New Knowledge Base Article Checklist

- [ ] Article is well-organized
- [ ] Code examples are correct
- [ ] Links to sources included
- [ ] Content is practical
- [ ] Markdown formatting is consistent
- [ ] No typos or errors
- [ ] Examples follow conventions
- [ ] Related articles linked
- [ ] No duplication of existing content
```

### Type 3: New Templates

**Purpose**: Reusable code templates

**Guidelines**:
- [ ] Clear purpose and use case
- [ ] Well-commented code
- [ ] README explaining usage
- [ ] Example output or result
- [ ] Customization instructions
- [ ] No hardcoded values (use placeholders)
- [ ] Follows workspace conventions
- [ ] Tested and verified

**Naming Convention**:
```
templates/[category]/[template-name]/
Examples:
- templates/domain/events/
- templates/infrastructure/kafka/
- templates/workflows/approval-workflow/
```

**Checklist**:
```markdown
## New Template Checklist

- [ ] Template has clear purpose
- [ ] Code is well-commented
- [ ] README explains usage
- [ ] Example output provided
- [ ] Customization instructions included
- [ ] Follows conventions
- [ ] No hardcoded values
- [ ] Tested and verified
```

### Type 4: New Best Practices

**Purpose**: Guidelines and patterns

**Guidelines**:
- [ ] Practical, actionable advice
- [ ] Real-world examples
- [ ] Trade-offs and considerations
- [ ] Links to authoritative sources
- [ ] Common pitfalls and solutions
- [ ] Consistent with existing practices
- [ ] No duplication of existing content

**Naming Convention**:
```
best-practices/[category]/[topic].md
Examples:
- best-practices/api-design/semantic-versioning.md
- best-practices/white-labeling/runtime-theme-configuration.md
```

**Checklist**:
```markdown
## New Best Practice Checklist

- [ ] Advice is practical and actionable
- [ ] Real-world examples included
- [ ] Trade-offs discussed
- [ ] Sources linked
- [ ] Common pitfalls covered
- [ ] Consistent with existing practices
- [ ] No duplication
```

### Type 5: New Checklists

**Purpose**: Quality and compliance checklists

**Guidelines**:
- [ ] Clear, actionable items
- [ ] Organized by category
- [ ] Links to detailed guides
- [ ] Examples and templates
- [ ] Verification procedures
- [ ] Consistent with existing checklists

**Naming Convention**:
```
checklists/[category]/[checklist-name].md
Examples:
- checklists/compliance/hipaa-compliance.md
- checklists/deployment-preparation.md
```

**Checklist**:
```markdown
## New Checklist Checklist

- [ ] Items are clear and actionable
- [ ] Well-organized by category
- [ ] Links to guides included
- [ ] Examples provided
- [ ] Verification procedures clear
- [ ] Consistent with existing checklists
```

## Safety Guidelines

### Avoiding Breaking Changes

**Do**:
- Add new files and directories
- Add new sections to existing documents
- Add new properties to configuration (with defaults)
- Add new optional features
- Deprecate before removing

**Don't**:
- Remove existing files or directories
- Remove existing sections from documents
- Remove required configuration properties
- Change existing behavior
- Remove features without deprecation

### Avoiding Conflicts

**Do**:
- Use unique, descriptive names
- Follow naming conventions
- Check for existing similar content
- Link to related content
- Organize logically

**Don't**:
- Use generic names that might conflict
- Duplicate existing content
- Create conflicting patterns
- Ignore existing organization
- Create isolated content

### Ensuring Consistency

**Do**:
- Follow workspace conventions
- Use consistent formatting
- Follow style guides
- Use consistent terminology
- Link to related content

**Don't**:
- Introduce new conventions
- Use inconsistent formatting
- Ignore style guides
- Use inconsistent terminology
- Create isolated content

## Extension Validation

### Pre-Submission Checklist

Before submitting an extension:

1. **Completeness**
   - [ ] All required files included
   - [ ] Documentation complete
   - [ ] Examples working
   - [ ] Tests passing

2. **Quality**
   - [ ] Code follows style guide
   - [ ] Documentation is clear
   - [ ] No typos or errors
   - [ ] Consistent formatting

3. **Compatibility**
   - [ ] No breaking changes
   - [ ] Works with supported versions
   - [ ] No conflicts with existing content
   - [ ] Backward compatible

4. **Conventions**
   - [ ] Follows naming conventions
   - [ ] Follows directory structure
   - [ ] Follows documentation style
   - [ ] Follows code style

### Review Process

Extensions go through review:

1. **Automated Checks**
   - Linting and formatting
   - Link validation
   - Spell checking

2. **Maintainer Review**
   - Completeness check
   - Quality assessment
   - Compatibility verification
   - Convention compliance

3. **Community Feedback**
   - Open for comments
   - Feedback incorporated
   - Revisions made

4. **Approval**
   - Merged into workspace
   - Announced to community

## Extension Maintenance

### Keeping Extensions Current

**Monthly**:
- Review for errors
- Update examples if needed
- Fix documentation issues

**Quarterly**:
- Review framework versions
- Update for new versions
- Expand documentation

**Annually**:
- Comprehensive review
- Update best practices
- Refresh examples
- Plan enhancements

### Deprecating Extensions

If an extension becomes obsolete:

1. **Announcement** (MINOR release)
   - Mark as deprecated
   - Provide migration path
   - Set sunset date (minimum 6 months)

2. **Transition Period** (2-3 MINOR releases)
   - Keep available
   - Provide migration guides
   - Gather feedback

3. **Removal** (MAJOR release)
   - Archive materials
   - Document in BREAKING-CHANGES.md
   - Provide final migration guide

## Extension Examples

### Example 1: New Boilerplate

**Name**: `kotlin-spring-boot-healthcare`

**Structure**:
```
boilerplates/kotlin-spring-boot-healthcare/
├── README.md
├── ARCHITECTURE.md
├── src/
│   ├── main/kotlin/com/example/healthcare/
│   │   ├── domain/
│   │   ├── application/
│   │   ├── infrastructure/
│   │   └── interfaces/
│   └── test/
├── build.gradle.kts
├── docker-compose.yml
└── docs/
```

**Key Features**:
- FHIR resource models
- HL7 v2 integration
- HIPAA compliance
- Patient data security
- Audit logging

### Example 2: New Knowledge Base Article

**Name**: `knowledge-base/healthcare/fhir-fundamentals.md`

**Sections**:
- FHIR Overview
- Resource Models
- RESTful API Patterns
- Search Parameters
- Code Examples
- References

### Example 3: New Template

**Name**: `templates/healthcare/fhir-patient/`

**Contents**:
- Patient resource template
- Validation examples
- Search examples
- Integration examples

## Getting Help

### Questions About Extensions

1. Review this guide
2. Check existing extensions
3. Create an issue with questions
4. Contact maintainers

### Feedback on Extensions

- Create issues for improvements
- Suggest enhancements
- Share use cases
- Contribute improvements

## References

- [CONTRIBUTING.md](./CONTRIBUTING.md) - Contribution guidelines
- [GOVERNANCE.md](./GOVERNANCE.md) - Governance model
- [BREAKING-CHANGES.md](./BREAKING-CHANGES.md) - Breaking change policy
- [DOMAIN-ONBOARDING.md](./DOMAIN-ONBOARDING.md) - Domain onboarding
- [Style Guides](./style-guides/) - Language-specific guidelines
