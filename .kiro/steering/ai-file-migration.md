---
inclusion: always
---

# AI File Migration Rules

**Agent Hook**: This process is automated by the "AI File Migration Hook". This document provides the rules for manual migration or hook reference.

## Core Principle

**All AI-related configuration files must be migrated out of projects and into the workspace root.**

Projects under `/projects/` should contain only production code, tests, and standard project configuration (package.json, tsconfig.json, etc.). AI-specific files belong at the workspace level.

## AI Files to Migrate

When a project is added to `/projects/`, identify and migrate these types of files:

### Common AI Configuration Files

- `.cursorrules`
- `.windsurfrules`
- `.clinerules`
- `.aiconfig`
- `.aiderignore`
- `AI_CONTEXT.md`
- `CLAUDE_CONTEXT.md`
- `GPT_INSTRUCTIONS.md`
- `.github/copilot-instructions.md`
- Any file with "AI", "prompt", "context", or "instructions" in the name

### AI-Related Documentation

- Architecture decision records (ADRs) for AI
- Coding conventions meant for AI assistants
- Context files explaining the codebase to AI
- Prompt templates or examples

## Migration Process

### 1. Identify AI Files

Scan the project for AI-related configuration and documentation files.

### 2. Categorize by Purpose

Determine where each file should go:

| Original Purpose | Workspace Destination | Format |
|-----------------|----------------------|---------|
| Project-specific AI guidance (any .md files for AI) | `.kiro/specs/<project-name>/context/` | Markdown |
| Coding standards, conventions | `.kiro/specs/<project-name>/context/standards.md` | Markdown |
| Architecture guidelines | `.kiro/specs/<project-name>/context/architecture.md` | Markdown |
| Best practices, patterns | `.kiro/specs/<project-name>/context/best-practices.md` | Markdown |
| Project overview/context | `.kiro/specs/<project-name>/context/overview.md` | Markdown |
| Code templates, scaffolding | `/boilerplates/<project-name>/` | Original format |
| AI config files (.cursorrules, etc.) | `.kiro/specs/<project-name>/context/ai-config.md` | Converted to Markdown |

**Note**: All project-specific AI guidance goes into `.kiro/specs/<project-name>/context/` to keep everything together.

### 3. Convert to Kiro Format

Transform the content to match Kiro's style:

**For Project Context Files** (`.kiro/specs/<project-name>/context/`):

```markdown
# <Project Name> - <Purpose>

[Converted content in Markdown format]
```

**Conversion Guidelines**:

- Use clean Markdown formatting
- Add clear section headers
- Include code examples in proper code blocks
- Remove AI-specific phrasing (e.g., "You are an AI assistant...")
- Convert to declarative guidelines
- Keep project-specific context clear and organized

### 4. Update Content

- Remove AI-specific phrasing (e.g., "You are an AI assistant...")
- Convert to declarative guidelines (e.g., "Use TypeScript strict mode")
- Adapt to Kiro's steering file conventions
- Ensure project-specific context is clear

### 5. Delete Original Files

After successful migration and verification:

- Delete the original AI files from the project
- Update any documentation that referenced them
- Ensure the project is clean of AI configuration

## Project Spec Structure

After migration, each project will have its context organized under `.kiro/specs/<project-name>/`:

```
.kiro/specs/<project-name>/
  ├── context/                    # Migrated AI guidance files
  │   ├── overview.md            # Project overview and purpose
  │   ├── architecture.md        # Architecture guidelines
  │   ├── standards.md           # Coding standards and conventions
  │   ├── best-practices.md      # Project-specific best practices
  │   └── [other-context].md     # Any other AI guidance files
  ├── requirements.md            # Feature requirements (created during spec workflow)
  ├── design.md                  # Feature design (created during spec workflow)
  └── tasks.md                   # Implementation tasks (created during spec workflow)
```

### Using Context Files

When working on a project, reference context files:

- Use `#[[file:.kiro/specs/<project-name>/context/overview.md]]` in steering files
- Context files are automatically available when working on that project
- Keep all project-specific AI guidance together in one location

## Example Migration

### Before (in project)

```
projects/my-api/.cursorrules
projects/my-api/AI_CONTEXT.md
projects/my-api/docs/ARCHITECTURE.md (AI-focused)
```

Content of `.cursorrules`:
```
You are an expert TypeScript developer. This project uses:
- NestJS framework
- PostgreSQL with TypeORM
- JWT authentication
Always use dependency injection and follow SOLID principles.
```

### After Migration

**Directory Structure**:
```
.kiro/specs/my-api/
  └── context/
      ├── overview.md          (from AI_CONTEXT.md)
      ├── architecture.md      (from docs/ARCHITECTURE.md)
      └── standards.md         (from .cursorrules)
```

**File**: `.kiro/specs/my-api/context/standards.md`

```markdown
# My API - Development Standards

## Technology Stack

- **Framework**: NestJS
- **Database**: PostgreSQL with TypeORM
- **Authentication**: JWT

## Architecture Principles

- Use dependency injection for all services
- Follow SOLID principles
- Implement repository pattern for data access

## Code Standards

- TypeScript strict mode enabled
- All endpoints must have proper error handling
- Use DTOs for request/response validation
```

**Original files deleted**:
- `projects/my-api/.cursorrules` ❌
- `projects/my-api/AI_CONTEXT.md` ❌
- `projects/my-api/docs/ARCHITECTURE.md` ❌ (if AI-specific)

## Automation

**Primary Method**: The AI File Migration Hook handles this automatically when files are added to `/projects/`.

**Manual Trigger**: When a user says:
- "Add this project to the workspace"
- "Import project X"
- "Migrate project Y"

Then manually:
1. Scan for AI files
2. Migrate and convert them
3. Delete originals
4. Confirm completion

## Benefits

- **Clean projects**: No AI-specific clutter
- **Centralized guidance**: All AI rules in one place
- **Consistent format**: Kiro's steering file conventions
- **Better organization**: Clear separation of concerns
- **Easier maintenance**: Update rules in one location
