# OpenCode → RiceCoder Migration — Requirements Specification

---

## ⚠️ CORE PRINCIPLES (NON-NEGOTIABLE)

### Principle 1: ADD NOT SUBTRACT

**We ALWAYS add features, NEVER remove them.**

- If OpenCode has a feature → RiceCoder MUST have it
- If Helix has a better pattern → RiceCoder MUST incorporate it
- If RiceCoder has something unique → KEEP IT and add OpenCode/Helix features
- **Result**: RiceCoder = OpenCode features + Helix patterns + RiceCoder innovations

### Principle 2: SOURCE OF TRUTH

**Every feature must be traced to its source:**

| Source | What We Take |
|--------|--------------|
| **OpenCode** | ALL tool parameters, ALL behaviors, ALL output formats |
| **Helix** | Architecture patterns, LSP patterns, TUI patterns, performance optimizations |
| **RiceCoder** | Existing superior implementations (keep and enhance) |

### Principle 3: VERIFICATION REQUIREMENTS

**A task is NOT complete unless:**

1. OpenCode source code was READ (not skimmed)
2. Helix source code was READ (if applicable)
3. RiceCoder implementation was COMPARED line-by-line
4. ALL missing features were DOCUMENTED in spec files
5. ALL missing features were IMPLEMENTED
6. Cargo check/test PASSES

### Principle 4: DOCUMENTATION FIRST

**Before marking ANY task complete:**

1. Update `requirements.md` with detailed feature requirements
2. Update `design.md` with architecture decisions
3. Update `tasks.md` with implementation checklist and findings
4. Document what OpenCode has, what Helix has, what RiceCoder has, what's MISSING

### Principle 5: FAITHFUL TRANSLATION (NON-NEGOTIABLE)

**Every migration task MUST follow these steps IN ORDER:**

1. **Read OpenCode Source** - Read the ENTIRE source file, document every function, parameter, error case
2. **Read Helix Reference** (if applicable) - Note patterns that are BETTER or we should ALSO support
3. **Read RiceCoder Target** - Read the ENTIRE target implementation
4. **Compare Line-by-Line** - Function-by-function, parameter-by-parameter, error-by-error
5. **Document ALL Gaps as Subtasks** - Missing features, missing parameters, missing errors = NEW SUBTASKS
6. **Implement Gap Subtasks** - Each gap is a subtask that must be completed
7. **Verify Translation** - Test, compare output format, verify all parameters work

**A task is NOT complete until:**
- ALL gap subtasks are identified AND implemented
- Output format matches source (or documented transformation exists)
- ALL parameters from source exist in target
- ALL error cases are handled

**Grain Reference:** `.ai/control-sack/grains/faithful-translation-steering.md`

---

## Introduction

This specification defines the complete migration of OpenCode functionality to RiceCoder. The goal is **feature parity or better** - every OpenCode capability must exist in RiceCoder, either as an equivalent implementation or a superior alternative.

### System Purpose and Boundaries

**Purpose**: Migrate all OpenCode features to RiceCoder, ensuring the Rust implementation matches or exceeds the TypeScript original in functionality, performance, and reliability.

**Primary Audience**: RiceCoder developers and users who expect full AI coding assistant capabilities.

**Boundaries**: This migration:
- DOES include all OpenCode source files in `packages/opencode/src/`
- DOES NOT include OpenCode's web UI (`packages/tui/`) - RiceCoder uses ratatui
- DOES NOT include OpenCode's build/test infrastructure - RiceCoder has its own
- DOES leverage existing RiceCoder crates where they meet or exceed OpenCode

### High-Level Responsibility Model

**Migration Responsibilities**:
- Analyze each OpenCode file for feature completeness
- Compare against existing RiceCoder implementation
- Implement missing features or improve existing ones
- Ensure TUI components use Helix patterns with ratatui

**Quality Responsibilities**:
- All migrated features must have unit tests
- Performance must match or exceed OpenCode
- Error handling must be comprehensive
- Documentation must be complete

---

## Glossary

