# Design: M9.F31 - Website Generation

## Overview

Feature F31 implements an automated website generator that creates a static project website from project metadata, CLI introspection, and templates. The generator produces Markdown files organized in a standard directory structure, suitable for deployment with static site generators (Hugo, Jekyll, etc.).

The design prioritizes:
- **Automation**: Extract content from project metadata and CLI definitions rather than manual writing
- **Consistency**: Use templates to ensure uniform formatting and structure across all pages
- **Maintainability**: Generated content should be easy to update when project changes
- **Discoverability**: Website should be SEO-friendly and easy to navigate

## Architecture

### High-Level Flow

```
Project Metadata (Cargo.toml, etc.)
         ↓
    ┌────────────────────────────────┐
    │   Website Generator            │
    │  ┌──────────────────────────┐  │
    │  │ 1. Directory Setup       │  │
    │  │ 2. Metadata Extraction   │  │
    │  │ 3. Content Generation    │  │
    │  │ 4. Verification          │  │
    │  └──────────────────────────┘  │
    └────────────────────────────────┘
         ↓
    Generated Website
    (Markdown files in docs/)
         ↓
    Static Site Generator
    (Hugo/Jekyll)
         ↓
    Deployed Website
```

### Components and Interfaces

#### 1. Directory Structure Manager
**Responsibility**: Create and validate website directory structure

**Interface**:
```
fn create_website_structure(project_root: &Path) -> Result<WebsiteStructure, Error>
fn validate_structure(structure: &WebsiteStructure) -> Result<(), ValidationError>
```

**Outputs**:
- `docs/` - Root documentation directory
- `docs/index.md` - Homepage
- `docs/guides/` - Installation and usage guides
- `docs/api/` - API and CLI reference
- `docs/examples/` - Code examples
- `docs/assets/` - Images, logos, etc.

#### 2. Metadata Extractor
**Responsibility**: Extract project information from manifest files and configuration

**Interface**:
```
fn extract_project_metadata(project_root: &Path) -> Result<ProjectMetadata, Error>
fn extract_cli_commands(app: &Command) -> Result<Vec<CommandInfo>, Error>
```

**Extracts**:
- Project name, version, description from `Cargo.toml`
- Repository URL, homepage, documentation links
- CLI command structure and options
- Feature flags and configuration

#### 3. Content Generator
**Responsibility**: Generate Markdown content from templates and metadata

**Interface**:
```rust
fn generate_overview(metadata: &ProjectMetadata) -> Result<String, Error>
fn generate_installation_guide(metadata: &ProjectMetadata) -> Result<String, Error>
fn generate_cli_reference(commands: &[CommandInfo]) -> Result<String, Error>
```

**Generates**:
- Overview page with project description, features, and links (repository, issue tracker, documentation)
- Installation guides for Linux, macOS, and Windows with:
  - Package manager methods (cargo, npm, pip, homebrew, etc. as applicable)
  - Build-from-source instructions with prerequisites
- CLI reference with command hierarchy, all options, and usage examples
- Example pages with usage patterns

#### 4. Verification Engine
**Responsibility**: Validate generated content and structure

**Interface**:
```rust
fn verify_markdown_syntax(content: &str) -> Result<(), SyntaxError>
fn verify_file_structure(root: &Path) -> Result<(), StructureError>
fn verify_links(root: &Path) -> Result<(), LinkError>
fn verify_code_examples(content: &str) -> Result<(), CodeError>
```

**Validates**:
- All Markdown files are syntactically valid and pass linting
- All required files exist and are accessible
- All internal links point to existing files
- Code examples are syntactically correct for their language
- All installation guides include at least one method per platform

## Data Models

### ProjectMetadata

```rust
struct ProjectMetadata {
    name: String,
    version: String,
    description: String,
    repository_url: Option<String>,
    homepage_url: Option<String>,
    documentation_url: Option<String>,
    issue_tracker_url: Option<String>,
    license: Option<String>,
    authors: Vec<String>,
    keywords: Vec<String>,
    features: Vec<Feature>,
}

struct Feature {
    name: String,
    description: String,
    enabled_by_default: bool,
}
```

### CommandInfo

```rust
struct CommandInfo {
    name: String,
    description: String,
    subcommands: Vec<CommandInfo>,
    options: Vec<OptionInfo>,
    examples: Vec<Example>,
}

struct OptionInfo {
    name: String,
    short: Option<char>,
    long: Option<String>,
    description: String,
    value_type: String,
    required: bool,
    default: Option<String>,
}

struct Example {
    description: String,
    command: String,
    output: Option<String>,
}
```

### WebsiteStructure

