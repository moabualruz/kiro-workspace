# M6-1: Complete CLI Commands — Design Document

## Overview

The Complete CLI Commands feature provides developers with comprehensive command discovery, help information, error messaging, and shell completion support. This design ensures the CLI is self-documenting, user-friendly, and efficient to use.

The feature consists of four integrated components:

1. **Command Registry**: Central repository of all available commands with metadata
2. **Help System**: Generates and displays help information dynamically
3. **Error Handler**: Produces clear, actionable error messages
4. **Shell Completion**: Provides intelligent command and argument completion

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    CLI Entry Point                          │
└────────────────────┬────────────────────────────────────────┘
                     │
        ┌────────────┼────────────┐
        │            │            │
        ▼            ▼            ▼
   ┌─────────┐  ┌─────────┐  ┌──────────────┐
   │ Command │  │  Help   │  │ Completion  │
   │ Parser  │  │ System  │  │ Generator   │
   └────┬────┘  └────┬────┘  └──────┬───────┘
        │            │              │
        └────────────┼──────────────┘
                     │
        ┌────────────▼────────────┐
        │  Command Registry       │
        │  (Metadata Store)       │
        └────────────┬────────────┘
                     │
        ┌────────────▼────────────┐
        │  Error Handler          │
        └─────────────────────────┘
```

### Component Interactions

1. **CLI Entry Point** receives user input
2. **Command Parser** validates input against Command Registry
3. **Help System** queries Command Registry for documentation
4. **Completion Generator** queries Command Registry for available options
5. **Error Handler** formats errors with context from Command Registry

## Components and Interfaces

### 1. Command Registry

**Purpose**: Central repository storing metadata about all available commands

**Responsibilities**:

- Store command definitions (name, category, description, options)
- Provide lookup methods for commands and options
- Validate command structure
- Support dynamic command registration

**Interface**:

```rust
pub struct CommandRegistry {
    commands: HashMap<String, CommandMetadata>,
}

pub struct CommandMetadata {
    pub name: String,
    pub category: String,
    pub description: String,
    pub long_description: Option<String>,
    pub usage: String,
    pub examples: Vec<String>,
    pub options: Vec<OptionMetadata>,
    pub subcommands: Vec<CommandMetadata>,
}

pub struct OptionMetadata {
    pub short: Option<char>,
    pub long: String,
    pub description: String,
    pub required: bool,
    pub value_type: OptionValueType,
    pub default_value: Option<String>,
}

pub enum OptionValueType {
    Flag,
    String,
    Integer,
    Path,
    Choice(Vec<String>),
}

impl CommandRegistry {
    pub fn register(&mut self, metadata: CommandMetadata) -> Result<()>;
    pub fn get(&self, name: &str) -> Option<&CommandMetadata>;
    pub fn list_all(&self) -> Vec<&CommandMetadata>;
    pub fn list_by_category(&self, category: &str) -> Vec<&CommandMetadata>;
    pub fn find_option(&self, command: &str, option: &str) -> Option<&OptionMetadata>;
}
```

### 2. Help System

**Purpose**: Generate and display comprehensive help information

**Responsibilities**:

- Format help text for commands
- Display usage syntax
- List available options with descriptions
- Show practical examples
- Distinguish required vs optional options

**Interface**:

```rust
pub struct HelpFormatter {
    registry: Arc<CommandRegistry>,
}

pub struct HelpOutput {
    pub command_name: String,
    pub description: String,
    pub usage: String,
    pub options: Vec<OptionHelp>,
    pub examples: Vec<String>,
}

pub struct OptionHelp {
    pub short: Option<String>,
    pub long: String,
    pub description: String,
    pub required: bool,
    pub value_type: String,
    pub default: Option<String>,
}

impl HelpFormatter {
    pub fn format_command_help(&self, command: &str) -> Result<HelpOutput>;
    pub fn format_command_list(&self) -> String;
    pub fn format_category_help(&self, category: &str) -> String;
    pub fn display_help(&self, output: &HelpOutput);
}
```

### 3. Error Handler

**Purpose**: Produce clear, actionable error messages

**Responsibilities**:

- Identify error type (invalid argument, missing required option, etc.)
- Provide specific error message
- Suggest correct usage
- Reference help command
- List missing required options

**Interface**:

```rust
pub enum CliError {
    InvalidArgument { arg: String, reason: String },
    MissingRequired { options: Vec<String> },
    UnknownCommand { command: String },
    InvalidOptionValue { option: String, value: String, expected: String },
    MissingValue { option: String },
}

pub struct ErrorFormatter {
    registry: Arc<CommandRegistry>,
}

