# Website Generator Troubleshooting Guide

This guide helps you diagnose and resolve common issues with the website generator.

## Table of Contents

- [Common Errors](#common-errors)
- [Frequently Asked Questions](#frequently-asked-questions)
- [Performance Optimization](#performance-optimization)
- [Debugging Tips](#debugging-tips)

## Common Errors

### Error: "Failed to read Cargo.toml"

**Symptoms:**
```
Error: MetadataExtraction("Failed to read Cargo.toml: No such file or directory")
```

**Causes:**
- Running the generator from the wrong directory
- `Cargo.toml` file is missing or corrupted
- Insufficient read permissions

**Solutions:**

1. **Verify you're in the project root:**
   ```bash
   # Check if Cargo.toml exists
   ls -la Cargo.toml
   
   # If not found, navigate to the project root
   cd /path/to/project
   ```

2. **Check file permissions:**
   ```bash
   # Ensure Cargo.toml is readable
   chmod 644 Cargo.toml
   ```

3. **Verify Cargo.toml is valid:**
   ```bash
   # Try to parse it with cargo
   cargo metadata --format-version 1 > /dev/null
   ```

### Error: "Failed to create directories"

**Symptoms:**
```
Error: DirectoryCreation("Failed to create directory docs: Permission denied")
```

**Causes:**
- Insufficient write permissions in the project directory
- Disk space is full
- Parent directory doesn't exist

**Solutions:**

1. **Check write permissions:**
   ```bash
   # Verify you can write to the project directory
   touch test_file.txt && rm test_file.txt
   ```

2. **Check disk space:**
   ```bash
   # On Linux/macOS
   df -h .
   
   # On Windows
   dir C:\
   ```

3. **Create parent directories manually:**
   ```bash
   # Ensure the project root exists
   mkdir -p /path/to/project
   cd /path/to/project
   ```

### Error: "Link validation failed"

**Symptoms:**
```
Error: LinkValidation("Link target does not exist: guides/installation.md (referenced in docs/index.md)")
```

**Causes:**
- Generated files reference non-existent files
- Incorrect relative paths in links
- Files were deleted after generation

**Solutions:**

1. **Verify all generated files exist:**
   ```bash
   # List all generated files
   find docs -name "*.md" -type f
   ```

2. **Check link syntax in generated files:**
   ```bash
   # Search for broken links
   grep -r "\[.*\](" docs/ | grep -v "http"
   ```

3. **Regenerate the website:**
   ```bash
   # Remove old docs and regenerate
   rm -rf docs/
   cargo run --bin website-generator -- .
   ```

### Error: "Markdown validation failed"

**Symptoms:**
```
Error: MarkdownValidation("File has no headings: docs/index.md")
```

**Causes:**
- Generated Markdown files are empty
- Files don't have proper heading structure
- Content generation failed silently

**Solutions:**

1. **Check generated file content:**
   ```bash
   # View the problematic file
   cat docs/index.md
   ```

2. **Verify metadata extraction:**
   ```bash
   # Check if Cargo.toml has required fields
   grep -E "^name|^version|^description" Cargo.toml
   ```

3. **Check file permissions:**
   ```bash
   # Ensure generated files are readable
   chmod 644 docs/*.md
   ```

### Error: "Code validation failed"

**Symptoms:**
```
Error: CodeValidation("Empty code block in docs/guides/installation.md")
```

**Causes:**
- Installation guide has empty code blocks
- CLI reference has empty command examples
- Template rendering failed

**Solutions:**

1. **Check generated content:**
   ```bash
   # View the file with code blocks
   cat docs/guides/installation.md | grep -A 5 "^\`\`\`"
   ```

2. **Verify CLI commands are defined:**
   ```bash
   # Check if your CLI has commands defined
   cargo run -- --help
   ```

3. **Regenerate with verbose output:**
   ```bash
   # Add debug logging to see what's being generated
   RUST_LOG=debug cargo run --bin website-generator -- .
   ```

## Frequently Asked Questions

### Q: How do I regenerate the website?

**A:** Simply run the generator again. It will overwrite existing files:

```bash
cargo run --bin website-generator -- .
```

To start fresh, remove the docs directory first:

```bash
rm -rf docs/
cargo run --bin website-generator -- .
```

### Q: Can I customize the generated content?

**A:** The generator creates Markdown files that you can edit manually. However, regenerating the website will overwrite your changes. Consider:

1. **Keeping manual edits separate:** Create additional Markdown files in `docs/` that won't be overwritten
2. **Using a static site generator:** Process the generated Markdown with Hugo, Jekyll, or similar tools
3. **Implementing a custom generator:** Extend the `WebsiteGenerator` trait for custom behavior

### Q: How do I deploy the generated website?

**A:** The `docs/` directory contains standard Markdown files that can be deployed with any static site generator:

**GitHub Pages:**
```bash
# Push docs/ to GitHub
git add docs/
git commit -m "Update website"
git push origin main

# Enable GitHub Pages in repository settings
# Set source to "main branch /docs folder"
```

**Hugo:**
```bash
# Copy generated files to Hugo content directory
cp -r docs/* hugo/content/

# Build and deploy
cd hugo
hugo
```

**Jekyll:**
```bash
# Copy generated files to Jekyll source
cp -r docs/* _posts/

# Build and deploy
jekyll build
```

### Q: What metadata is extracted from Cargo.toml?

**A:** The generator extracts:
- `name` - Project name
- `version` - Project version
- `description` - Project description
- `repository` - Repository URL (optional)
- `homepage` - Homepage URL (optional)
- `documentation` - Documentation URL (optional)

Ensure these fields are present in your `Cargo.toml`:

```toml
[package]
name = "my-project"
version = "0.1.0"
description = "My awesome project"
repository = "https://github.com/user/my-project"
homepage = "https://my-project.com"
documentation = "https://docs.rs/my-project"
```

### Q: How do I add custom sections to the website?

**A:** Create additional Markdown files in the `docs/` directory:

```bash
# Create custom guide
cat > docs/guides/custom-guide.md << 'EOF'
# Custom Guide

Your custom content here.
EOF

# Create custom examples
cat > docs/examples/custom-example.md << 'EOF'
# Custom Example

Your example here.
EOF
```

These files won't be overwritten by the generator.

### Q: Can I use the generator in CI/CD?

**A:** Yes! See the [Integration with CI/CD](website_generator_examples.md#integration-with-cicd) section in the examples guide.

## Performance Optimization

### Optimize Generation Speed

1. **Run in release mode:**
   ```bash
   cargo run --release --bin website-generator -- .
   ```

2. **Disable verification (not recommended for production):**
   ```rust
   // Skip verification for faster generation
   // Note: This is not recommended as verification ensures quality
   ```

3. **Use parallel processing:**
   ```bash
   # Generate multiple projects in parallel
   for project in project1 project2 project3; do
       (cd $project && cargo run --bin website-generator -- .) &
   done
   wait
   ```

### Optimize Generated Website Size

1. **Compress images in assets:**
   ```bash
   # Optimize PNG files
   find docs/assets -name "*.png" -exec pngquant --ext .png {} \;
   
   # Optimize JPEG files
   find docs/assets -name "*.jpg" -exec jpegoptim {} \;
   ```

2. **Minify Markdown:**
   ```bash
   # Remove unnecessary whitespace
   find docs -name "*.md" -exec sed -i 's/^[[:space:]]*$//' {} \;
   ```

3. **Use a static site generator:**
   ```bash
   # Hugo can optimize and compress the final output
   hugo --minify
   ```

## Debugging Tips

### Enable Debug Logging

Set the `RUST_LOG` environment variable:

```bash
# Show all debug messages
RUST_LOG=debug cargo run --bin website-generator -- .

# Show only website_generator debug messages
RUST_LOG=workspace_tools::website_generator=debug cargo run --bin website-generator -- .
```

### Inspect Generated Files

```bash
# List all generated files
find docs -type f

# Count generated files
find docs -type f | wc -l

# Check file sizes
du -sh docs/
du -sh docs/*

# View file contents
cat docs/index.md
cat docs/guides/installation.md
cat docs/api/cli-reference.md
```

### Run Tests

```bash
# Run all website generator tests
cargo test --lib website_generator

# Run property-based tests
cargo test --test website_generator_verification_property_tests

# Run integration tests
cargo test --test website_generator_integration_test

# Run with verbose output
cargo test --lib website_generator -- --nocapture
```

### Validate Generated Content

```bash
# Check Markdown syntax
find docs -name "*.md" -exec markdownlint {} \;

# Check for broken links
find docs -name "*.md" -exec markdown-link-check {} \;

# Validate with a static site generator
hugo --config docs/config.toml --check
```

### Check System Resources

```bash
# Monitor memory usage
watch -n 1 'ps aux | grep website-generator'

# Check available disk space
df -h

# Monitor CPU usage
top -p $(pgrep -f website-generator)
```

## Getting Help

If you encounter issues not covered in this guide:

1. **Check the examples:** See [website_generator_examples.md](website_generator_examples.md)
2. **Review the design:** See [../design.md](../design.md)
3. **Check requirements:** See [../requirements.md](../requirements.md)
4. **Run tests:** `cargo test --lib website_generator`
5. **Enable debug logging:** `RUST_LOG=debug cargo run --bin website-generator -- .`

## See Also

- [Website Generator Examples](website_generator_examples.md)
- [Website Generator Design](../design.md)
- [Website Generator Requirements](../requirements.md)
- [Module Documentation](../../src/website_generator/mod.rs)
