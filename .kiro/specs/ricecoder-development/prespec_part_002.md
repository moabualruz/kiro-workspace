### Feature: F2-Core-Module-Architecture

**Description:**  
Design and implement the core module structure that will serve as the foundation for all ricecoder functionality. This includes error handling, configuration management, and core data types.

**User Value:**  
Provides a solid foundation for all subsequent features. Clear error handling and configuration patterns reduce bugs and make the codebase maintainable.

**Acceptance Criteria:**
- [ ] Core error types defined with proper error propagation
- [ ] Configuration system supports global and project scopes
- [ ] Core data types (Project, Scope, Task, Rule) defined
- [ ] Module re-exports follow Rust best practices
- [ ] All public APIs documented with examples
- [ ] Error handling tested and validated

**Dependencies:**  
F1-Repository-Structure (needs repo setup first)

**Research Step:**
Before implementation, research:
1. Check automation/src/core/ for error handling patterns
2. Review automation/src/infrastructure/storage/ for config patterns
3. Examine automation/src/infrastructure/metadata/ for data model patterns
4. Document findings and adapt for ricecoder's simpler initial scope

**Implementation Approach:**
- Create core/error.rs with custom error types using thiserror crate
- Create core/config.rs for global and project configuration loading
- Create core/models.rs for Project, Scope, Task, Rule types
- Create core/mod.rs with proper re-exports (see rust-module-organization.md)
- Implement configuration precedence: project overrides global
- Add comprehensive inline documentation and examples

**Inline Documentation Requirements:**
- Error types: Document each error variant with example scenarios
- Config system: Explain precedence rules and loading order
- Models: Document each field and its purpose
- Module re-exports: Comment on why each type is exported

**Task Breakdown:**
1. Define error types and error handling strategy
2. Implement configuration system with precedence rules
3. Define core data models (Project, Scope, Task, Rule)
4. Set up module re-exports and public API
5. Write comprehensive documentation and examples
6. Add integration tests for config and error handling

---

### Feature: F3-CLI-Foundation

**Description:**  
Build the basic CLI framework that accepts commands, routes them to handlers, and provides help/completion support. This is the user-facing entry point.

**User Value:**  
Users can interact with ricecoder via terminal commands. Clear command structure and help system reduce learning curve.

**Acceptance Criteria:**
- [ ] CLI accepts commands and routes to appropriate handlers
- [ ] Help system works for all commands
- [ ] Shell completion support (bash/zsh/fish)
- [ ] Error messages are user-friendly and actionable
- [ ] Version command works
- [ ] Quiet and verbose modes supported
- [ ] All commands documented

**Dependencies:**  
F2-Core-Module-Architecture (needs core types)

**Research Step:**
Before implementation, research:
1. Check automation/src/cli/ for command routing patterns
2. Review automation/src/cli/parser.rs for argument parsing
3. Examine automation/src/cli/interactive/ for interactive mode patterns
4. Study automation/src/cli/router.rs for command dispatch
5. Document patterns and adapt for ricecoder

**Implementation Approach:**
- Use clap v4 for argument parsing (derive API)
- Create cli/mod.rs with command routing logic
- Implement basic commands: help, version, init, gen, refactor, review, chat
- Add shell completion generation
- Implement error handling with user-friendly messages
- Support --quiet and --verbose flags globally

**Inline Documentation Requirements:**
- Command handlers: Document what each command does and its parameters
- Router: Explain command dispatch logic
- Error handling: Comment on error message generation
- Completion: Document how completion works

**Task Breakdown:**
1. Set up clap argument parser with command structure
2. Implement command routing and dispatch
3. Create basic command handlers (stubs for now)
4. Add shell completion generation
5. Implement error formatting and user-friendly messages
6. Add version and help commands
7. Test all commands and help output
