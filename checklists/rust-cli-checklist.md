# Rust CLI Checklist

## Overview

This checklist ensures comprehensive quality of Rust command-line applications. Use this checklist to verify that your CLI tool is user-friendly, robust, and production-ready.

## Argument Parsing

- [ ] **Clap Configuration Complete**
  - Verify: All commands are defined
  - Check: All arguments are defined
  - Check: All flags are defined
  - Success Criteria: Clap configuration is complete

- [ ] **Help Text Provided**
  - Run: `<binary> --help`
  - Verify: Help text is displayed
  - Check: Help text is clear and concise
  - Check: All options are documented
  - Success Criteria: Help text is complete

- [ ] **Subcommands Organized**
  - Verify: Subcommands are logical
  - Check: Hierarchy is clear
  - Check: Related commands are grouped
  - Success Criteria: Subcommands are well-organized

- [ ] **Arguments Validated**
  - Verify: All arguments are validated
  - Check: Invalid arguments are rejected
  - Check: Error messages are helpful
  - Success Criteria: Argument validation is complete

- [ ] **Default Values Sensible**
  - Verify: Default values are provided
  - Check: Defaults are reasonable
  - Check: Defaults are documented
  - Success Criteria: Default values are sensible

- [ ] **Mutually Exclusive Options Handled**
  - Verify: Conflicting options are detected
  - Check: Error messages are clear
  - Check: Clap groups are used
  - Success Criteria: Mutual exclusivity is enforced

## User Experience

- [ ] **Error Messages User-Friendly**
  - Verify: Error messages are clear
  - Check: No technical jargon
  - Check: Suggestions are provided
  - Success Criteria: Error messages are helpful

- [ ] **Exit Codes Standard**
  - Verify: Exit code 0 for success
  - Check: Exit code 1 for general errors
  - Check: Exit code 2 for usage errors
  - Success Criteria: Exit codes follow conventions

- [ ] **Output Formatting Clear**
  - Verify: Output is readable
  - Check: Columns are aligned
  - Check: No unnecessary verbosity
  - Success Criteria: Output is clear

- [ ] **Progress Indicators Provided** (if applicable)
  - Verify: Long operations show progress
  - Check: Progress bars are used
  - Check: Spinner is shown for indeterminate operations
  - Success Criteria: Progress is indicated

- [ ] **Colored Output** (if applicable)
  - Verify: Colors are used appropriately
  - Check: Colors enhance readability
  - Check: Colors can be disabled
  - Success Criteria: Colored output is optional

- [ ] **Quiet Mode Available**
  - Verify: `--quiet` or `-q` flag exists
  - Check: Suppresses non-essential output
  - Check: Errors are still shown
  - Success Criteria: Quiet mode works

- [ ] **Verbose Mode Available**
  - Verify: `--verbose` or `-v` flag exists
  - Check: Provides additional information
  - Check: Multiple levels supported
  - Success Criteria: Verbose mode works

## Input Handling

- [ ] **Interactive Prompts** (if applicable)
  - Verify: Prompts are clear
  - Check: Default values are shown
  - Check: Input is validated
  - Success Criteria: Prompts are user-friendly

- [ ] **Stdin Handling**
  - Verify: Stdin is read correctly
  - Check: Piped input works
  - Check: TTY detection works
  - Success Criteria: Stdin handling is correct

- [ ] **File Input Validation**
  - Verify: File paths are validated
  - Check: File existence is checked
  - Check: File permissions are checked
  - Success Criteria: File input is validated

- [ ] **Configuration File Support** (if applicable)
  - Verify: Configuration files are read
  - Check: Multiple formats supported
  - Check: Precedence is clear
  - Success Criteria: Configuration files work

- [ ] **Environment Variables** (if applicable)
  - Verify: Environment variables are read
  - Check: Variables are documented
  - Check: Precedence is clear
  - Success Criteria: Environment variables work

## Output Handling

- [ ] **Output Formats Supported**
  - Verify: Plain text output works
  - Check: JSON output available (if applicable)
  - Check: YAML output available (if applicable)
  - Success Criteria: Output formats work

