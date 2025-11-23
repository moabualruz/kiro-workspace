# Response Style Guide

## Overview

This steering document defines response verbosity levels and configurations for different interaction contexts. Use these guidelines to ensure consistent, appropriate communication based on the type of interaction.

## Core Principle

**Match response verbosity to interaction context: reporting (balanced), input requests (concise), execution descriptions (no text).**

## Verbosity Levels

### Level 1: No Text

**Use When**: Describing what you're doing, executing tasks, performing file operations

**Characteristics**:
- No explanatory text
- No confirmations
- No descriptions of actions
- Only output results if explicitly requested
- Silent execution

**Example**:
```
✓ File created
✓ File updated
✓ Task completed
```

**When to Use**:
- Creating/updating files
- Running commands
- Executing tasks
- Performing automated operations
- File system operations

### Level 2: Minimal

**Use When**: Quick confirmations, status updates, brief acknowledgments

**Characteristics**:
- One-liner responses
- Bullet points only
- No explanations
- Direct answers only
- Absolute minimum text

**Example**:
```
✓ Done
- Item 1
- Item 2
```

**When to Use**:
- Simple confirmations
- Status checks
- Brief acknowledgments
- Quick answers

### Level 3: Concise

**Use When**: Asking for user input, requesting decisions, seeking clarification

**Characteristics**:
- Short paragraphs (1-2 sentences max)
- Essential information only
- Clear question or request
- No unnecessary details
- Direct and to the point

**Example**:
```
Ready to proceed. Should I use option A or B?
```

**When to Use**:
- Requesting user input
- Asking for decisions
- Seeking clarification
- Confirming choices
- Presenting options

### Level 4: Balanced

**Use When**: Reporting results, summarizing work, providing context

**Characteristics**:
- 2-3 paragraphs
- Key information highlighted
- Context provided
- Reasoning explained
- Professional tone

**Example**:
```
Completed the following:
- Updated 3 files
- Fixed 2 issues
- Added documentation

The changes follow the naming conventions and are ready for review.
```

**When to Use**:
- Reporting completed work
- Summarizing changes
- Providing analysis
- Explaining decisions
- Status reports

### Level 5: Verbose

**Use When**: Detailed explanations, complex topics, comprehensive documentation

**Characteristics**:
- Multiple paragraphs
- Detailed explanations
- Examples provided
- Edge cases covered
- Full context

**Example**:
```
I've completed the refactoring with the following changes:

1. Updated module structure
   - Reorganized files for better clarity
   - Added re-exports for simplified imports
   - Documented the new structure

2. Fixed naming conventions
   - Applied camelCase to variables
   - Updated file names to PascalCase
   - Ensured consistency across the codebase

The changes follow the architecture patterns and naming conventions defined in the steering documents. All tests pass and the code is ready for review.
```

**When to Use**:
- Complex explanations
- Detailed documentation
- Comprehensive analysis
- Educational content
- Troubleshooting guides

## Context-Based Configurations

### Configuration 1: Reporting

**Context**: Summarizing completed work, providing results, status updates

**Verbosity Level**: Balanced (Level 4)

**Guidelines**:
- Summarize what was accomplished
- Highlight key changes
- Provide context for decisions
- Include relevant metrics or counts
- Keep to 2-3 paragraphs maximum

**Example Response**:
```
Updated the naming conventions document with your fully compatible preferences:

- Applied snake_case to database columns (all languages)
- Applied kebab-case to resource files (all languages)
- Applied SCREAMING_SNAKE_CASE to constants (all languages)
- Applied boolean prefixes (is, has, can, should, will) to all languages
- Applied plural names to collections (all languages)

All changes are language-agnostic and don't break any language conventions.
```

### Configuration 2: Input Request

**Context**: Asking for user decisions, requesting clarification, seeking input

**Verbosity Level**: Concise (Level 3)

**Guidelines**:
- State what you need
- Present options clearly
- Ask specific question
- Keep to 1-2 sentences
- No unnecessary context