pub struct ErrorOutput {
    pub error_type: String,
    pub message: String,
    pub suggestion: String,
    pub help_reference: String,
    pub missing_options: Option<Vec<String>>,
}

impl ErrorFormatter {
    pub fn format_error(&self, error: CliError, command: Option<&str>) -> ErrorOutput;
    pub fn display_error(&self, output: &ErrorOutput);
}
```

### 4. Shell Completion Generator

**Purpose**: Generate shell completion scripts and handle completion requests

**Responsibilities**:

- Generate bash completion script
- Generate zsh completion script
- Generate fish completion script
- Handle completion requests from shell
- Complete command names
- Complete option names and values

**Interface**:

```rust
pub struct CompletionGenerator {
    registry: Arc<CommandRegistry>,
}

pub enum Shell {
    Bash,
    Zsh,
    Fish,
}

pub struct CompletionRequest {
    pub shell: Shell,
    pub current_word: String,
    pub previous_words: Vec<String>,
}

pub struct CompletionResponse {
    pub completions: Vec<String>,
    pub descriptions: HashMap<String, String>,
}

impl CompletionGenerator {
    pub fn generate_script(&self, shell: Shell) -> String;
    pub fn handle_completion(&self, request: CompletionRequest) -> CompletionResponse;
    pub fn get_installation_instructions(&self, shell: Shell) -> String;
}
```

## Data Models

### Command Metadata Structure

```rust
pub struct CommandDefinition {
    pub name: String,
    pub category: CommandCategory,
    pub description: String,
    pub long_description: Option<String>,
    pub usage_pattern: String,
    pub examples: Vec<Example>,
    pub options: Vec<Option>,
    pub subcommands: Vec<CommandDefinition>,
    pub version_added: String,
    pub deprecated: Option<DeprecationInfo>,
}

pub enum CommandCategory {
    Build,
    Test,
    Generate,
    Validate,
    Deploy,
    Utility,
}

pub struct Example {
    pub description: String,
    pub command: String,
    pub expected_output: Option<String>,
}

pub struct Option {
    pub short_flag: Option<char>,
    pub long_flag: String,
    pub description: String,
    pub required: bool,
    pub value_type: ValueType,
    pub default_value: Option<String>,
    pub allowed_values: Option<Vec<String>>,
    pub environment_variable: Option<String>,
}

pub enum ValueType {
    Boolean,
    String,
    Integer,
    Path,
    Enum(Vec<String>),
    List(Box<ValueType>),
}

pub struct DeprecationInfo {
    pub version: String,
    pub replacement: Option<String>,
    pub reason: String,
}
```

### Help Output Structure

```rust
pub struct FormattedHelp {
    pub header: String,
    pub description: String,
    pub usage_section: UsageSection,
    pub options_section: OptionsSection,
    pub examples_section: ExamplesSection,
    pub see_also: Option<Vec<String>>,
}

pub struct UsageSection {
    pub syntax: String,
    pub explanation: String,
}

pub struct OptionsSection {
    pub required_options: Vec<FormattedOption>,
    pub optional_options: Vec<FormattedOption>,
}

pub struct FormattedOption {
    pub flags: String,
    pub description: String,
    pub value_type: String,
    pub default: Option<String>,
}

pub struct ExamplesSection {
    pub examples: Vec<FormattedExample>,
}