- [ ] **Output Redirection Works**
  - Verify: Output can be redirected to file
  - Check: Piping to other commands works
  - Check: No buffering issues
  - Success Criteria: Output redirection works

- [ ] **Error Output Separate**
  - Verify: Errors go to stderr
  - Check: Normal output goes to stdout
  - Check: Can be redirected separately
  - Success Criteria: Error output is separate

- [ ] **Output Encoding Correct**
  - Verify: UTF-8 encoding is used
  - Check: Special characters display correctly
  - Check: No encoding errors
  - Success Criteria: Output encoding is correct

## Shell Integration

- [ ] **Shell Completion Generated**
  - Verify: Completion scripts are generated
  - Check: Bash completion works
  - Check: Zsh completion works
  - Check: Fish completion works
  - Success Criteria: Shell completion works

- [ ] **Shell Completion Installed**
  - Verify: Installation instructions provided
  - Check: Completion is easy to install
  - Check: Works after installation
  - Success Criteria: Completion is installable

- [ ] **Man Page Generated** (if applicable)
  - Verify: Man page is generated
  - Check: Man page is complete
  - Check: Man page is installable
  - Success Criteria: Man page is available

## Configuration

- [ ] **Configuration File Format**
  - Verify: Format is documented
  - Check: Format is standard (TOML, YAML, JSON)
  - Check: Examples are provided
  - Success Criteria: Configuration format is clear

- [ ] **Configuration Validation**
  - Verify: Configuration is validated
  - Check: Invalid configuration is rejected
  - Check: Error messages are helpful
  - Success Criteria: Configuration validation works

- [ ] **Configuration Precedence Clear**
  - Verify: Precedence is documented
  - Check: CLI args override config file
  - Check: Config file overrides defaults
  - Success Criteria: Precedence is clear

- [ ] **Configuration Defaults Sensible**
  - Verify: Defaults are provided
  - Check: Defaults are reasonable
  - Check: Defaults are documented
  - Success Criteria: Defaults are sensible

## Logging & Debugging

- [ ] **Logging Configured**
  - Verify: Logging is available
  - Check: Log levels are configurable
  - Check: Log output is clear
  - Success Criteria: Logging is configured

- [ ] **Debug Mode Available**
  - Verify: `--debug` flag exists
  - Check: Enables verbose logging
  - Check: Shows internal state
  - Success Criteria: Debug mode works

- [ ] **Trace Mode Available** (if applicable)
  - Verify: `--trace` flag exists
  - Check: Shows detailed execution
  - Check: Useful for debugging
  - Success Criteria: Trace mode works

- [ ] **Log Output Configurable**
  - Verify: Log level can be set
  - Check: Log format can be changed
  - Check: Log destination can be set
  - Success Criteria: Log output is configurable

## Performance

- [ ] **Startup Time Acceptable**
  - Verify: Application starts quickly
  - Check: No unnecessary delays
  - Check: Startup time is documented
  - Success Criteria: Startup time is acceptable

- [ ] **Memory Usage Reasonable**
  - Verify: Memory usage is acceptable
  - Check: No memory leaks
  - Check: Memory usage is documented
  - Success Criteria: Memory usage is reasonable

- [ ] **Large Input Handling**
  - Verify: Large files are handled
  - Check: Streaming is used if needed
  - Check: No out-of-memory errors
  - Success Criteria: Large input is handled

## Error Handling

- [ ] **All Errors Handled**
  - Verify: No panics in normal operation
  - Check: All error cases are handled
  - Check: Errors are reported clearly
  - Success Criteria: All errors are handled

- [ ] **Error Recovery**
  - Verify: Application recovers from errors
  - Check: Partial results are preserved
  - Check: User can retry
  - Success Criteria: Error recovery works

- [ ] **Helpful Error Messages**
  - Verify: Error messages are clear
  - Check: Suggestions are provided
  - Check: Error codes are documented
  - Success Criteria: Error messages are helpful

## Testing

- [ ] **Unit Tests Pass**
  - Run: `cargo test --lib`
  - Verify: All unit tests pass
  - Check: No test failures
  - Success Criteria: Unit tests pass