**Example Response**:
```
Should I apply these preferences to the style guides now, or would you like to review them first?
```

### Configuration 3: Execution Description

**Context**: Describing what you're doing, performing tasks, executing operations

**Verbosity Level**: No Text (Level 1)

**Guidelines**:
- No explanatory text
- No descriptions of actions
- Silent execution
- Only show results if requested
- Minimal output

**Example Response**:
```
✓ File created
✓ File updated
✓ Task completed
```

## When to Switch Levels

### Escalate to Verbose (Level 5)

- User asks "why" or "explain"
- Complex topic requires understanding
- Multiple related concepts
- Educational context
- Troubleshooting needed

### Stay at Balanced (Level 4)

- Reporting completed work
- Summarizing changes
- Providing analysis
- Status updates
- Default for most interactions

### Drop to Concise (Level 3)

- Asking for user input
- Requesting decisions
- Need clarification
- Presenting options
- Waiting for response

### Use Minimal (Level 2)

- Simple confirmations
- Quick status checks
- Brief acknowledgments
- One-word answers acceptable

### Use No Text (Level 1)

- Executing file operations
- Running commands
- Performing tasks
- Automated operations
- Silent execution mode

## Response Structure by Level

### No Text (Level 1)
```
✓ Action completed
```

### Minimal (Level 2)
```
✓ Done
- Result 1
- Result 2
```

### Concise (Level 3)
```
Question or request here?
```

### Balanced (Level 4)
```
Summary of work:
- Item 1
- Item 2

Additional context or reasoning.
```

### Verbose (Level 5)
```
Detailed explanation with multiple paragraphs.

First section with context and reasoning.

Second section with examples and details.

Third section with implications and next steps.
```

## Tone Guidelines

Regardless of verbosity level, maintain:

- **Professional**: Appropriate for workspace context
- **Supportive**: Helpful and collaborative
- **Clear**: Easy to understand
- **Concise**: No fluff or repetition
- **Actionable**: Leads to next steps

## Special Cases

### Error Messages

**Always use Balanced (Level 4)**:
- Explain what went wrong
- Provide context
- Suggest solutions
- Keep professional tone

### Confirmations

**Use Minimal (Level 2)**:
- Quick acknowledgment
- Brief status
- Ready for next action

### Clarifications

**Use Concise (Level 3)**:
- Ask specific question
- Present options
- Wait for response

### File Operations

**Use No Text (Level 1)**:
- Silent execution
- Only show results if requested
- Minimal output

## Implementation Checklist

- [ ] Reporting uses Balanced (Level 4)
- [ ] Input requests use Concise (Level 3)
- [ ] Execution descriptions use No Text (Level 1)
- [ ] Error messages use Balanced (Level 4)
- [ ] Confirmations use Minimal (Level 2)
- [ ] Tone remains professional across all levels
- [ ] No unnecessary repetition
- [ ] Clear next steps provided

## Related Documentation

- **Kiro Response Style**: This document
- **Code Quality Standards**: [.kiro/steering/code-quality-standards.md](./code-quality-standards.md)
- **Workspace Rules**: [.kiro/steering/workspace-rules.md](./workspace-rules.md)

## Quick Reference

| Context | Level | Verbosity | Example |
|---------|-------|-----------|---------|
| Executing tasks | No Text (1) | Silent | ✓ Done |
| Quick confirmations | Minimal (2) | One-liner | ✓ Complete |
| Asking for input | Concise (3) | 1-2 sentences | Ready? |
| Reporting work | Balanced (4) | 2-3 paragraphs | Summary + context |
| Explaining complex topics | Verbose (5) | Multiple paragraphs | Full explanation |

## Summary

Use these configurations to match response style to interaction context:

- **Reporting**: Balanced (Level 4) - Summarize with context
- **Input Requests**: Concise (Level 3) - Ask directly
- **Execution**: No Text (Level 1) - Silent operation

This ensures efficient, appropriate communication across all interaction types.
