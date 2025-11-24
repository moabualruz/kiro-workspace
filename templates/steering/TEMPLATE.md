---
inclusion: always
---

# [Topic] Steering

**Purpose**: High-level guidance for [topic]. For comprehensive details, see [Comprehensive Guide Link](link).

---

## Core Principles

1. **[Principle 1]**: [Brief explanation of the principle and why it matters]
2. **[Principle 2]**: [Brief explanation of the principle and why it matters]
3. **[Principle 3]**: [Brief explanation of the principle and why it matters]
4. **[Principle 4]** (optional): [Brief explanation of the principle and why it matters]
5. **[Principle 5]** (optional): [Brief explanation of the principle and why it matters]

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| [Aspect 1] | [Standard or guideline] | [Link to comprehensive guide section] |
| [Aspect 2] | [Standard or guideline] | [Link to comprehensive guide section] |
| [Aspect 3] | [Standard or guideline] | [Link to comprehensive guide section] |
| [Aspect 4] | [Standard or guideline] | [Link to comprehensive guide section] |

---

## See Also

- **[Comprehensive Guide Title]**: [Link to comprehensive guide]
- **[Related Resource 1]**: [Link to related resource]
- **[Related Resource 2]**: [Link to related resource]

---

**For detailed guidance, examples, implementation details, and best practices, see the [Comprehensive Guide Title](link).**

---

## Template Usage Instructions

This template is designed to be minimal and focused, providing high-level guidance while directing users to comprehensive guides for detailed information.

### How to Use This Template

1. **Replace [Topic]** with the steering file topic (e.g., "TypeScript", "Testing", "Security")
2. **Add Purpose Statement** that clearly explains what this steering file covers and its scope
3. **Define 3-5 Core Principles** that are fundamental to the topic
4. **Create Quick Reference Table** with key standards and links to comprehensive guides
5. **Add See Also Section** with links to related resources
6. **Link to Comprehensive Guides** in `best-practices/`, `knowledge-base/`, or `templates/` directories

### Structure Guidelines

- **Purpose**: 1-2 sentences explaining the scope and intent
- **Core Principles**: 3-5 principles, each with brief explanation (1-2 sentences)
- **Quick Reference**: 3-4 rows with key aspects, standards, and links
- **See Also**: 2-3 related resources or comprehensive guides
- **Total Length**: Keep steering files minimal (under 100 lines)

### Key Principles for AI Assistants

- **Minimal**: Steering files should be concise and focused, not comprehensive documentation
- **Linked**: Always link to comprehensive guides for detailed information; don't duplicate content
- **Actionable**: Provide clear guidance on what to do and when to apply it
- **Consistent**: Follow this template structure for all steering files
- **Discoverable**: Use clear headings and organization for easy navigation
- **Contextual**: Include information that applies across multiple projects or is workspace-wide
- **Stable**: Only include guidance that is unlikely to change frequently

### What Belongs in a Steering File

✅ **Include**:
- High-level principles and philosophy
- Quick reference tables with key standards
- Links to comprehensive guides for details
- When and why to apply specific patterns
- Cross-project standards and conventions
- Workspace-wide best practices
- Decision criteria for choosing between approaches

❌ **Don't Include**:
- Detailed implementation examples (link to comprehensive guides instead)
- Project-specific guidance (use project context instead)
- Temporary or experimental guidance
- Duplicate content from comprehensive guides
- Step-by-step tutorials or walkthroughs
- Complete code samples (link to templates instead)

### When to Create a New Steering File

Create a new steering file when:

- ✅ You need to provide high-level guidance on a topic
- ✅ The guidance applies across multiple projects
- ✅ You have comprehensive guides to link to
- ✅ The guidance is stable and unlikely to change frequently
- ✅ The topic represents a distinct domain or concern

Do NOT create a steering file when:

- ❌ The guidance is project-specific (use project context instead)
- ❌ The guidance is temporary or experimental
- ❌ You don't have comprehensive guides to link to
- ❌ The guidance is better suited for documentation or comments
- ❌ The topic is a subtopic of an existing steering file

### Consolidation Checklist

When consolidating multiple steering files into one:

- [ ] Identify all source files being consolidated
- [ ] Extract core principles from each source file
- [ ] Identify overlapping content and consolidate
- [ ] Create quick reference table with key standards
- [ ] Add links to comprehensive guides
- [ ] Verify no information is lost
- [ ] Update all cross-references to old files
- [ ] Test all links to ensure they work
- [ ] Document the consolidation decision
- [ ] Update front matter with proper inclusion configuration