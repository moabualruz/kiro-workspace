# RiceCoder Crate README Template

This document defines the standardized README format for all RiceCoder crates. Every crate in the workspace must have a README.md file following this template.

## Template Structure

```markdown
# {crate-name}

**Purpose**: {One-line description of what this crate provides}

## Overview

{Detailed description of the crate's role and responsibilities in RiceCoder}

## Features

- **Feature 1**: Brief description
- **Feature 2**: Brief description
- **Feature 3**: Brief description

## Architecture

### Responsibilities
{What this crate is responsible for}

### Dependencies
{Internal and external dependencies}

### Integration Points
{How this crate integrates with other crates}

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
{crate-name} = "0.1"
```

## Usage

### Basic Usage

```rust
use {crate_name}::{MainType, OtherTypes};

// Basic usage example
let instance = MainType::new();
```

### Advanced Usage

```rust
// Advanced usage with configuration
let config = Config::default();
let instance = MainType::with_config(config);
```

## Configuration

{Configuration options if applicable}

```yaml
# Example configuration
{crate_name}:
  setting1: value1
  setting2: value2
```

## API Reference

### Key Types

- **`MainType`**: Primary type for {purpose}
- **`Config`**: Configuration structure
- **`Error`**: Error types

### Key Functions

- **`new()`**: Create new instance
- **`with_config()`**: Create instance with configuration
- **`process()`**: Main processing function

## Error Handling

{Error types and handling patterns}

```rust
use {crate_name}::Error;

match result {
    Ok(value) => println!("Success: {:?}", value),
    Err(Error::ConfigError(msg)) => eprintln!("Config error: {}", msg),
    Err(Error::ProcessingError(msg)) => eprintln!("Processing error: {}", msg),
}
```

## Testing

{Testing approach and key test categories}

```bash
# Run tests
cargo test -p {crate-name}

# Run with coverage
cargo tarpaulin -p {crate-name}
```

## Performance

{Performance characteristics and considerations}

## Contributing

When working with `{crate-name}`:

1. **{Guideline 1}**: {Explanation}
2. **{Guideline 2}**: {Explanation}
3. **{Guideline 3}**: {Explanation}

## License

MIT
```

## Content Requirements by Crate Type

### Core Infrastructure Crates
**Examples**: `ricecoder-storage`, `ricecoder-tui`, `ricecoder-cli`

**Required Sections**:
- Overview (architecture focus)
- Features (infrastructure capabilities)
- Architecture (responsibilities, dependencies, integration)
- Installation
- Usage (basic and advanced)
- Configuration (if applicable)
- API Reference
- Error Handling
- Testing
- Performance
- Contributing

**Focus**: How the crate fits into the overall architecture

### Feature Crates
**Examples**: `ricecoder-lsp`, `ricecoder-sessions`, `ricecoder-workflows`

**Required Sections**:
- Overview (feature description)
- Features (specific capabilities)
- Architecture (integration points)
- Installation
- Usage (feature-specific examples)
- Configuration
- API Reference
- Error Handling
- Testing
- Contributing

**Focus**: What the feature does and how to use it

### Utility Crates
**Examples**: `ricecoder-files`, `ricecoder-images`, `ricecoder-keybinds`

**Required Sections**:
- Overview (utility purpose)
- Features (utility functions)
- Installation
- Usage (utility examples)
- API Reference
- Error Handling
- Testing
- Contributing

**Focus**: Utility functions and helper capabilities

## Formatting Standards

### Headings
- Use `#` for main title
- Use `##` for major sections
- Use `###` for subsections
- Use `####` for sub-subsections

### Code Blocks
- Use ```rust for Rust code
- Use ```toml for Cargo.toml
- Use ```yaml for YAML configuration
- Use ```bash for shell commands
- Always include syntax highlighting

### Lists
- Use `- **` for feature lists with bold items
- Use numbered lists for steps
- Use consistent bullet styles

### Links
- Use relative links for internal references: `[Other Crate](../other-crate/README.md)`
- Use absolute links for external references
- Include link text that describes the destination

### Emphasis
- Use **bold** for important terms
- Use *italic* for emphasis
- Use `code` for code elements, types, and functions

## Naming Conventions

### Crate Names
- Always use full crate name: `ricecoder-{component}`
- Use backticks for code references: `` `ricecoder-storage` ``

### Type Names
- Use backticks for type names: `` `StorageManager` ``
- Include module path when needed: `` `config::ConfigLoader` ``

### Function Names
- Use backticks for function names: `` `load()` ``
- Include receiver when relevant: `` `manager.load()` ``

## Quality Standards

### Completeness
- Every crate must have a README.md
- All required sections must be present
- Content must be accurate and up-to-date

### Clarity
- Use clear, concise language
- Include practical examples
- Explain complex concepts
- Provide troubleshooting information

### Consistency
- Follow the template structure
- Use consistent formatting
- Maintain consistent tone and style
- Use standard section names

### Maintenance
- Update README when crate functionality changes
- Keep examples working
- Review links regularly
- Update version numbers

## Template Usage Guide

### For New Crates
1. Copy the template structure
2. Replace placeholders with crate-specific content
3. Fill in all required sections
4. Add crate-specific sections as needed
5. Test all code examples
6. Validate all links

### For Existing Crates
1. Compare current README with template
2. Add missing required sections
3. Reorganize content to match template structure
4. Update outdated information
5. Ensure formatting consistency

### Validation Checklist
- [ ] All required sections present
- [ ] Code examples compile and run
- [ ] Links are valid and working
- [ ] Content is accurate and current
- [ ] Formatting follows standards
- [ ] README renders correctly on GitHub

## Examples

### Core Infrastructure Crate
See `ricecoder-storage/README.md` for a complete example of a core infrastructure crate README.

### Feature Crate
See `ricecoder-tui/README.md` for a complete example of a feature crate README.

## Maintenance

- Review READMEs monthly for accuracy
- Update when crate APIs change
- Ensure examples remain functional
- Keep dependency information current
- Validate links quarterly

---

**Status**: ✅ Template defined and documented
**Last Updated**: {Date}
**Version**: 1.0</content>
<parameter name="filePath">.kiro/detailed-steering/ricecoder-crate-readme-template.md