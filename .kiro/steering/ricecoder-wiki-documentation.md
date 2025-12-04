# RiceCoder Wiki Documentation Steering

**Purpose**: Guidance for maintaining and updating the RiceCoder wiki as features are implemented.

**Scope**: All ricecoder feature specs and implementations

**Last Updated**: December 3, 2025

---

## Core Principle

Every completed feature must have corresponding wiki documentation. Documentation is not optional—it's part of the definition of done.

---

## Wiki Structure

### Main Wiki Location

```
projects/ricecoder.wiki/
├── Home.md                          # Wiki home page
├── What-is-RiceCoder.md             # Introduction
├── Installation-Setup.md            # Installation guide
├── Quick-Start.md                   # Quick start guide
├── Project-Status.md                # Project status dashboard
├── Development-Roadmap.md           # Development roadmap
├── Architecture-Overview.md         # Architecture documentation
├── Contributing.md                  # Contributing guidelines
├── Glossary.md                      # Terminology
│
├── Configuration.md                 # Configuration guide (PLANNED)
├── CLI-Commands.md                  # CLI commands reference (PLANNED)
├── TUI-Interface.md                 # TUI interface guide (PLANNED)
│
├── Code-Generation.md               # Phase 2 feature (PLANNED)
├── Multi-Agent-Framework.md         # Phase 2 feature (PLANNED)
├── Workflows-Execution.md           # Phase 2 feature (PLANNED)
├── Sessions-Modes.md                # Phase 2 feature (PLANNED)
│
├── LSP-Integration.md               # Phase 3 feature (PLANNED)
├── Code-Completion.md               # Phase 3 feature (PLANNED)
├── Hooks-System.md                  # Phase 3 feature (PLANNED)
│
├── Learning-System.md               # Phase 4 feature (PLANNED)
├── GitHub-Integration.md            # Phase 4 feature (PLANNED)
├── IDE-Integration.md               # Phase 4 feature (PLANNED)
├── Team-Collaboration.md            # Phase 4 feature (PLANNED)
├── Domain-Agents.md                 # Phase 4 feature (PLANNED)
│
├── FAQ.md                           # Frequently asked questions (PLANNED)
└── Troubleshooting.md               # Troubleshooting guide (PLANNED)
```

---

## Documentation Requirements

### For Each Feature

When a feature is completed, create or update the following:

#### 1. Feature Guide Page

**Location**: `projects/ricecoder.wiki/{Feature-Name}.md`

**Content Structure**:

```markdown
# {Feature Name}

**Status**: ✅ Complete | 🚀 In Progress | 📋 Planned

**Phase**: Phase {N}

**Last Updated**: {Date}

---

## Overview

Brief description of the feature and what it does.

## Key Features

- Feature 1
- Feature 2
- Feature 3

## How to Use

Step-by-step usage guide with examples.

## Configuration

Configuration options and examples.

## Examples

Practical examples of using the feature.

## Troubleshooting

Common issues and solutions.

## See Also

- [Related Feature](./Related-Feature.md)
- [Architecture](./Architecture-Overview.md)
- [Contributing](./Contributing.md)

---

*Last updated: {Date}*
```

#### 2. Update Development Roadmap

**File**: `projects/ricecoder.wiki/Development-Roadmap.md`

**Changes**:
- Mark feature as complete (✅)
- Update status from 📋 Planned to ✅ Complete
- Update timeline if needed
- Add link to feature guide

#### 3. Update Project Status

**File**: `projects/ricecoder.wiki/Project-Status.md`

**Changes**:
- Update feature status table
- Update metrics and statistics
- Update success criteria
- Update phase completion percentage

#### 4. Update Main README

**File**: `projects/ricecoder/README.md`

**Changes**:
- Update development status
- Update feature checklist
- Update phase completion info
- Add link to wiki documentation

#### 5. Create Phase Completion Report

**Location**: `projects/ricecoder/PHASE_{N}_COMPLETION.md`

**When**: At the end of each phase

**Content**:
- Executive summary
- Detailed feature descriptions
- Test coverage metrics
- Code quality metrics
- Performance metrics
- Architecture overview
- Key achievements
- Known limitations
- Next steps

---

## Documentation Standards

### Writing Style

- ✅ Clear, concise language
- ✅ Active voice
- ✅ Practical examples
- ✅ Step-by-step instructions
- ✅ Troubleshooting sections

### Structure

- ✅ Clear headings
- ✅ Table of contents (for long pages)
- ✅ Navigation links
- ✅ Related links
- ✅ Last updated date

### Content

- ✅ Overview of feature
- ✅ Key capabilities
- ✅ How to use (with examples)
- ✅ Configuration options
- ✅ Troubleshooting
- ✅ Links to related docs

### Code Examples

- ✅ Practical, runnable examples
- ✅ Correct syntax
- ✅ Clear comments
- ✅ Expected output shown

### Links

- ✅ All links are valid
- ✅ Links use relative paths
- ✅ Links point to existing files
- ✅ Links are descriptive

---

## Workflow

### When Implementing a Feature

1. **Start Implementation**
   - Create feature branch
   - Implement feature
   - Write tests
   - Update code documentation