pub struct FormattedExample {
    pub description: String,
    pub command: String,
    pub output: Option<String>,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Command List Completeness

*For any* set of registered commands, when the CLI is invoked without arguments or with `--help`, the displayed command list SHALL include all registered commands with their names, categories, and descriptions.

**Validates: Requirements F6-1-1.1, F6-1-1.2**

### Property 2: Help Information Completeness

*For any* command with options and examples, when help is requested with `--help` or `-h`, the displayed help output SHALL include the command description, usage syntax, all available options, and at least one example.

**Validates: Requirements F6-1-2.1, F6-1-2.3**

### Property 3: Required vs Optional Option Distinction

*For any* command with mixed required and optional options, when help is displayed, required options SHALL be visually or textually distinguished from optional options.

**Validates: Requirements F6-1-2.2**

### Property 4: Error Message Completeness

*For any* CLI error (invalid arguments, missing required options, unknown command), the error message SHALL include both a specific problem identification and a suggestion for correct usage, plus a reference to the help command.

**Validates: Requirements F6-1-3.1, F6-1-3.2**

### Property 5: Missing Required Options Reporting

*For any* command invocation missing one or more required options, the error message SHALL explicitly list which required options are missing.

**Validates: Requirements F6-1-3.3**

### Property 6: Shell Completion Command Names

*For any* shell (bash, zsh, fish) and any set of registered commands, when a completion request is made, the completion response SHALL include all matching command names.

**Validates: Requirements F6-1-4.1**

### Property 7: Shell Completion Options

*For any* shell and any command with options, when a completion request is made for options, the completion response SHALL include all available option names and their valid values when applicable.

**Validates: Requirements F6-1-4.2**

### Property 8: Completion Script Validity

*For any* shell (bash, zsh, fish), the generated completion script SHALL be syntactically valid and executable in that shell without errors.

**Validates: Requirements F6-1-4.1, F6-1-4.2**

### Property 9: Installation Instructions Presence

*For any* shell (bash, zsh, fish), the installation process SHALL provide clear, shell-specific instructions for enabling command completion.

**Validates: Requirements F6-1-4.3**

## Error Handling

### Error Categories

1. **Parsing Errors**
   - Unknown command
   - Invalid option format
   - Duplicate options

2. **Validation Errors**
   - Missing required options
   - Invalid option values
   - Type mismatches

3. **Execution Errors**
   - Command execution failure
   - File not found
   - Permission denied

### Error Recovery

- Suggest similar commands (fuzzy matching)
- Provide correct usage syntax
- List available options
- Reference help command
- Suggest environment variables if applicable

## Testing Strategy

### Unit Testing

**Command Registry Tests**:

- Register and retrieve commands
- List commands by category
- Find options within commands
- Handle duplicate registrations
- Validate command metadata structure

**Help Formatter Tests**:

- Format command help correctly
- Display required vs optional options
- Include examples in output
- Handle missing descriptions gracefully
- Format usage syntax correctly

**Error Formatter Tests**:

- Format different error types
- Include suggestions for each error
- Reference help command in all errors
- List missing required options
- Identify specific problem in error message

**Completion Generator Tests**:

- Generate valid bash completion script
- Generate valid zsh completion script
- Generate valid fish completion script
- Handle completion requests correctly
- Provide installation instructions

### Property-Based Testing

The following properties MUST be implemented as property-based tests using a PBT framework (e.g., proptest for Rust):

**Property 1: Command List Completeness**

- **Feature: complete-cli-commands, Property 1: Command List Completeness**
- Generate random command sets, invoke CLI, verify all commands appear in output
- **Validates: Requirements F6-1-1.1, F6-1-1.2**

**Property 2: Help Information Completeness**

- **Feature: complete-cli-commands, Property 2: Help Information Completeness**
- Generate random commands with options and examples, request help, verify all sections present
- **Validates: Requirements F6-1-2.1, F6-1-2.3**

**Property 3: Required vs Optional Option Distinction**

- **Feature: complete-cli-commands, Property 3: Required vs Optional Option Distinction**
- Generate commands with mixed required/optional options, verify distinction in help output
- **Validates: Requirements F6-1-2.2**

**Property 4: Error Message Completeness**

- **Feature: complete-cli-commands, Property 4: Error Message Completeness**
- Trigger various CLI errors, verify each includes problem, suggestion, and help reference
- **Validates: Requirements F6-1-3.1, F6-1-3.2**

**Property 5: Missing Required Options Reporting**

- **Feature: complete-cli-commands, Property 5: Missing Required Options Reporting**
- Omit required options, verify error lists missing options
- **Validates: Requirements F6-1-3.3**

**Property 6: Shell Completion Command Names**

- **Feature: complete-cli-commands, Property 6: Shell Completion Command Names**
- Generate completion requests for each shell, verify command names in response
- **Validates: Requirements F6-1-4.1**

**Property 7: Shell Completion Options**

- **Feature: complete-cli-commands, Property 7: Shell Completion Options**
- Generate completion requests for options, verify option names and values in response
- **Validates: Requirements F6-1-4.2**

**Property 8: Completion Script Validity**

- **Feature: complete-cli-commands, Property 8: Completion Script Validity**
- Generate completion scripts for each shell, verify syntactic validity
- **Validates: Requirements F6-1-4.1, F6-1-4.2**

**Property 9: Installation Instructions Presence**

- **Feature: complete-cli-commands, Property 9: Installation Instructions Presence**
- Verify installation process includes shell-specific completion instructions
- **Validates: Requirements F6-1-4.3**

**Minimum iterations**: 100 per property-based test

### Integration Testing

- Test help display for all commands in the registry
- Test error messages for various failure scenarios (invalid args, missing options, unknown commands)
- Test shell completion in actual bash, zsh, and fish shells
- Test command discovery workflow end-to-end
- Test help system with real command metadata

---

**Last Updated**: November 19, 2025
