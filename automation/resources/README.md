# Resources Directory

This directory contains resource files used by the automation project.

## Structure

- `templates/` - Code templates and generation templates
- `schemas/` - JSON/YAML schemas for validation
- `examples/` - Example files and configurations

## Examples

The `examples/` directory contains example files organized by type:

- `examples/cli/` - CLI command examples and scripts
- `examples/rust/` - Rust code examples
- `examples/mcp/` - MCP integration examples
- `examples/standards-definitions.md` - Standards definition examples
- `examples/standards-profiles.md` - Standards profile examples

## Usage

Resource files in this directory are loaded at runtime by the application. Ensure paths are correctly referenced in the code when loading resources.

## Adding New Resources

When adding new resources:

1. Place them in the appropriate subdirectory
2. Update any code that references them
3. Document the resource purpose in this README