2. **During Implementation**
   - Keep wiki roadmap updated
   - Note any design decisions
   - Document configuration options
   - Collect usage examples

3. **Before Completing Feature**
   - Create feature guide page
   - Update roadmap
   - Update project status
   - Update main README
   - Add links from home page

4. **After Completing Feature**
   - Review wiki documentation
   - Get feedback from team
   - Update based on feedback
   - Commit with message: "Document {Feature} in wiki"

### At End of Each Phase

1. **Create Phase Report**
   - Summarize all completed features
   - Include metrics and statistics
   - Document achievements
   - Note known limitations

2. **Update Roadmap**
   - Mark phase as complete
   - Update timeline
   - Highlight next phase

3. **Update Status**
   - Update all metrics
   - Update success criteria
   - Update feature tables

4. **Commit**
   - Message: "Complete Phase {N} wiki documentation"

---

## Feature Guide Template

Use this template for feature guide pages:

```markdown
# {Feature Name}

**Status**: ✅ Complete

**Phase**: Phase {N}

**Last Updated**: {Date}

---

## Overview

{Brief description of the feature}

## Key Features

- {Feature 1}
- {Feature 2}
- {Feature 3}

## Installation & Setup

{Setup instructions if needed}

## How to Use

### Basic Usage

{Basic usage example}

### Advanced Usage

{Advanced usage example}

## Configuration

{Configuration options}

```yaml
# Example configuration
key: value
```

## Examples

### Example 1: {Description}

{Code example}

### Example 2: {Description}

{Code example}

## Troubleshooting

### Issue: {Problem}

**Solution**: {Solution}

### Issue: {Problem}

**Solution**: {Solution}

## Performance

{Performance characteristics}

## Limitations

{Known limitations}

## See Also

- [Related Feature](./Related-Feature.md)
- [Architecture](./Architecture-Overview.md)
- [Contributing](./Contributing.md)

---

*Last updated: {Date}*
```

---

## Checklist for Feature Completion

Before marking a feature as complete, ensure:

- [ ] Feature is implemented and tested
- [ ] Code documentation is complete
- [ ] Feature guide page is created
- [ ] Development Roadmap is updated
- [ ] Project Status is updated
- [ ] Main README is updated
- [ ] Links are added from Home page
- [ ] All links are valid
- [ ] Examples are correct and runnable
- [ ] Troubleshooting section is complete
- [ ] Related links are included
- [ ] Last updated date is current

---

## Maintenance

### Regular Updates

- **Weekly**: Check for broken links
- **Monthly**: Update metrics and statistics
- **Per Feature**: Update documentation when feature changes
- **Per Phase**: Create phase completion report

### Link Validation

```bash
# Check for broken links
grep -r "\[.*\](.*\.md)" projects/ricecoder.wiki/ | \
  while read line; do
    link=$(echo "$line" | grep -oP '\(\K[^)]+' | head -1)
    if [ ! -f "projects/ricecoder.wiki/$link" ]; then
      echo "Broken link: $link"
    fi
  done
```

### Consistency Checks

- All pages have consistent formatting
- All pages have navigation links
- All pages have last updated date
- All pages follow naming conventions
- All pages are in correct directory

---

## Common Patterns

### Feature Status Badge

```markdown
**Status**: ✅ Complete | 🚀 In Progress | 📋 Planned
```

### Phase Indicator

```markdown
**Phase**: Phase 1 | Phase 2 | Phase 3 | Phase 4
```

### Last Updated

```markdown
*Last updated: December 3, 2025*
```

### Navigation Links

```markdown
## See Also

- [Related Feature](./Related-Feature.md)
- [Architecture](./Architecture-Overview.md)
- [Contributing](./Contributing.md)
```

---

## Examples

### Good Feature Guide

- Clear overview
- Key features listed
- Step-by-step usage
- Configuration options
- Practical examples
- Troubleshooting section
- Related links
- Current date

### Poor Feature Guide

- Vague overview
- No examples
- No troubleshooting
- Broken links
- Outdated information
- No navigation

---

## Tools & Resources

### Markdown Validation

```bash
# Check markdown syntax
markdownlint projects/ricecoder.wiki/*.md
```

### Link Checking

```bash
# Check for broken links
markdown-link-check projects/ricecoder.wiki/*.md
```

### Spell Checking

```bash
# Check spelling
aspell check projects/ricecoder.wiki/*.md
```

---

## Questions & Feedback

- **GitHub Issues**: [Report documentation issues](https://github.com/moabualruz/ricecoder/issues)
- **GitHub Discussions**: [Discuss documentation](https://github.com/moabualruz/ricecoder/discussions)
- **Pull Requests**: [Suggest improvements](https://github.com/moabualruz/ricecoder/pulls)

---

## See Also

- [Development Roadmap](../projects/ricecoder.wiki/Development-Roadmap.md)
- [Project Status](../projects/ricecoder.wiki/Project-Status.md)
- [Contributing Guide](../projects/ricecoder.wiki/Contributing.md)
- [Architecture Overview](../projects/ricecoder.wiki/Architecture-Overview.md)

---

*Last updated: December 3, 2025*