- **OpenCode**: The TypeScript AI coding assistant in `projects/opencode/`
- **RiceCoder**: The Rust AI coding assistant in `projects/ricecoder/`
- **Feature_Parity**: RiceCoder has equivalent or better functionality than OpenCode
- **Migration_Task**: A task to analyze, compare, and implement/verify a feature
- **Helix_Pattern**: UI patterns from Helix IDE (`projects/helix/`) for TUI components
- **Tool**: An AI-callable function (bash, edit, read, grep, etc.)
- **Session**: A conversation context with history, messages, and state
- **Provider**: An LLM backend (Anthropic, OpenAI, Google, etc.)
- **ACP**: Agent Context Protocol - stdio/JSON-RPC for IDE integration
- **MCP**: Model Context Protocol - tool/resource protocol for AI assistants
- **PTY**: Pseudo-terminal for shell interaction

---

## Requirements

### Requirement 1: Tool Feature Parity

**User Story**: As a RiceCoder user, I want all OpenCode tools available so that I can perform any operation the TypeScript version supports.

**Acceptance Criteria**:

1. THE RiceCoder SHALL implement a bash tool with timeout, working directory, and environment support
2. THE RiceCoder SHALL implement an edit tool with oldString/newString replacement and replaceAll option
3. THE RiceCoder SHALL implement a read tool with offset/limit and line number formatting
4. THE RiceCoder SHALL implement a write tool with file creation and overwrite capability
5. THE RiceCoder SHALL implement a grep tool with regex, include patterns, and path filtering
6. THE RiceCoder SHALL implement a glob tool with pattern matching and path filtering
7. THE RiceCoder SHALL implement an ls tool with directory listing and ignore patterns
8. THE RiceCoder SHALL implement a patch tool with unified diff application
9. THE RiceCoder SHALL implement a multiedit tool for multiple simultaneous edits
10. THE RiceCoder SHALL implement a batch tool for parallel tool execution
11. THE RiceCoder SHALL implement LSP tools (hover, diagnostics, goto, references, symbols, rename, code actions)
12. THE RiceCoder SHALL implement a webfetch tool with URL fetching and content extraction
13. THE RiceCoder SHALL implement a websearch tool with search provider integration
14. THE RiceCoder SHALL implement a codesearch tool for semantic code search
15. THE RiceCoder SHALL implement a todo tool for task management within sessions
16. THE RiceCoder SHALL implement a task tool for background agent execution
17. THE RiceCoder SHALL implement a skill tool for custom skill registration and execution

---

### Requirement 2: Session Management Feature Parity

**User Story**: As a RiceCoder user, I want complete session management so that my conversations persist, can be resumed, and support all message types.

**Acceptance Criteria**:

1. THE RiceCoder SHALL create, read, update, and delete sessions with unique identifiers
2. THE RiceCoder SHALL support message parts: text, tool_call, tool_result, file, image, reasoning, snapshot, patch, error
3. THE RiceCoder SHALL process LLM responses with streaming support for all providers
4. THE RiceCoder SHALL build prompts with agent switching and tool filtering
5. THE RiceCoder SHALL maintain system prompts per provider with customization support
6. THE RiceCoder SHALL detect token overflow and compact messages by pruning old tool outputs
7. THE RiceCoder SHALL summarize sessions with diff computation and title generation
8. THE RiceCoder SHALL track session status (idle, busy, retry) with state transitions
9. THE RiceCoder SHALL implement retry logic with exponential backoff and rate limit handling
10. THE RiceCoder SHALL support undo/revert operations with snapshot management
11. THE RiceCoder SHALL manage todo items per session with persistence

---

### Requirement 3: Provider Feature Parity

**User Story**: As a RiceCoder user, I want all LLM providers supported so that I can use any AI backend.

**Acceptance Criteria**:

1. THE RiceCoder SHALL support Anthropic Claude models with streaming
2. THE RiceCoder SHALL support OpenAI GPT models with streaming
3. THE RiceCoder SHALL support Google Gemini models with streaming
4. THE RiceCoder SHALL support Azure OpenAI with endpoint configuration
5. THE RiceCoder SHALL support Ollama for local models
6. THE RiceCoder SHALL support custom OpenAI-compatible endpoints
7. THE RiceCoder SHALL authenticate with API keys from environment or config
8. THE RiceCoder SHALL implement rate limiting with backoff strategies
9. THE RiceCoder SHALL cache responses where appropriate
10. THE RiceCoder SHALL count tokens accurately per provider

