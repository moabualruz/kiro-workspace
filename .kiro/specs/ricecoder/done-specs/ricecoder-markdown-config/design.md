# Markdown Configuration - Design

**Status**: DESIGN COMPLETE

**Date**: December 5, 2025

**Parent Spec**: `.kiro/specs/ricecoder-storage/`

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Markdown Configuration provides markdown-based definition of agents, modes, and commands with YAML frontmatter. This enables users to create custom configurations using familiar markdown syntax without writing code. Markdown configuration is implemented as a module within ricecoder-storage, enabling consistent configuration parsing and storage across the system.

**Implementation Location**: `projects/ricecoder/crates/ricecoder-storage/src/markdown_config/`

**Key Benefits**:

- User-friendly markdown format for configuration
- YAML frontmatter for structured metadata
- Automatic discovery and loading
- Hot-reload support for configuration updates
- Comprehensive validation and error reporting

---

## Architecture

The markdown configuration system follows a pipeline architecture:

```
Markdown File Discovery
    ↓
YAML Frontmatter Parsing
    ↓
Content Extraction
    ↓
Schema Validation
    ↓
Configuration Registration
    ↓
Hot-Reload Monitoring
```

**Design Rationale**: This pipeline approach ensures each stage can be tested independently and provides clear error boundaries. Each stage validates its inputs before proceeding, enabling early error detection.

---

## Components and Interfaces

### 1. Markdown Parser

**Purpose**: Parse markdown files and extract YAML frontmatter and content sections.

**Interface**:

```rust
pub struct MarkdownParser;

impl MarkdownParser {
    pub fn parse(&self, content: &str) -> Result<ParsedMarkdown, ParseError>;
}

pub struct ParsedMarkdown {
    pub frontmatter: Option<String>,
    pub content: String,
}
```

**Responsibilities**:

- Parse markdown files using standard markdown parser
- Extract YAML frontmatter delimited by `---`
- Extract remaining content as body
- Validate markdown structure
- Report parsing errors with line numbers

**Design Decision**: Use existing markdown parsing library (e.g., `pulldown-cmark`) rather than implementing custom parser. This ensures compatibility with standard markdown syntax and reduces maintenance burden.

### 2. YAML Parser

**Purpose**: Parse and validate YAML frontmatter metadata.

**Interface**:

```rust
pub struct YamlParser;

impl YamlParser {
    pub fn parse<T: DeserializeOwned>(&self, yaml: &str) -> Result<T, YamlError>;
    pub fn validate_schema(&self, yaml: &str, schema: &Schema) -> Result<(), ValidationError>;
}
```

**Responsibilities**:

- Parse YAML using `serde_yaml`
- Validate against JSON Schema
- Extract required and optional fields
- Report validation errors with field paths
- Handle missing required fields

**Design Decision**: Use JSON Schema for validation to enable external schema definitions and tooling support. This allows users to validate their configurations before loading.

### 3. Configuration Loader

**Purpose**: Discover, load, and register markdown configurations.

**Interface**:

```rust
pub struct ConfigurationLoader {
    parser: MarkdownParser,
    yaml_parser: YamlParser,
    registry: Arc<ConfigRegistry>,
}

impl ConfigurationLoader {
    pub async fn discover(&self, paths: &[PathBuf]) -> Result<Vec<ConfigFile>, LoadError>;
    pub async fn load(&self, file: &ConfigFile) -> Result<Configuration, LoadError>;
    pub async fn register(&self, config: Configuration) -> Result<(), RegistrationError>;
}
```

**Responsibilities**:

- Discover markdown files in configured directories
- Load and parse each configuration file
- Validate configurations against schemas
- Register valid configurations with appropriate subsystems
- Report errors for invalid configurations
- Support hot-reload of configuration changes

**Design Decision**: Use async I/O for file operations to avoid blocking during configuration loading. This is especially important for hot-reload scenarios where the system remains responsive.

### 4. Configuration Registry

**Purpose**: Central registry for all loaded configurations.

**Interface**:

```rust
pub struct ConfigRegistry {
    agents: RwLock<HashMap<String, AgentConfig>>,
    modes: RwLock<HashMap<String, ModeConfig>>,
    commands: RwLock<HashMap<String, CommandConfig>>,
}

impl ConfigRegistry {
    pub fn register_agent(&self, config: AgentConfig) -> Result<(), RegistrationError>;
    pub fn register_mode(&self, config: ModeConfig) -> Result<(), RegistrationError>;
    pub fn register_command(&self, config: CommandConfig) -> Result<(), RegistrationError>;
    pub fn get_agent(&self, name: &str) -> Option<AgentConfig>;
}
```