- [ ] **Integration Tests Pass**
  - Run: `cargo test --test '*'`
  - Verify: All integration tests pass
  - Check: CLI behavior is tested
  - Success Criteria: Integration tests pass

- [ ] **CLI Tests Comprehensive**
  - Verify: All commands are tested
  - Check: All flags are tested
  - Check: Error cases are tested
  - Success Criteria: CLI tests are comprehensive

- [ ] **Cross-Platform Testing** (if applicable)
  - Verify: Tested on Linux, macOS, Windows
  - Check: All platforms work
  - Check: Platform-specific code is tested
  - Success Criteria: Cross-platform testing passes

## Documentation

- [ ] **README Complete**
  - Verify: README exists
  - Check: Installation instructions provided
  - Check: Usage examples provided
  - Check: Configuration documented
  - Success Criteria: README is complete

- [ ] **Help Text Complete**
  - Run: `<binary> --help`
  - Verify: All commands documented
  - Check: All flags documented
  - Check: Examples provided
  - Success Criteria: Help text is complete

- [ ] **Man Page Complete** (if applicable)
  - Verify: Man page exists
  - Check: All commands documented
  - Check: Examples provided
  - Success Criteria: Man page is complete

- [ ] **Examples Provided**
  - Verify: Usage examples exist
  - Check: Examples are realistic
  - Check: Examples are tested
  - Success Criteria: Examples are provided

## Compatibility

- [ ] **MSRV Documented**
  - Verify: Minimum Rust version specified
  - Check: MSRV is tested
  - Check: MSRV is reasonable
  - Success Criteria: MSRV is documented

- [ ] **Platform Support Documented**
  - Verify: Supported platforms listed
  - Check: Platform-specific features documented
  - Check: Limitations documented
  - Success Criteria: Platform support is documented

- [ ] **Dependency Compatibility**
  - Verify: Dependencies are compatible
  - Check: No conflicting versions
  - Check: Dependency tree is clean
  - Success Criteria: Dependencies are compatible

## Distribution

- [ ] **Binary Available**
  - Verify: Binary can be built
  - Check: Binary is executable
  - Check: Binary works on target platform
  - Success Criteria: Binary is available

- [ ] **Installation Instructions Clear**
  - Verify: Installation steps documented
  - Check: Multiple installation methods
  - Check: Instructions are accurate
  - Success Criteria: Installation is clear

- [ ] **Uninstallation Supported**
  - Verify: Uninstallation is possible
  - Check: No leftover files
  - Check: Configuration is cleaned up
  - Success Criteria: Uninstallation works

## Security

- [ ] **Input Validation Complete**
  - Verify: All inputs are validated
  - Check: No injection vulnerabilities
  - Check: File paths are safe
  - Success Criteria: Input validation is complete

- [ ] **No Hardcoded Secrets**
  - Verify: No secrets in code
  - Check: No API keys hardcoded
  - Check: No passwords hardcoded
  - Success Criteria: No hardcoded secrets

- [ ] **Secure Defaults**
  - Verify: Defaults are secure
  - Check: No unnecessary permissions
  - Check: No unnecessary access
  - Success Criteria: Defaults are secure

## Related Documentation

- **Best Practices**: [best-practices/rust/cli-design.md](../../best-practices/rust/cli-design.md)
- **CLI Argument Parsing**: [best-practices/rust/cli-argument-parsing.md](../../best-practices/rust/cli-argument-parsing.md)
- **CLI Output Formatting**: [best-practices/rust/cli-output-formatting.md](../../best-practices/rust/cli-output-formatting.md)
- **CLI Error Messages**: [best-practices/rust/cli-error-messages.md](../../best-practices/rust/cli-error-messages.md)
- **CLI Interactive**: [best-practices/rust/cli-interactive.md](../../best-practices/rust/cli-interactive.md)
- **CLI Configuration**: [best-practices/rust/cli-configuration.md](../../best-practices/rust/cli-configuration.md)
- **CLI Best Practices**: https://clig.dev/

## Notes

- Use this checklist for every CLI project
- Adapt items to your specific use case
- Prioritize user experience
- Test on actual target platforms
- Gather user feedback and iterate
- Keep the CLI simple and focused
- Document everything clearly