---

### Requirement 4: Infrastructure Feature Parity

**User Story**: As a RiceCoder user, I want complete infrastructure support so that file operations, shell execution, and storage work reliably.

**Acceptance Criteria**:

1. THE RiceCoder SHALL implement file ignore patterns compatible with .gitignore
2. THE RiceCoder SHALL integrate ripgrep for fast file search
3. THE RiceCoder SHALL watch files for changes with debouncing
4. THE RiceCoder SHALL execute shell commands with PTY support for interactive programs
5. THE RiceCoder SHALL manage snapshots for undo/redo operations
6. THE RiceCoder SHALL persist data with pluggable storage backends
7. THE RiceCoder SHALL share conversations with URL generation
8. THE RiceCoder SHALL support custom skills with registration and execution

---

### Requirement 5: Protocol Feature Parity

**User Story**: As a RiceCoder user, I want IDE integration protocols so that I can use RiceCoder from Zed, VS Code, or other editors.

**Acceptance Criteria**:

1. THE RiceCoder SHALL implement ACP (Agent Context Protocol) for IDE integration
2. THE RiceCoder SHALL communicate via stdio with JSON-RPC messages
3. THE RiceCoder SHALL handle ACP session lifecycle (create, message, cancel)
4. THE RiceCoder SHALL support MCP (Model Context Protocol) for tool exposure
5. THE RiceCoder SHALL register and execute MCP tools dynamically

---

### Requirement 6: Utility Feature Parity

**User Story**: As a RiceCoder developer, I want common utilities available so that the codebase remains DRY and consistent.

**Acceptance Criteria**:

1. THE RiceCoder SHALL provide structured logging with levels, tags, and file output
2. THE RiceCoder SHALL parse, match, and format keybindings
3. THE RiceCoder SHALL normalize paths and detect overlaps
4. THE RiceCoder SHALL estimate tokens with provider-specific accuracy
5. THE RiceCoder SHALL format durations, times, and numbers for display
6. THE RiceCoder SHALL manage async queues with concurrency limits
7. THE RiceCoder SHALL provide archive extraction (ZIP) support
8. THE RiceCoder SHALL support wildcard pattern matching

---

### Requirement 7: TUI Feature Parity (RATATUI-FIRST)

**User Story**: As a RiceCoder user, I want a full-featured terminal UI built on ratatui so that I can interact efficiently with maximum framework utilization.

**Acceptance Criteria**:

1. THE RiceCoder TUI SHALL use ratatui as the PRIMARY framework (not just inspired by)
2. THE RiceCoder TUI SHALL maximize use of ratatui built-in widgets (Paragraph, List, Table, Tabs, Block, Gauge)
3. THE RiceCoder TUI SHALL use ratatui ecosystem crates where available:
   - `ratatui-textarea` for multi-line input with vim mode
   - `tui-tree-widget` for tree views and collapsible sections
   - `tui-scrollview` for scrollable content
   - `ratatui-image` for inline images
4. THE RiceCoder TUI SHALL NOT reimplement functionality that ratatui provides
5. THE RiceCoder TUI SHALL display chat messages with syntax highlighting (via syntect)
6. THE RiceCoder TUI SHALL provide an input area using `ratatui-textarea` with vim-mode
7. THE RiceCoder TUI SHALL show tool outputs with collapsible sections using `tui-tree-widget`
8. THE RiceCoder TUI SHALL display a status bar with session info using ratatui `Paragraph`
9. THE RiceCoder TUI SHALL support diff viewing with side-by-side or unified modes
10. THE RiceCoder TUI SHALL provide help dialogs using ratatui `Paragraph` + `Block`
11. THE RiceCoder TUI SHALL support file picking with fuzzy search
12. THE RiceCoder TUI SHALL display images inline using `ratatui-image`
13. THE RiceCoder TUI SHALL handle accessibility with focus management