**Responsibilities**:

- Store registered configurations
- Provide thread-safe access to configurations
- Support configuration updates
- Prevent duplicate registrations
- Enable configuration queries

**Design Decision**: Use `RwLock` for concurrent access patterns where reads are more frequent than writes. This optimizes for the common case of querying configurations.

### 5. File Watcher

**Purpose**: Monitor configuration files for changes and trigger reloads.

**Interface**:

```rust
pub struct FileWatcher {
    loader: Arc<ConfigurationLoader>,
    paths: Vec<PathBuf>,
}

impl FileWatcher {
    pub async fn watch(&self) -> Result<(), WatchError>;
    pub fn on_change(&self, callback: Box<dyn Fn(PathBuf) + Send + Sync>);
}
```

**Responsibilities**:

- Monitor configuration directories for file changes
- Trigger reload on file modifications
- Debounce rapid changes
- Report reload errors
- Support graceful shutdown

**Design Decision**: Use `notify` crate for cross-platform file watching. Debounce changes to avoid excessive reloads during rapid edits.

---

## Data Models

### Agent Configuration

```rust
pub struct AgentConfig {
    pub name: String,
    pub description: Option<String>,
    pub prompt: String,
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub tools: Vec<String>,
}
```

**YAML Schema**:

```yaml
name: string (required)
description: string (optional)
model: string (optional)
temperature: float (optional, 0.0-2.0)
max_tokens: integer (optional, > 0)
tools: array of strings (optional)
```

### Mode Configuration

```rust
pub struct ModeConfig {
    pub name: String,
    pub description: Option<String>,
    pub prompt: String,
    pub keybinding: Option<String>,
    pub enabled: bool,
}
```

**YAML Schema**:

```yaml
name: string (required)
description: string (optional)
keybinding: string (optional)
enabled: boolean (optional, default: true)
```

### Command Configuration

```rust
pub struct CommandConfig {
    pub name: String,
    pub description: Option<String>,
    pub template: String,
    pub parameters: Vec<Parameter>,
    pub keybinding: Option<String>,
}

pub struct Parameter {
    pub name: String,
    pub description: Option<String>,
    pub required: bool,
    pub default: Option<String>,
}
```

**YAML Schema**:

```yaml
name: string (required)
description: string (optional)
parameters: array (optional)
  - name: string (required)
    description: string (optional)
    required: boolean (optional, default: false)
    default: string (optional)
keybinding: string (optional)
```

---

## Configuration Discovery

**Discovery Paths** (in priority order):

1. Project-level: `projects/ricecoder/.agent/`
2. User-level: `~/.ricecoder/agents/`
3. System-level: `/etc/ricecoder/agents/` (Linux/macOS)

**File Patterns**:

- Agents: `*.agent.md`
- Modes: `*.mode.md`
- Commands: `*.command.md`

**Design Rationale**: Priority-based discovery allows project-specific configurations to override user and system defaults. This follows the principle of least surprise and enables per-project customization.

---

## Error Handling

### Error Types

```rust
#[derive(Debug, thiserror::Error)]
pub enum MarkdownConfigError {
    #[error("Failed to parse markdown: {0}")]
    ParseError(String),
    
    #[error("Invalid YAML frontmatter: {0}")]
    YamlError(String),
    
    #[error("Schema validation failed: {0}")]
    ValidationError(String),
    
    #[error("Failed to load configuration: {0}")]
    LoadError(String),
    
    #[error("Registration failed: {0}")]
    RegistrationError(String),
    
    #[error("File watch error: {0}")]
    WatchError(String),
}
```

**Error Handling Strategy**:

- All errors include context (file path, line number, field name)
- Invalid configurations are logged but don't crash the system
- Partial loading: valid configurations are registered even if some fail
- Error aggregation: collect all validation errors before reporting
- User-friendly error messages with suggestions for fixes

**Design Rationale**: Graceful error handling ensures the system remains usable even with invalid configurations. Detailed error messages help users quickly identify and fix issues.

---

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Parsing Consistency

*For any* valid markdown file with YAML frontmatter, parsing SHALL produce consistent results across multiple invocations.

**Validates: Requirements 1.1, 2.1, 3.1, 4.1**

**Test Strategy**: Generate random valid markdown files with YAML frontmatter and verify parsing produces identical results on repeated invocations.

