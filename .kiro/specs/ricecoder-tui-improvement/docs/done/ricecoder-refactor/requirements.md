# Requirements Document

## Introduction

This specification defines the requirements for refactoring the `ricecoder-tui` crate to address Single Responsibility Principle (SRP) violations. The current `ricecoder-tui` crate contains 70+ modules handling 9 unrelated business domains (configuration, sessions, providers, LSP, VCS, commands, themes, help, keybindings), violating clean architecture principles.

The refactoring will separate business logic from UI concerns, creating a clean layered architecture where `ricecoder-tui` contains only pure UI logic, with business logic distributed to appropriate domain-specific crates.

## Glossary

- **SRP**: Single Responsibility Principle - each module/class should have one reason to change
- **TUI**: Terminal User Interface - text-based user interface for command-line applications
- **Crate**: A Rust package/module unit
- **Business Logic**: Application rules and processes independent of UI
- **UI Logic**: Code responsible for rendering and user interaction
- **Layered Architecture**: Software architecture pattern separating concerns into layers (UI, business, data)
- **Domain**: A specific area of business functionality (e.g., configuration management, session handling)

## Requirements

### Requirement 1: Configuration Management Separation
**User Story**: As a RiceCoder maintainer, I want configuration management logic separated from TUI code, so that configuration concerns are isolated and reusable.

#### Acceptance Criteria
1. WHEN the application starts, THE system SHALL load configuration through the ricecoder-config crate.
2. WHILE configuration is being loaded, THE system SHALL validate configuration schema using ricecoder-config.
3. IF configuration loading fails, THEN THE system SHALL report errors through ricecoder-config without TUI involvement.
4. THE ricecoder-tui crate SHALL NOT contain configuration parsing or validation logic.

### Requirement 2: Session Management Separation
**User Story**: As a RiceCoder maintainer, I want session management logic separated from TUI code, so that session state is managed independently of UI rendering.

#### Acceptance Criteria
1. WHEN a user opens a file, THE system SHALL create and manage sessions through the ricecoder-sessions crate.
2. WHILE sessions are active, THE system SHALL persist session state using ricecoder-sessions.
3. IF session operations fail, THEN THE system SHALL handle errors through ricecoder-sessions.
4. THE ricecoder-tui crate SHALL NOT contain session creation, persistence, or state management logic.

### Requirement 3: Provider Management Separation
**User Story**: As a RiceCoder maintainer, I want provider management logic separated from TUI code, so that external integrations are handled in dedicated crates.

#### Acceptance Criteria
1. WHEN providers are registered, THE system SHALL manage provider lifecycle through ricecoder-providers.
2. WHILE providers are active, THE system SHALL coordinate provider operations using ricecoder-providers.
3. IF provider operations fail, THEN THE system SHALL handle errors through ricecoder-providers.
4. THE ricecoder-tui crate SHALL NOT contain provider registration or coordination logic.

### Requirement 4: LSP Integration Separation
**User Story**: As a RiceCoder maintainer, I want LSP integration logic separated from TUI code, so that language server protocol concerns are isolated.

#### Acceptance Criteria
1. WHEN LSP servers are initialized, THE system SHALL manage LSP connections through ricecoder-lsp.
2. WHILE LSP operations are active, THE system SHALL process LSP messages using ricecoder-lsp.
3. IF LSP communication fails, THEN THE system SHALL handle errors through ricecoder-lsp.
4. THE ricecoder-tui crate SHALL NOT contain LSP protocol handling or server management logic.

### Requirement 5: VCS Integration Separation
**User Story**: As a RiceCoder maintainer, I want VCS integration logic separated from TUI code, so that version control operations are handled in dedicated crates.

#### Acceptance Criteria
1. WHEN VCS operations are requested, THE system SHALL execute VCS commands through ricecoder-vcs.
2. WHILE VCS operations are running, THE system SHALL track operation status using ricecoder-vcs.
3. IF VCS operations fail, THEN THE system SHALL handle errors through ricecoder-vcs.
4. THE ricecoder-tui crate SHALL NOT contain VCS command execution or status tracking logic.

### Requirement 6: Command Execution Separation
**User Story**: As a RiceCoder maintainer, I want command execution logic separated from TUI code, so that command processing is independent of UI.

#### Acceptance Criteria
1. WHEN commands are executed, THE system SHALL process commands through ricecoder-commands.
2. WHILE commands are running, THE system SHALL manage command state using ricecoder-commands.
3. IF command execution fails, THEN THE system SHALL handle errors through ricecoder-commands.
4. THE ricecoder-tui crate SHALL NOT contain command parsing, execution, or state management logic.

### Requirement 7: Theme Management Separation
**User Story**: As a RiceCoder maintainer, I want theme management logic separated from TUI code, so that theming concerns are isolated in a dedicated crate.

#### Acceptance Criteria
1. WHEN themes are applied, THE system SHALL manage theme state through the ricecoder-themes crate.
2. WHILE themes are active, THE system SHALL render UI elements using ricecoder-themes.
3. IF theme operations fail, THEN THE system SHALL handle errors through ricecoder-themes.
4. THE ricecoder-tui crate SHALL NOT contain theme definition, application, or rendering logic.

### Requirement 8: Help System Separation
**User Story**: As a RiceCoder maintainer, I want help system logic separated from TUI code, so that help content and navigation are managed independently.

#### Acceptance Criteria
1. WHEN help is requested, THE system SHALL display help content through ricecoder-help.
2. WHILE help is being navigated, THE system SHALL manage help state using ricecoder-help.
3. IF help operations fail, THEN THE system SHALL handle errors through ricecoder-help.
4. THE ricecoder-tui crate SHALL NOT contain help content storage or navigation logic.

### Requirement 9: Keybinding Management Separation
**User Story**: As a RiceCoder maintainer, I want keybinding management logic separated from TUI code, so that input handling is configurable and reusable.

#### Acceptance Criteria
1. WHEN keybindings are configured, THE system SHALL manage keybinding mappings through ricecoder-keybindings.
2. WHILE user input is processed, THE system SHALL translate key events using ricecoder-keybindings.
3. IF keybinding operations fail, THEN THE system SHALL handle errors through ricecoder-keybindings.
4. THE ricecoder-tui crate SHALL NOT contain keybinding definition, mapping, or translation logic.

### Requirement 10: Clean TUI Dependencies
**User Story**: As a RiceCoder maintainer, I want the TUI crate to have minimal dependencies, so that it focuses solely on UI rendering and input handling.

#### Acceptance Criteria
1. THE ricecoder-tui crate SHALL depend only on UI rendering libraries and ricecoder-themes.
2. THE ricecoder-tui crate SHALL NOT depend on business logic crates (config, sessions, providers, lsp, vcs, commands, help, keybindings).
3. THE ricecoder-tui crate SHALL contain only UI-specific modules (widgets, layouts, rendering, input handling).
4. THE ricecoder-tui crate SHALL have fewer than 10 modules after refactoring.

### Requirement 11: Layered Architecture Enforcement
**User Story**: As a RiceCoder maintainer, I want a clear layered architecture, so that dependencies flow from UI to business logic, not vice versa.

#### Acceptance Criteria
1. THE ricecoder-tui crate SHALL depend on business logic crates, not the reverse.
2. BUSINESS logic crates SHALL NOT depend on ricecoder-tui.
3. BUSINESS logic crates SHALL be independent of each other where possible.
4. THE system SHALL maintain clear separation between UI, business, and data layers.