**Research Requirement**:
- BEFORE any TUI implementation, use Context7 to research ratatui documentation
- BEFORE any TUI implementation, use librarian agent to find ratatui ecosystem crates
- Helix patterns are SECONDARY reference; ratatui docs are PRIMARY

---

### Requirement 8: SOLID Principles Compliance

**User Story**: As a RiceCoder maintainer, I want code that follows SOLID principles so that the codebase is maintainable, extensible, and testable.

**Acceptance Criteria**:

1. **SRP (Single Responsibility)**: THE RiceCoder crates SHALL have one responsibility each
   - Files >500 lines SHALL be refactored using god-object-refactoring patterns
   - Each struct/trait SHALL have a single reason to change

2. **OCP (Open/Closed)**: THE RiceCoder SHALL use registry/trait patterns for extensibility
   - New tools SHALL be addable without modifying existing code
   - New providers SHALL be addable without modifying existing code

3. **LSP (Liskov Substitution)**: THE RiceCoder trait implementations SHALL be substitutable
   - Subtypes SHALL fulfill all contracts of their base traits
   - No trait implementation SHALL weaken preconditions or strengthen postconditions

4. **ISP (Interface Segregation)**: THE RiceCoder traits SHALL be small and focused
   - Traits with >7 methods SHALL be split
   - Mixed concerns SHALL be separated into distinct traits

5. **DIP (Dependency Inversion)**: THE RiceCoder SHALL depend on abstractions
   - High-level modules SHALL NOT depend on low-level modules
   - Both SHALL depend on traits (abstractions)

**Grains Reference**: `.ai/control-sack/grains/architecture-*.md`

---

### Requirement 9: DDD Architecture Compliance

**User Story**: As a RiceCoder architect, I want domain-driven design so that business logic is isolated and the codebase reflects the problem domain.

**Acceptance Criteria**:

1. **Rich Domain Models**: THE RiceCoder domain types SHALL contain behavior, not just data
   - Entities SHALL have methods, not just fields
   - Value objects SHALL be immutable and validated at construction

2. **Layer Separation**: THE RiceCoder SHALL maintain clear DDD layers:
   - Domain layer: Business logic, entities, value objects
   - Application layer: Use cases, orchestration
   - Infrastructure layer: External concerns (DB, HTTP, file system)

3. **No Anemic Models**: THE RiceCoder domain types SHALL NOT be data-only structs
   - Use `architecture-domain-model-enrichment.md` patterns

4. **No Global State**: THE RiceCoder SHALL use DI instead of static mutable state
   - Use `architecture-global-state-elimination.md` patterns

**Grains Reference**: `.ai/control-sack/grains/architecture-domain-model-enrichment.md`
**Learning Reference**: `learning/best-practices/architecture/ddd-tactical-patterns.md`

---

### Requirement 10: Branding Compliance

**User Story**: As a RiceCoder maintainer, I want consistent RiceCoder branding in all source code so that the codebase reflects our product identity.

**Acceptance Criteria**:

1. **No External Tool Names**: THE RiceCoder source code SHALL NOT contain "OpenCode", "Aider", or other external tool names in:
   - Code comments
   - Variable/function names
   - Error messages
   - Log messages
   - Test names

2. **Exception - Integration Code**: External tool names ARE allowed in:
   - Plugin installers for external tools (e.g., `install opencode`)
   - External service URLs (e.g., `opencode.ai/zen/v1`)
   - External benchmark references (e.g., "Aider polyglot test suite")

3. **Branding Vocabulary**:
   - Use "standard format" instead of "OpenCode format"
   - Use "default limit" instead of "matching OpenCode"
   - Use feature descriptions, not source attributions

**Grains Reference**: `.ai/control-sack/grains/branding-code-standards.md`

---

### Requirement 11: Architectural Compliance Check (ARCH CHECK)

**User Story**: As a RiceCoder architect, I want every task to verify correct crate/domain placement so that the codebase maintains clean architecture.

**Acceptance Criteria**:

