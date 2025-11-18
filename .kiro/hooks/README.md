# Agent Hooks Documentation

**Status**: ✅ All recommended hooks have been created and are active.

This directory contains documentation for agent hooks that automate workspace rules.

## What Are Agent Hooks?

Agent hooks allow automatic AI execution when specific events occur (file save, file add, etc.) or when you click a button/shortcut.

## Recommended Hooks

### 1. AI File Migration Hook (Automatic)

**Purpose**: Automatically migrate AI config files when new projects are added

**Trigger**: When files are added to `/projects/` directory

**Actions**:

1. Scan new files for AI configuration (`.cursorrules`, `.windsurfrules`, AI `.md` files)
2. Migrate them to `.kiro/specs/<project-name>/context/`
3. Convert to clean Markdown format
4. Delete original AI files from project
5. Notify user of migration results

**Benefits**:

- No manual migration needed
- Projects stay clean automatically
- Consistent format enforcement

**Setup**: Create hook in Kiro Hook UI with:

- Event: File added
- Path pattern: `projects/**/*`
- Filter: Files matching AI config patterns

### 2. Boilerplate Auto-Correction Hook (Automatic)

**Purpose**: Automatically fix issues and update source templates

**Trigger**: After code generation or file save

**Actions**:

1. Run diagnostics on generated file
2. If issues found:
   - Fix the generated file
   - Identify source (boilerplate/template)
   - Update source file
   - Log correction for tracking

**Benefits**:

- Self-improving templates
- Consistent code quality
- Reduced manual fixes

**Setup**: Create hook in Kiro Hook UI with:

- Event: File saved
- Path pattern: `projects/**/*.{ts,tsx,js,jsx,py,rs,go}`
- Action: Run correction workflow

### 3. Test Runner with Logging (Manual)

**Purpose**: Run tests with automatic log file creation

**Trigger**: Manual button click or keyboard shortcut

**Actions**:

1. Detect project type and test command
2. Create `logs/` directory if needed
3. Run tests with output to `logs/test-results-[timestamp].log`
4. Parse results and show summary
5. Open log file if failures detected

**Benefits**:

- One-click test execution
- Automatic log management
- Easy failure analysis

**Setup**: Create manual hook in Kiro Hook UI with:

- Trigger: Manual button
- Label: "Run Tests (with logging)"
- Action: Execute test workflow

### 4. Project Setup Hook (Manual)

**Purpose**: Initialize new project with proper structure

**Trigger**: Manual button click

**Actions**:

1. Create `logs/` directory
2. Add `logs/` to `.gitignore`
3. Create `.kiro/specs/<project-name>/context/` directory
4. Scan for existing AI files and offer to migrate
5. Create basic project documentation template

**Benefits**:

- Consistent project structure
- Quick setup
- No forgotten steps

**Setup**: Create manual hook in Kiro Hook UI with:

- Trigger: Manual button
- Label: "Setup Project Structure"
- Scope: Current project directory

### 5. Build with Logging (Manual)

**Purpose**: Run build commands with automatic logging

**Trigger**: Manual button click

**Actions**:

1. Detect build command (npm build, cargo build, etc.)
2. Run build with output to `logs/build.log`
3. Check for errors
4. Show summary and open log if errors found

**Benefits**:

- Clean terminal
- Searchable build output
- Easy error diagnosis

**Setup**: Create manual hook in Kiro Hook UI with:

- Trigger: Manual button
- Label: "Build (with logging)"
- Action: Execute build workflow

### 6. Lint and Fix Hook (Manual)

**Purpose**: Run linter with automatic fixes and logging

**Trigger**: Manual button click or on save

**Actions**:

1. Detect linter (eslint, pylint, etc.)
2. Run linter with auto-fix
3. Log results to `logs/lint-results.log`
4. Update style guide if new patterns found
5. Show summary

**Benefits**:

- Automatic code cleanup
- Style guide improvements
- Consistent formatting

**Setup**: Create hook in Kiro Hook UI with:

- Trigger: Manual button or on save
- Label: "Lint & Fix"
- Path pattern: Source files only

## How to Create These Hooks

1. Open Command Palette (`Ctrl+Shift+P` or `Cmd+Shift+P`)
2. Search for "Open Kiro Hook UI"
3. Click "Create New Hook"
4. Configure trigger, actions, and scope
5. Save and test

Alternatively, use the "Agent Hooks" section in the Kiro Explorer view.

## Hook Priority

**High Priority** (Create first):

1. AI File Migration Hook - Saves the most manual work
2. Test Runner with Logging - Used frequently

**Medium Priority**:
3. Boilerplate Auto-Correction Hook - Improves over time
4. Build with Logging - Useful for debugging

**Low Priority**:
5. Project Setup Hook - One-time use per project
6. Lint and Fix Hook - Nice to have

## Hook Best Practices

- **Automatic hooks**: Use for repetitive, event-driven tasks
- **Manual hooks**: Use for on-demand operations
- **Scope carefully**: Don't trigger hooks on irrelevant files
- **Test thoroughly**: Ensure hooks don't interfere with workflow
- **Document actions**: Clear labels and descriptions
- **Handle errors**: Hooks should fail gracefully

## Customization

Each hook can be customized per project by:

- Adjusting path patterns
- Modifying trigger conditions
- Adding project-specific actions
- Changing notification preferences

See Kiro documentation for detailed hook configuration options.
