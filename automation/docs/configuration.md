# Configuration Guide

This guide documents all available configuration options for the Workspace Automation Tools (WST). Configuration can be set through environment variables, command-line arguments, or configuration files.

## Table of Contents

1. [Configuration Overview](#configuration-overview)
2. [Environment Variables](#environment-variables)
3. [Command-Line Arguments](#command-line-arguments)
4. [Configuration Files](#configuration-files)
5. [Configuration Examples](#configuration-examples)
6. [Troubleshooting](#troubleshooting)

---

## Configuration Overview

The Workspace Automation Tools can be configured in multiple ways, with the following precedence (highest to lowest):

1. **Command-line arguments** - Override all other settings
2. **Environment variables** - Override configuration files
3. **Configuration files** - Provide default settings
4. **Built-in defaults** - Used if no other configuration is provided

### Configuration Scope

Configuration applies to:

- **Global settings**: Affect all commands (logging, output format, etc.)
- **Command-specific settings**: Affect individual commands (project name, template, etc.)
- **Feature settings**: Affect specific features (generation, validation, etc.)

---

## Environment Variables

Environment variables provide a convenient way to configure the tool without command-line arguments or configuration files.

### Global Environment Variables

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `RUST_LOG` | STRING | `info` | Logging level (trace, debug, info, warn, error) |
| `WST_OUTPUT_FORMAT` | STRING | `text` | Output format (text, json, yaml) |
| `WST_VERBOSE` | BOOL | `false` | Enable verbose output |
| `WST_NO_COLOR` | BOOL | `false` | Disable colored output |
| `WST_WORKSPACE_ROOT` | PATH | `.` | Workspace root directory |

### Logging Configuration

**`RUST_LOG`**: Controls logging verbosity

```bash
# Show debug logs
RUST_LOG=debug wst scaffold --name my-project

# Show trace logs (very verbose)
RUST_LOG=trace wst generate-code my-api

# Show only warnings and errors
RUST_LOG=warn wst test

# Show logs for specific modules
RUST_LOG=automation::generation=debug wst generate-code my-api
```

**Valid values**: `trace`, `debug`, `info`, `warn`, `error`, `off`

### Output Format Configuration

**`WST_OUTPUT_FORMAT`**: Controls output format

```bash
# Output as JSON (useful for scripting)
WST_OUTPUT_FORMAT=json wst entity list my-api

# Output as YAML
WST_OUTPUT_FORMAT=yaml wst workflow status

# Output as plain text (default)
WST_OUTPUT_FORMAT=text wst --help
```

**Valid values**: `text`, `json`, `yaml`

### Verbosity Configuration

**`WST_VERBOSE`**: Enable verbose output

```bash
# Show detailed information
WST_VERBOSE=true wst generate-code my-api

# Show detailed information with debug logs
WST_VERBOSE=true RUST_LOG=debug wst scaffold --name my-project
```

**Valid values**: `true`, `false`, `1`, `0`

### Color Output Configuration

**`WST_NO_COLOR`**: Disable colored output

```bash
# Disable colors (useful for CI/CD pipelines)
WST_NO_COLOR=true wst test

# Disable colors and use JSON output
WST_NO_COLOR=true WST_OUTPUT_FORMAT=json wst workflow status
```

**Valid values**: `true`, `false`, `1`, `0`

### Workspace Root Configuration

**`WST_WORKSPACE_ROOT`**: Set workspace root directory

```bash
# Use custom workspace root
WST_WORKSPACE_ROOT=/path/to/workspace wst test

# Use workspace root from environment
export WST_WORKSPACE_ROOT=/home/user/my-workspace
wst scaffold --name my-project
```

### Feature-Specific Environment Variables

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `WST_GENERATION_SKIP_VALIDATION` | BOOL | `false` | Skip validation during code generation |
| `WST_GENERATION_SKIP_APPROVAL` | BOOL | `false` | Skip approval checkpoint during generation |
| `WST_GENERATION_AUTO_APPLY` | BOOL | `false` | Automatically apply generated changes |
| `WST_MCP_PORT` | NUMBER | `3000` | Port for MCP server |
| `WST_MCP_HOST` | STRING | `127.0.0.1` | Host for MCP server |

---

## Command-Line Arguments

Command-line arguments provide fine-grained control over tool behavior.

### Global Arguments

All commands support these global arguments:

| Argument | Short | Type | Default | Description |
|----------|-------|------|---------|-------------|
| `--help` | `-h` | BOOL | - | Display help information |
| `--version` | `-V` | BOOL | - | Display version information |
| `--verbose` | `-v` | BOOL | `false` | Enable verbose output |
| `--quiet` | `-q` | BOOL | `false` | Suppress non-error output |
| `--output-format` | `-o` | STRING | `text` | Output format (text, json, yaml) |
| `--no-color` | | BOOL | `false` | Disable colored output |
| `--workspace-root` | | PATH | `.` | Workspace root directory |

### Command-Specific Arguments

See [CLI Commands Reference](cli-commands.md) for command-specific arguments.

### Examples

```bash
# Show help for a command
wst scaffold --help

# Run with verbose output
wst generate-code my-api --verbose

# Run with JSON output
wst entity list my-api --output-format json

# Run quietly (suppress output)
wst test --quiet

# Disable colors
wst lint --no-color

# Use custom workspace root
wst scaffold --workspace-root /path/to/workspace --name my-project
```

---

## Configuration Files

Configuration files provide a way to set default options that apply to all commands.

### Configuration File Locations

The tool looks for configuration files in the following locations (in order):

1. `.wst/config.yaml` or `.wst/config.toml` (project-specific)
2. `~/.wst/config.yaml` or `~/.wst/config.toml` (user-specific)
3. `/etc/wst/config.yaml` or `/etc/wst/config.toml` (system-wide)

The first file found is used; subsequent locations are ignored.

### Configuration File Format

Configuration files can be in YAML or TOML format. Both formats support the same options.

#### YAML Format

```yaml
# Global settings
logging:
  level: debug
  format: json

output:
  format: text
  no_color: false
  verbose: false

workspace:
  root: .

# Feature settings
generation:
  skip_validation: false
  skip_approval: false
  auto_apply: false

mcp:
  port: 3000
  host: 127.0.0.1

# Command defaults
commands:
  scaffold:
    location: projects/
    skip_deps: false
    skip_tests: false
  
  generate_code:
    skip_validation: false
    skip_approval: false
```

#### TOML Format

```toml
# Global settings
[logging]
level = "debug"
format = "json"

[output]
format = "text"
no_color = false
verbose = false

[workspace]
root = "."

# Feature settings
[generation]
skip_validation = false
skip_approval = false
auto_apply = false

[mcp]
port = 3000
host = "127.0.0.1"

# Command defaults
[commands.scaffold]
location = "projects/"
skip_deps = false
skip_tests = false

[commands.generate_code]
skip_validation = false
skip_approval = false
```

### Creating a Configuration File

**Step 1**: Create `.wst/config.yaml` in your workspace root

```bash
mkdir -p .wst
touch .wst/config.yaml
```

**Step 2**: Add configuration options

```yaml
logging:
  level: info

output:
  format: text
  verbose: false

commands:
  scaffold:
    location: projects/
```

**Step 3**: Verify configuration is loaded

```bash
# The tool will use settings from .wst/config.yaml
wst scaffold --name my-project
```

### Configuration File Precedence

When multiple configuration files exist, the tool uses the first one found:

1. `.wst/config.yaml` (project-specific, highest priority)
2. `~/.wst/config.yaml` (user-specific)
3. `/etc/wst/config.yaml` (system-wide, lowest priority)

To override a configuration file, use command-line arguments or environment variables.

---

## Configuration Examples

### Example 1: Development Environment

For development with verbose logging and JSON output:

```yaml
# .wst/config.yaml
logging:
  level: debug

output:
  format: json
  verbose: true

generation:
  skip_approval: true
```

Usage:

```bash
wst generate-code my-api
# Runs with debug logging, JSON output, and skips approval
```

### Example 2: CI/CD Pipeline

For automated CI/CD with minimal output and no colors:

```yaml
# .wst/config.yaml
logging:
  level: warn

output:
  format: json
  no_color: true
  verbose: false

generation:
  auto_apply: true
```

Usage:

```bash
wst test
# Runs with minimal output, JSON format, no colors, and auto-applies changes
```

### Example 3: Production Deployment

For production with strict validation and approval:

```yaml
# .wst/config.yaml
logging:
  level: info

output:
  format: text
  verbose: false

generation:
  skip_validation: false
  skip_approval: false
  auto_apply: false
```

Usage:

```bash
wst generate-code my-api
# Runs with validation and approval required
```

### Example 4: Multi-Project Workspace

For workspaces with multiple projects:

```yaml
# .wst/config.yaml
workspace:
  root: .

commands:
  scaffold:
    location: projects/
    skip_deps: false
    skip_tests: false

  test:
    filter: ""
    verbose: false
    stop_on_failure: false

  lint:
    filter: ""
    fix: false
    verbose: false
```

Usage:

```bash
# Scaffold new project in projects/ directory
wst scaffold --name my-project

# Run tests for all projects
wst test

# Run linters and auto-fix issues
wst lint --fix
```

---

## Configuration Options Reference

### Logging Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `logging.level` | STRING | `info` | Logging level (trace, debug, info, warn, error) |
| `logging.format` | STRING | `text` | Log format (text, json) |

### Output Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `output.format` | STRING | `text` | Output format (text, json, yaml) |
| `output.no_color` | BOOL | `false` | Disable colored output |
| `output.verbose` | BOOL | `false` | Enable verbose output |

### Workspace Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `workspace.root` | PATH | `.` | Workspace root directory |

### Generation Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `generation.skip_validation` | BOOL | `false` | Skip validation during code generation |
| `generation.skip_approval` | BOOL | `false` | Skip approval checkpoint |
| `generation.auto_apply` | BOOL | `false` | Automatically apply generated changes |

### MCP Server Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `mcp.port` | NUMBER | `3000` | Port for MCP server |
| `mcp.host` | STRING | `127.0.0.1` | Host for MCP server |

### Command-Specific Options

#### Scaffold Command

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `commands.scaffold.location` | PATH | `projects/` | Default location for new projects |
| `commands.scaffold.skip_deps` | BOOL | `false` | Skip dependency installation by default |
| `commands.scaffold.skip_tests` | BOOL | `false` | Skip initial tests by default |

#### Test Command

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `commands.test.filter` | STRING | `` | Default project filter pattern |
| `commands.test.verbose` | BOOL | `false` | Enable verbose test output by default |
| `commands.test.stop_on_failure` | BOOL | `false` | Stop on first failure by default |

#### Lint Command

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `commands.lint.filter` | STRING | `` | Default project filter pattern |
| `commands.lint.fix` | BOOL | `false` | Auto-fix issues by default |
| `commands.lint.verbose` | BOOL | `false` | Enable verbose linter output by default |

---

## Troubleshooting

### Configuration Not Being Applied

**Problem**: Configuration file settings are not being used.

**Solution**:

1. Verify configuration file location:
   ```bash
   # Check if .wst/config.yaml exists
   ls -la .wst/config.yaml
   ```

2. Verify configuration file format:
   ```bash
   # Check YAML syntax
   cat .wst/config.yaml
   ```

3. Check for command-line overrides:
   ```bash
   # Command-line arguments override configuration files
   wst scaffold --name my-project --location custom/
   ```

4. Enable debug logging to see configuration loading:
   ```bash
   RUST_LOG=debug wst scaffold --name my-project
   ```

### Environment Variables Not Working

**Problem**: Environment variables are not being recognized.

**Solution**:

1. Verify environment variable is set:
   ```bash
   # Check if variable is set
   echo $RUST_LOG
   ```

2. Use correct variable name:
   ```bash
   # Correct: RUST_LOG
   RUST_LOG=debug wst test
   
   # Incorrect: LOG_LEVEL (won't work)
   LOG_LEVEL=debug wst test
   ```

3. Verify variable is exported:
   ```bash
   # Export variable so it's available to child processes
   export RUST_LOG=debug
   wst test
   ```

### Output Format Not Changing

**Problem**: Output format is not changing when specified.

**Solution**:

1. Verify output format option:
   ```bash
   # Use correct option name
   wst entity list my-api --output-format json
   
   # Not: --format json (incorrect)
   ```

2. Check if command supports output format:
   ```bash
   # Not all commands support all output formats
   wst --help
   ```

3. Verify configuration file setting:
   ```bash
   # Check configuration file
   cat .wst/config.yaml
   
   # Verify output.format is set correctly
   ```

### Logging Not Showing

**Problem**: Logs are not appearing in output.

**Solution**:

1. Set logging level:
   ```bash
   # Set to debug to see more logs
   RUST_LOG=debug wst test
   ```

2. Check if output is being suppressed:
   ```bash
   # Don't use --quiet flag
   wst test  # Shows logs
   wst test --quiet  # Suppresses logs
   ```

3. Verify logging is not disabled:
   ```bash
   # Check configuration file
   cat .wst/config.yaml
   
   # Verify logging.level is not set to "off"
   ```

---

## Best Practices

### 1. Use Configuration Files for Defaults

Store common settings in `.wst/config.yaml` to avoid repeating command-line arguments:

```yaml
# .wst/config.yaml
logging:
  level: info

output:
  format: text
```

### 2. Use Environment Variables for Sensitive Data

Store sensitive configuration in environment variables:

```bash
# Don't store in config file
export WST_API_KEY=secret_key
wst generate-code my-api
```

### 3. Override Configuration When Needed

Use command-line arguments to override configuration for specific runs:

```bash
# Configuration file says skip_approval: true
# But override for this run
wst generate-code my-api --skip-approval=false
```

### 4. Document Configuration Changes

Document why configuration was changed:

```yaml
# .wst/config.yaml

# Development environment: enable debug logging
logging:
  level: debug

# Reason: Debugging issue with code generation
# TODO: Change back to info after debugging
```

### 5. Use Different Configurations for Different Environments

Create separate configuration files for different environments:

```bash
# Development
.wst/config.dev.yaml

# Staging
.wst/config.staging.yaml

# Production
.wst/config.prod.yaml
```

Then use the appropriate configuration:

```bash
# Load development configuration
WST_CONFIG=.wst/config.dev.yaml wst test

# Load production configuration
WST_CONFIG=.wst/config.prod.yaml wst generate-code my-api
```

---

## Next Steps

After configuring the tool:

1. **Review Getting Started Guide**: See [Getting Started](../GETTING_STARTED.md) for setup instructions
2. **Explore Usage Examples**: See [Usage Examples](usage-examples.md) for common use cases
3. **Check CLI Commands**: See [CLI Commands Reference](cli-commands.md) for available commands
4. **Read Architecture Documentation**: See [Architecture Documentation](../ARCHITECTURE.md) for system design

---

**Last Updated**: November 29, 2025  
**Status**: Active

For more information, see [Getting Started](../GETTING_STARTED.md) and [README](../README.md).