1. **EVERY task (new or existing)** SHALL include an ARCH CHECK section verifying:
   - Correct DDD layer placement (Domain/Application/Infrastructure)
   - Correct crate placement per RiceCoder crate responsibilities
   - No logic in wrong layer (e.g., tool logic in MCP protocol crate)

2. **Crate Responsibility Matrix** (MANDATORY verification):
   | Crate | Responsibility | Should Contain | Should NOT Contain |
   |-------|---------------|----------------|-------------------|
   | `ricecoder-tools` | Tool logic & execution | Tool implementations, input/output types | Protocol handling, transport |
   | `ricecoder-mcp` | MCP protocol ONLY | JSON-RPC, transport, stdio | Tool logic, business rules |
   | `ricecoder-files` | File I/O infrastructure | Read/write/watch operations | Tool definitions |
   | `ricecoder-execution` | Command execution | Bash, PTY, shell abstraction | Tool implementations |
   | `ricecoder-sessions` | Session domain | Session entities, history | File I/O, HTTP clients |
   | `ricecoder-providers` | LLM provider infra | API clients, streaming | Session logic |
   | `ricegrep` | Search domain | Search algorithms, indexing | MCP protocol |

3. **Pre-implementation Check**: BEFORE implementing, verify target crate is correct
4. **Post-implementation Check**: AFTER implementing, verify no violations introduced
5. **Violation Detection**: If code is in wrong crate, create refactor task immediately
6. **Refactor Tracking**: All violations SHALL be tracked in tasks.md "Architectural Refactors" section

**Grains Reference**: 
- `.ai/control-sack/grains/architecture-steering.md`
- `.ai/control-sack/grains/rust-module-organization.md`

---

### Requirement 12: Execution Methodology

**User Story**: As a spec executor, I want clear methodology so that tasks are completed efficiently with maximum parallelization.

**Acceptance Criteria**:

1. **ARCH CHECK on Every Task**: THE execution SHALL verify crate/domain placement BEFORE and AFTER implementation
   - Use `explore` agent for codebase research
   - Use `librarian` agent for external documentation lookup
   - Use `oracle` agent for architecture decisions
   - Use `frontend-ui-ux-engineer` for visual/UI work

2. **Maximum Parallelization**: THE execution SHALL parallelize independent tasks
   - Use `background_task` for concurrent agent work
   - Fire multiple agents simultaneously when tasks are independent
   - Never wait sequentially when parallel execution is possible

3. **Research-First**: THE execution SHALL research before implementing
   - Use Context7 for library documentation
   - Use grep.app for code examples
   - Use librarian for official docs

4. **Kiro Prompts MCP**: THE execution SHALL use Kiro prompts for spec refinement
   - `mymcp-04-kiro-prompts_get_system_instruction` for workflow patterns
   - `mymcp-04-kiro-prompts_search_instructions` for specific guidance

5. **Grains Loading**: THE execution SHALL load applicable grains before each task

6. **Maximum Delegation**: THE execution SHALL delegate to expert agents at all times
   - Use `explore` agent for codebase research
   - Use `librarian` agent for external documentation lookup
   - Use `oracle` agent for architecture decisions
   - Use `frontend-ui-ux-engineer` for visual/UI work

7. **Maximum Parallelization**: THE execution SHALL parallelize independent tasks
   - Use `background_task` for concurrent agent work
   - Fire multiple agents simultaneously when tasks are independent
   - Never wait sequentially when parallel execution is possible

**Tools Reference**: Background agents, Context7, grep.app, Kiro prompts MCP

---

## Non-Functional Requirements

### Performance

1. THE RiceCoder SHALL complete tool operations within 2x of OpenCode performance
2. THE RiceCoder SHALL start up within 500ms on standard hardware
3. THE RiceCoder SHALL handle sessions with 1000+ messages without degradation

### Reliability

1. THE RiceCoder SHALL recover from network failures with retry logic
2. THE RiceCoder SHALL persist session state to prevent data loss
3. THE RiceCoder SHALL validate all inputs to prevent crashes

### Maintainability

1. THE RiceCoder SHALL follow DDD principles with clear layer separation
2. THE RiceCoder SHALL have >80% test coverage for migrated features
3. THE RiceCoder SHALL document all public APIs
