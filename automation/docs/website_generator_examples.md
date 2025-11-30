# Website Generator Usage Examples

This guide provides practical examples for using the website generator module.

## Table of Contents

- [Basic Usage](#basic-usage)
- [Generate Website for Current Project](#generate-website-for-current-project)
- [Custom Generator Implementation](#custom-generator-implementation)
- [Error Handling](#error-handling)
- [Integration with CI/CD](#integration-with-cicd)

## Basic Usage

The simplest way to generate a website is using the default generator:

```rust
use workspace_tools::website_generator::prelude::*;
use std::path::Path;

fn main() -> Result<()> {
    let generator = DefaultWebsiteGenerator::new();
    generator.generate(Path::new("."))?;
    println!("Website generated successfully!");
    Ok(())
}
```

This will:
1. Create the `docs/` directory structure
2. Extract metadata from `Cargo.toml`
3. Generate overview, installation guides, and CLI reference
4. Verify all generated content

## Generate Website for Current Project

To generate a website for your project:

```rust
use workspace_tools::website_generator::DefaultWebsiteGenerator;
use std::path::Path;

let generator = DefaultWebsiteGenerator::new();
generator.generate(Path::new("."))?;
```

The generated website will be in the `docs/` directory with the following structure:

```
docs/
├── index.md                 # Project overview
├── guides/
│   └── installation.md      # Installation instructions
├── api/
│   └── cli-reference.md     # CLI command reference
├── examples/
└── assets/
```

## Custom Generator Implementation

You can implement the `WebsiteGenerator` trait for custom behavior:

```rust
use workspace_tools::website_generator::{
    WebsiteGenerator, DirectoryManager, MetadataExtractor,
    ContentGenerator, VerificationEngine, Result,
};
use std::path::Path;

struct CustomWebsiteGenerator {
    directory_manager: DirectoryManager,
    metadata_extractor: MetadataExtractor,
    content_generator: ContentGenerator,
    verification_engine: VerificationEngine,
}

impl CustomWebsiteGenerator {
    pub fn new() -> Self {
        Self {
            directory_manager: DirectoryManager::new(),
            metadata_extractor: MetadataExtractor::new(),
            content_generator: ContentGenerator::new(),
            verification_engine: VerificationEngine::new(),
        }
    }
}

impl WebsiteGenerator for CustomWebsiteGenerator {
    fn generate(&self, project_root: &Path) -> Result<()> {
        // Custom implementation
        let structure = self.directory_manager.create_website_structure(project_root)?;
        self.directory_manager.validate_structure(&structure)?;

        let metadata = self.metadata_extractor.extract_project_metadata(project_root)?;
        let cli_commands = self.metadata_extractor.extract_cli_commands(project_root)?;

        // Custom content generation logic
        self.content_generator.generate_overview(&metadata, &structure)?;
        self.content_generator.generate_installation_guide(&metadata, &structure)?;
        self.content_generator.generate_cli_reference(&cli_commands, &structure)?;

        // Custom verification logic
        self.verification_engine.verify_markdown_syntax(&structure)?;
        self.verification_engine.verify_links(&structure)?;
        self.verification_engine.verify_code_examples(&structure)?;

        Ok(())
    }
}
```

## Error Handling

Always handle errors appropriately:

```rust
use workspace_tools::website_generator::{DefaultWebsiteGenerator, Error};
use std::path::Path;

fn generate_website_with_error_handling(project_root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let generator = DefaultWebsiteGenerator::new();

    match generator.generate(project_root) {
        Ok(()) => {
            println!("Website generated successfully!");
            Ok(())
        }
        Err(Error::DirectoryCreation(msg)) => {
            eprintln!("Failed to create directories: {}", msg);
            Err(msg.into())
        }
        Err(Error::MetadataExtraction(msg)) => {
            eprintln!("Failed to extract metadata: {}", msg);
            Err(msg.into())
        }
        Err(Error::ContentGeneration(msg)) => {
            eprintln!("Failed to generate content: {}", msg);
            Err(msg.into())
        }
        Err(Error::MarkdownValidation(msg)) => {
            eprintln!("Markdown validation failed: {}", msg);
            Err(msg.into())
        }
        Err(Error::LinkValidation(msg)) => {
            eprintln!("Link validation failed: {}", msg);
            Err(msg.into())
        }
        Err(Error::CodeValidation(msg)) => {
            eprintln!("Code validation failed: {}", msg);
            Err(msg.into())
        }
    }
}
```

## Integration with CI/CD

### GitHub Actions

Add to your `.github/workflows/docs.yml`:

```yaml
name: Generate Website

on:
  push:
    branches: [main]

jobs:
  generate-website:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: dtolnay/rust-toolchain@stable
      - name: Generate website
        run: cargo run --bin website-generator -- .
      - name: Deploy to GitHub Pages
        uses: peaceiris/actions-gh-pages@v3
        with:
          github_token: ${{ secrets.GITHUB_TOKEN }}
          publish_dir: ./docs
```

### GitLab CI

Add to your `.gitlab-ci.yml`:

```yaml
generate_website:
  stage: build
  image: rust:latest
  script:
    - cargo run --bin website-generator -- .
  artifacts:
    paths:
      - docs/
  only:
    - main
```

### Local Development

Generate website locally during development:

```bash
# Generate website for current project
cargo run --bin website-generator -- .

# Verify generated content
cargo test --test website_generator_integration_test

# View generated files
ls -la docs/
```

## Advanced Usage

### Accessing Individual Components

You can use individual components directly:

```rust
use workspace_tools::website_generator::{
    DirectoryManager, MetadataExtractor, ContentGenerator, VerificationEngine,
};
use std::path::Path;

let project_root = Path::new(".");

// Create directory structure
let dir_manager = DirectoryManager::new();
let structure = dir_manager.create_website_structure(project_root)?;
dir_manager.validate_structure(&structure)?;

// Extract metadata
let metadata_extractor = MetadataExtractor::new();
let metadata = metadata_extractor.extract_project_metadata(project_root)?;
let cli_commands = metadata_extractor.extract_cli_commands(project_root)?;

// Generate content
let content_gen = ContentGenerator::new();
content_gen.generate_overview(&metadata, &structure)?;
content_gen.generate_installation_guide(&metadata, &structure)?;
content_gen.generate_cli_reference(&cli_commands, &structure)?;

// Verify content
let verifier = VerificationEngine::new();
verifier.verify_markdown_syntax(&structure)?;
verifier.verify_links(&structure)?;
verifier.verify_code_examples(&structure)?;
```

### Using the Prelude

The prelude module provides convenient imports:

```rust
use workspace_tools::website_generator::prelude::*;

// All commonly used types are now in scope:
// - WebsiteGenerator
// - DefaultWebsiteGenerator
// - DirectoryManager
// - MetadataExtractor
// - ContentGenerator
// - VerificationEngine
// - Error
// - Result
// - ProjectMetadata
// - WebsiteStructure
```

## Troubleshooting

### Common Issues

**Issue: "Failed to read Cargo.toml"**

Solution: Ensure you're running the generator from the project root directory where `Cargo.toml` is located.

**Issue: "Failed to create directories"**

Solution: Check that you have write permissions in the project directory.

**Issue: "Link validation failed"**

Solution: Verify that all internal links in generated files point to existing files. Check the generated Markdown files for broken links.

**Issue: "Markdown validation failed"**

Solution: Ensure all generated Markdown files have proper structure with at least one heading.

## See Also

- [Website Generator Design](../design.md)
- [Website Generator Requirements](../requirements.md)
- [Module Documentation](../../src/website_generator/mod.rs)