### Property 2: YAML Validation Correctness

*For any* YAML frontmatter, validation SHALL correctly identify all schema violations and accept all valid configurations.

**Validates: Requirements 4.2, 4.3, 4.4, 4.5**

**Test Strategy**: Generate random YAML configurations (both valid and invalid) and verify validation correctly accepts/rejects based on schema.

### Property 3: Configuration Completeness

*For any* valid markdown configuration file, registration SHALL succeed and the configuration SHALL be retrievable from the registry.

**Validates: Requirements 1.4, 2.4, 3.4, 5.3**

**Test Strategy**: Generate random valid configurations, register them, and verify they can be retrieved with identical content.

### Property 4: Error Reporting Completeness

*For any* invalid configuration, the system SHALL report all validation errors without crashing.

**Validates: Requirements 1.5, 2.5, 3.5, 4.3, 5.4**

**Test Strategy**: Generate random invalid configurations and verify all errors are reported and system remains operational.

### Property 5: Hot-Reload Consistency

*For any* configuration update, the system SHALL reflect changes within the configured timeout period without requiring restart.

**Validates: Requirements 5.5**

**Test Strategy**: Modify configuration files and verify changes are detected and applied within timeout period.

---

## Performance Considerations

### Performance Requirements

- **Markdown Parsing**: < 500ms per file
- **YAML Parsing**: < 100ms per file
- **Configuration Loading**: < 1 second for all configurations
- **Hot-Reload Detection**: < 5 seconds from file change to reload

### Optimization Strategies

1. **Lazy Loading**: Load configurations on-demand rather than all at startup
2. **Caching**: Cache parsed configurations to avoid re-parsing unchanged files
3. **Parallel Loading**: Load multiple configuration files concurrently
4. **Incremental Updates**: Only reload changed files during hot-reload
5. **Debouncing**: Debounce file change events to avoid excessive reloads

**Design Rationale**: These optimizations ensure the system remains responsive even with large numbers of configuration files. Lazy loading and caching reduce startup time, while parallel loading and incremental updates minimize reload latency.

---

## Security Considerations

### Security Requirements

1. **Path Validation**: Validate all file paths to prevent directory traversal
2. **Content Sanitization**: Sanitize markdown content to prevent injection attacks
3. **YAML Safety**: Use safe YAML parsing to prevent code execution
4. **Permission Checks**: Verify file permissions before loading
5. **Resource Limits**: Limit file sizes and parsing depth to prevent DoS

### Implementation

```rust
impl ConfigurationLoader {
    fn validate_path(&self, path: &Path) -> Result<(), SecurityError> {
        // Ensure path is within allowed directories
        // Prevent directory traversal (../)
        // Check file permissions
    }
    
    fn validate_content(&self, content: &str) -> Result<(), SecurityError> {
        // Limit file size (e.g., 1MB max)
        // Validate character encoding
        // Check for suspicious patterns
    }
}
```

**Design Rationale**: Defense-in-depth approach with multiple validation layers ensures configurations cannot be used as attack vectors.

---

## Testing Strategy

### Unit Testing

- **Markdown Parser**: Test parsing of various markdown formats
- **YAML Parser**: Test parsing and validation of YAML frontmatter
- **Configuration Loader**: Test discovery, loading, and registration
- **Error Handling**: Test all error paths and edge cases
- **File Watcher**: Test change detection and reload triggering

### Property-Based Testing

- **Property 1**: Parsing consistency across multiple invocations
- **Property 2**: YAML validation correctness for all inputs
- **Property 3**: Configuration completeness for valid inputs
- **Property 4**: Error reporting completeness for invalid inputs
- **Property 5**: Hot-reload consistency for configuration updates

### Integration Testing

- **End-to-End**: Test complete flow from file discovery to registration
- **Multi-File**: Test loading multiple configuration files
- **Hot-Reload**: Test configuration updates without restart
- **Error Recovery**: Test system behavior with invalid configurations
- **Concurrent Access**: Test thread-safe registry access

**Testing Framework**: Use `proptest` for property-based testing and standard Rust test framework for unit/integration tests.

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-markdown-config/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-markdown-config/tasks.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Storage Spec**: `.kiro/specs/ricecoder-storage/requirements.md`
- **Agents Spec**: `.kiro/specs/ricecoder-agents/requirements.md`
- **Modes Spec**: `.kiro/specs/ricecoder-modes/requirements.md`
- **Commands Spec**: `.kiro/specs/ricecoder-commands/requirements.md`