```rust
struct WebsiteStructure {
    root: PathBuf,
    docs_dir: PathBuf,
    guides_dir: PathBuf,
    api_dir: PathBuf,
    examples_dir: PathBuf,
    assets_dir: PathBuf,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Directory Structure Completeness
*For any* project, when the website generator runs, the system SHALL create all required directories (`docs/`, `docs/guides/`, `docs/api/`, `docs/examples/`, `docs/assets/`) and they SHALL be accessible and writable.

**Validates: Requirements F31-1**

### Property 2: Metadata Extraction Accuracy
*For any* valid project manifest (Cargo.toml), the system SHALL extract project metadata (name, version, description) and the extracted values SHALL match the manifest exactly.

**Validates: Requirements F31-2**

### Property 3: Overview Page Completeness
*For any* extracted project metadata, the generated overview page SHALL include project name, version, description, repository URL, and at least one feature description.

**Validates: Requirements F31-2**

### Property 4: Installation Guide Coverage
*For any* generated installation guide, the system SHALL include instructions for all three platforms (Linux, macOS, and Windows) and each platform guide SHALL include at least one installation method (package manager or build-from-source).

**Validates: Requirements F31-3**

### Property 5: CLI Reference Completeness
*For any* CLI command structure, the generated CLI reference SHALL document all top-level commands, all subcommands, all options for each command, and at least one usage example per command.

**Validates: Requirements F31-4**

### Property 6: Markdown Validity and Linting
*For any* generated Markdown file, the file SHALL be syntactically valid and pass standard Markdown linting rules (no formatting errors, proper heading hierarchy, valid link syntax).

**Validates: Requirements F31-1, F31-2, F31-3, F31-4**

### Property 7: Link Validity
*For any* generated website, all internal links (relative paths to other Markdown files) SHALL point to files that exist in the website structure.

**Validates: Requirements F31-1**

### Property 8: Code Example Correctness
*For any* code example in generated documentation, the code SHALL be syntactically valid for its declared language and SHALL not contain obvious errors.

**Validates: Requirements F31-3, F31-4**

## Error Handling

**Directory Creation Errors**:
- If directory already exists: Skip creation, verify structure is correct
- If permission denied: Return clear error with suggested fix
- If disk full: Return error with available space information

**Metadata Extraction Errors**:
- If manifest file missing: Return error with expected file path
- If manifest invalid: Return error with parsing details
- If required fields missing: Return error with field names

**Content Generation Errors**:
- If template missing: Return error with template path
- If metadata incomplete: Return error with missing fields
- If CLI introspection fails: Return error with command details

**Verification Errors**:
- If Markdown invalid: Return error with line number and issue
- If file missing: Return error with expected path
- If link broken: Return error with source and target
- If code example invalid: Return error with language and syntax issue
- If installation guide incomplete: Return error with missing platform or method

## Testing Strategy

### Unit Testing

Unit tests verify specific components in isolation:

- **Directory Manager**: Test directory creation, validation, error handling
- **Metadata Extractor**: Test extraction from various manifest formats
- **Content Generator**: Test template rendering with different metadata
- **Verification Engine**: Test Markdown validation, link checking

### Property-Based Testing

Property-based tests verify universal properties across all inputs:

- **Property 1**: Directory structure completeness for any project
- **Property 2**: Metadata extraction accuracy for any manifest
- **Property 3**: Overview page completeness for any metadata
- **Property 4**: Installation guide coverage for any platform set
- **Property 5**: CLI reference completeness for any command structure
- **Property 6**: Markdown validity round-trip for any generated content
- **Property 7**: Link validity for any website structure

**Testing Framework**: Use `proptest` (Rust) with minimum 100 iterations per property

**Test Organization**:
- Each property implemented as single property-based test
- Tests tagged with property number and requirement reference
- Generators constrain to valid input space (valid manifests, valid CLI structures, etc.)
- Code example validation uses language-specific syntax checkers where available

### Integration Testing

Integration tests verify end-to-end website generation:

- Generate website from sample project
- Verify all files created
- Verify all content generated
- Verify website can be deployed

## Exit Criteria

- [ ] All four components implemented and tested
- [ ] Website directory structure created correctly with all required subdirectories
- [ ] Project metadata extracted from manifest (name, version, description, repository, issue tracker)
- [ ] Overview page generated with project name, version, description, features, and links
- [ ] Installation guides generated for Linux, macOS, and Windows with package manager and build-from-source methods
- [ ] CLI reference generated with all commands, subcommands, options, and usage examples
- [ ] All generated Markdown files are valid and pass linting
- [ ] All code examples are syntactically correct for their language
- [ ] All internal links are valid and point to existing files
- [ ] All property-based tests pass (100+ iterations each)
- [ ] Integration test generates complete website from sample project
- [ ] Website ready for deployment with static site generator (Hugo, Jekyll, etc.)
