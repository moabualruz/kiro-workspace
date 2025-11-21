# AutoHelper Troubleshooting Guide

This guide helps you diagnose and resolve issues with the Workspace Automation Workflows system (AutoHelper).

## Quick Reference

### Error Code Prefixes

- **META_**: Metadata store and synchronization errors
- **GEN_**: Code generation errors
- **VAL_**: Validation errors
- **GOV_**: Governance and compliance errors
- **WF_**: Workflow orchestration errors
- **SYNTAX_**: Syntax validation errors
- **SCHEMA_**: Schema validation errors

### Severity Levels

- **CRITICAL**: System cannot continue, immediate action required
- **ERROR**: Operation failed, user action required
- **WARNING**: Operation succeeded with issues, user should review
- **INFO**: Informational message, no action required

---

## Common Issues

### Issue: Project Creation Fails

**Symptoms:**

- `wst project create` command fails
- Error message about metadata initialization
- Project directory not created

**Root Causes:**

- Insufficient permissions to create directories
- Invalid project name (contains special characters)
- Workspace not properly initialized
- Disk space exhausted

**Quick Fix:**

```bash
# Verify workspace is initialized
wst workspace init

# Check permissions
ls -la projects/

# Try again with valid project name (kebab-case)
wst project create --name my-valid-project
```

**Detailed Fix:**

1. Ensure workspace root is writable: `chmod 755 .`
2. Verify `.kiro/` directory exists: `ls -la .kiro/`
3. Check disk space: `df -h`
4. Use only alphanumeric characters and hyphens in project name
5. Ensure project name is unique: `ls projects/ | grep my-project`

**Prevention:**

- Always initialize workspace before creating projects
- Use kebab-case naming convention (lowercase, hyphens only)
- Ensure adequate disk space before large operations
- Run with appropriate permissions

**Related Issues:**

- [Metadata Initialization Fails](#issue-metadata-initialization-fails)
- [Permission Denied Errors](#issue-permission-denied-errors)

---

### Issue: Code Generation Fails

**Symptoms:**

- `wst generate` command fails
- Generated files are incomplete or empty
- Error about template not found

**Root Causes:**

- Template file missing or corrupted
- Invalid metadata configuration
- Placeholder substitution failed
- Validation errors in generated code

**Quick Fix:**

```bash
# Verify template exists
ls templates/

# Check metadata is valid
wst validate-schemas

# Try generation with verbose output
wst generate --verbose
```

**Detailed Fix:**

1. Verify template file exists: `find templates/ -name "*.template.*"`
2. Check template syntax: `cat templates/your-template.ts`
3. Validate metadata: `wst workspace health`
4. Review error log: `cat logs/generation-error.log`
5. Check placeholder names match metadata fields

**Prevention:**

- Keep templates in version control
- Test templates with sample data
- Validate metadata before generation
- Use consistent naming conventions

**Related Issues:**

- [Template Not Found](#issue-template-not-found)
- [Validation Fails](#issue-validation-fails)

---

### Issue: Validation Fails

**Symptoms:**

- Validation errors with codes like `SYNTAX_001`, `SCHEMA_001`
- Generated code fails validation
- Cannot proceed with generation

**Root Causes:**

- Syntax errors in generated code
- Schema mismatches
- Type errors
- Missing required fields

**Quick Fix:**

```bash
# Run validation with verbose output
wst validate-schemas --verbose

# Check specific file
wst validate-schemas --path projects/my-project/src/
```

**Detailed Fix:**

1. Review validation error message for specific issue
2. Check error code reference below
3. Fix the identified issue
4. Re-run validation
5. If persistent, check template that generated the code

**Prevention:**

- Validate templates before using
- Test generation with sample data
- Review generated code before committing
- Keep validation rules up to date

**Related Issues:**

- [Syntax Errors in Generated Code](#issue-syntax-errors-in-generated-code)
- [Schema Validation Errors](#issue-schema-validation-errors)

---

### Issue: Metadata Initialization Fails

**Symptoms:**

- Error creating `.kiro/specs/` directory
- Metadata file cannot be written
- Permission denied errors

**Root Causes:**

- Insufficient write permissions
- Disk space exhausted
- Parent directory doesn't exist
- File system read-only

**Quick Fix:**

```bash
# Check permissions
ls -la .kiro/

# Create directory manually if needed
mkdir -p .kiro/specs/project-name

# Try initialization again
wst workspace init
```

**Detailed Fix:**

1. Verify write permissions: `touch .kiro/test.txt && rm .kiro/test.txt`
2. Check disk space: `df -h`
3. Ensure parent directories exist: `mkdir -p .kiro/specs/`
4. Check file system is not read-only: `mount | grep /`
5. Run with elevated privileges if needed: `sudo wst workspace init`

**Prevention:**

- Ensure adequate disk space before operations
- Verify write permissions on workspace root
- Use consistent directory structure
- Back up workspace regularly

**Related Issues:**

- [Permission Denied Errors](#issue-permission-denied-errors)
- [Disk Space Issues](#issue-disk-space-issues)

---

### Issue: Permission Denied Errors

**Symptoms:**

- "Permission denied" error messages
- Cannot read/write files
- Operations fail with access errors

**Root Causes:**

- Insufficient file permissions
- Running as wrong user
- File ownership issues
- SELinux or AppArmor restrictions

**Quick Fix:**

```bash
# Check current permissions
ls -la projects/

# Fix permissions (Unix/Linux/macOS)
chmod 755 projects/
chmod 644 projects/*/

# Run with appropriate user
whoami
```

**Detailed Fix:**

1. Identify which file has permission issues
2. Check current permissions: `ls -la <file>`
3. Fix permissions: `chmod 755 <directory>` or `chmod 644 <file>`
4. Verify ownership: `ls -l | grep <username>`
5. Change ownership if needed: `chown -R <user>:<group> projects/`

**Prevention:**

- Use consistent user for all operations
- Set appropriate umask: `umask 022`
- Avoid running as root unless necessary
- Use group permissions for team access

**Related Issues:**

- [Metadata Initialization Fails](#issue-metadata-initialization-fails)
- [Disk Space Issues](#issue-disk-space-issues)

---

### Issue: Workflow Approval Fails

**Symptoms:**

- Approval pipeline rejects changes
- Cannot proceed past approval checkpoint
- Error about missing approvals

**Root Causes:**

- Insufficient permissions for approval
- Approval requirements not met
- Invalid approval state
- Timeout waiting for approval

**Quick Fix:**

```bash
# Check approval status
wst workflow status

# Review approval requirements
wst workflow show-approvals

# Request approval from appropriate role
wst workflow request-approval --role architect
```

**Detailed Fix:**

1. Identify required approval role
2. Verify current user has approval permission
3. Check approval requirements are met
4. Review approval history: `wst audit-trail --filter approval`
5. Contact appropriate approver if needed

**Prevention:**

- Understand approval requirements before starting
- Ensure appropriate roles are assigned
- Plan for approval time in workflow
- Document approval decisions

**Related Issues:**

- [Permission Denied Errors](#issue-permission-denied-errors)
- [Workflow Execution Fails](#issue-workflow-execution-fails)

---

### Issue: Rollback Fails

**Symptoms:**

- Rollback operation fails
- Cannot restore previous state
- Error about snapshot not found

**Root Causes:**

- Snapshot doesn't exist
- Snapshot is corrupted
- Insufficient permissions
- Rollback scope invalid

**Quick Fix:**

```bash
# List available snapshots
wst snapshot list

# Check snapshot validity
wst snapshot validate <snapshot-id>

# Try rollback with specific snapshot
wst rollback --snapshot <snapshot-id>
```

**Detailed Fix:**

1. Verify snapshot exists: `wst snapshot list`
2. Check snapshot is valid: `wst snapshot validate <id>`
3. Review snapshot metadata: `wst snapshot show <id>`
4. Ensure sufficient permissions for rollback
5. Try rollback with verbose output: `wst rollback --verbose`

**Prevention:**

- Create snapshots before risky operations
- Verify snapshots are created successfully
- Test rollback procedures regularly
- Keep multiple snapshots for recovery

**Related Issues:**

- [Snapshot Creation Fails](#issue-snapshot-creation-fails)
- [Workflow Execution Fails](#issue-workflow-execution-fails)

---

### Issue: Template Not Found

**Symptoms:**

- Error "Template not found"
- Generation fails with template reference error
- Template path is incorrect

**Root Causes:**

- Template file doesn't exist
- Template path is incorrect
- Template was deleted or moved
- Template name is misspelled

**Quick Fix:**

```bash
# List available templates
find templates/ -type f

# Search for template by name
find templates/ -name "*entity*"

# Check template path in metadata
grep -r "template:" .kiro/specs/
```

**Detailed Fix:**

1. Verify template file exists: `ls -la templates/your-template.ts`
2. Check template path in metadata
3. Verify template name matches exactly (case-sensitive)
4. Search for similar templates: `find templates/ -name "*pattern*"`
5. Check template registry: `wst template list`

**Prevention:**

- Keep templates in version control
- Use consistent naming conventions
- Document template locations
- Validate template references in metadata

**Related Issues:**

- [Code Generation Fails](#issue-code-generation-fails)
- [Metadata Validation Fails](#issue-metadata-validation-fails)

---

### Issue: Syntax Errors in Generated Code

**Symptoms:**

- Generated code has syntax errors
- Compilation fails
- Linter reports errors

**Root Causes:**

- Template has syntax errors
- Placeholder substitution created invalid syntax
- Language-specific syntax not followed
- Incomplete code generation

**Quick Fix:**

```bash
# Check generated file for syntax
cat projects/my-project/src/generated-file.ts

# Run linter on generated code
wst lint --filter my-project

# Check template for errors
cat templates/your-template.ts
```

**Detailed Fix:**

1. Review generated file for syntax errors
2. Check template for correct syntax
3. Verify placeholder substitution is correct
4. Test template with sample data
5. Update template to fix syntax

**Prevention:**

- Test templates before using
- Use language-specific linters
- Review generated code before committing
- Keep templates in version control

**Related Issues:**

- [Code Generation Fails](#issue-code-generation-fails)
- [Validation Fails](#issue-validation-fails)

---

### Issue: Schema Validation Errors

**Symptoms:**

- Schema validation fails
- Error codes like `SCHEMA_001`, `SCHEMA_002`
- Schema file is invalid

**Root Causes:**

- Schema file has syntax errors
- Schema doesn't match expected format
- Required fields missing
- Type mismatches

**Quick Fix:**

```bash
# Validate specific schema
wst validate-schemas --path shared/schemas/

# Check schema syntax
cat shared/schemas/your-schema.json

# Validate with specific tool
ajv validate -s schema.json -d data.json
```

**Detailed Fix:**

1. Review schema file for syntax errors
2. Check schema format (JSON Schema, OpenAPI, etc.)
3. Verify required fields are present
4. Check type definitions match data
5. Use schema validator tool for detailed errors

**Prevention:**

- Use schema validators in development
- Test schemas with sample data
- Keep schemas in version control
- Document schema changes

**Related Issues:**

- [Validation Fails](#issue-validation-fails)
- [Code Generation Fails](#issue-code-generation-fails)

---

### Issue: Disk Space Issues

**Symptoms:**

- "No space left on device" error
- Operations fail with disk full error
- Cannot create new files

**Root Causes:**

- Workspace has grown too large
- Log files consuming space
- Temporary files not cleaned up
- Insufficient disk allocation

**Quick Fix:**

```bash
# Check disk space
df -h

# Find large files
du -sh * | sort -rh | head -10

# Clean up logs
rm -rf logs/*.log

# Clean up build artifacts
cargo clean
```

**Detailed Fix:**

1. Check disk usage: `df -h`
2. Identify large directories: `du -sh ./*`
3. Remove unnecessary files: `rm -rf logs/`, `rm -rf target/`
4. Archive old data if needed
5. Consider expanding disk space

**Prevention:**

- Monitor disk space regularly
- Clean up logs periodically
- Use `.gitignore` to exclude large files
- Archive old projects

**Related Issues:**

- [Metadata Initialization Fails](#issue-metadata-initialization-fails)
- [Build Fails](#issue-build-fails)

---

### Issue: Workflow Execution Fails

**Symptoms:**

- Workflow phase fails to execute
- Error about phase execution
- Workflow state is invalid

**Root Causes:**

- Invalid workflow state
- Phase preconditions not met
- Previous phase failed
- Workflow configuration error

**Quick Fix:**

```bash
# Check workflow status
wst workflow status

# Review workflow history
wst workflow history

# Reset workflow state if needed
wst workflow reset
```

**Detailed Fix:**

1. Check current workflow state: `wst workflow status`
2. Review workflow history: `wst workflow history`
3. Verify phase preconditions are met
4. Check previous phase completed successfully
5. Review workflow configuration

**Prevention:**

- Understand workflow phases before starting
- Verify preconditions before each phase
- Monitor workflow progress
- Keep workflow history for debugging

**Related Issues:**

- [Workflow Approval Fails](#issue-workflow-approval-fails)
- [Rollback Fails](#issue-rollback-fails)

---

### Issue: Build Fails

**Symptoms:**

- `cargo build` fails
- Compilation errors
- Linking errors

**Root Causes:**

- Rust version mismatch
- Missing dependencies
- Compilation errors in code
- Platform-specific issues

**Quick Fix:**

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --release

# Check Rust version
rustc --version
```

**Detailed Fix:**

1. Update Rust: `rustup update`
2. Check Rust version: `rustc --version` (should be 1.70+)
3. Clean build: `cargo clean`
4. Review compilation errors
5. Check platform-specific requirements (see BUILD.md)

**Prevention:**

- Keep Rust updated
- Use consistent Rust version across team
- Test builds on target platforms
- Document build requirements

**Related Issues:**

- [Disk Space Issues](#issue-disk-space-issues)
- [Permission Denied Errors](#issue-permission-denied-errors)

---

## Error Reference

### Syntax Validation Errors

**SYNTAX_001: Mismatched Braces**

- **Message**: "Mismatched braces in code"
- **Cause**: Opening and closing braces don't match
- **Resolution**: Count braces in generated code, ensure all are paired
- **Prevention**: Use IDE with brace matching, test templates

**SYNTAX_002: Mismatched Brackets**

- **Message**: "Mismatched brackets in code"
- **Cause**: Opening and closing brackets don't match
- **Resolution**: Count brackets in generated code, ensure all are paired
- **Prevention**: Use IDE with bracket matching, test templates

**SYNTAX_003: Mismatched Parentheses**

- **Message**: "Mismatched parentheses in code"
- **Cause**: Opening and closing parentheses don't match
- **Resolution**: Count parentheses in generated code, ensure all are paired
- **Prevention**: Use IDE with parenthesis matching, test templates

### Metadata Errors

**META_001: Metadata File Not Found**

- **Message**: "Metadata file not found at expected location"
- **Cause**: Metadata file was deleted or moved
- **Resolution**: Restore from backup or reinitialize metadata
- **Prevention**: Keep metadata in version control, use backups

**META_002: Metadata Corruption**

- **Message**: "Metadata file is corrupted or invalid"
- **Cause**: File was partially written or corrupted
- **Resolution**: Restore from backup, reinitialize if needed
- **Prevention**: Use atomic writes, validate metadata regularly

**META_003: Metadata Synchronization Failed**

- **Message**: "Failed to synchronize metadata"
- **Cause**: Concurrent modifications or file system issues
- **Resolution**: Retry operation, check file system
- **Prevention**: Use file locking, avoid concurrent modifications

### Generation Errors

**GEN_001: Template Not Found**

- **Message**: "Template file not found"
- **Cause**: Template file doesn't exist at specified path
- **Resolution**: Verify template path, check template exists
- **Prevention**: Keep templates in version control, validate paths

**GEN_002: Placeholder Substitution Failed**

- **Message**: "Failed to substitute placeholder in template"
- **Cause**: Placeholder name doesn't match metadata field
- **Resolution**: Check placeholder names match metadata, update template
- **Prevention**: Use consistent naming, document placeholders

**GEN_003: Output File Cannot Be Written**

- **Message**: "Cannot write generated code to output file"
- **Cause**: Permission denied or disk full
- **Resolution**: Check permissions, free up disk space
- **Prevention**: Verify permissions before generation, monitor disk

### Validation Errors

**VAL_001: Validation Failed**

- **Message**: "Generated code failed validation"
- **Cause**: Generated code doesn't meet validation rules
- **Resolution**: Review validation errors, fix generated code
- **Prevention**: Test templates, validate before generation

**VAL_002: Schema Validation Failed**

- **Message**: "Data doesn't match schema"
- **Cause**: Data structure doesn't match schema definition
- **Resolution**: Update data to match schema or update schema
- **Prevention**: Validate data against schema, test with samples

### Governance Errors

**GOV_001: Compliance Violation**

- **Message**: "Generated code violates compliance requirements"
- **Cause**: Generated code doesn't meet compliance rules
- **Resolution**: Update generation rules, regenerate code
- **Prevention**: Define compliance rules clearly, test compliance

**GOV_002: Security Violation**

- **Message**: "Generated code violates security constraints"
- **Cause**: Generated code has security issues
- **Resolution**: Update security rules, regenerate code
- **Prevention**: Define security rules, test security

**GOV_003: Access Denied**

- **Message**: "User doesn't have permission for this operation"
- **Cause**: User role doesn't have required permission
- **Resolution**: Request appropriate role or approval
- **Prevention**: Assign appropriate roles, document permissions

### Workflow Errors

**WF_001: Invalid Workflow State**

- **Message**: "Workflow is in invalid state"
- **Cause**: Workflow state is inconsistent
- **Resolution**: Reset workflow, retry operation
- **Prevention**: Validate workflow state, use atomic operations

**WF_002: Phase Execution Failed**

- **Message**: "Workflow phase failed to execute"
- **Cause**: Phase preconditions not met or phase failed
- **Resolution**: Check preconditions, review phase output
- **Prevention**: Verify preconditions, monitor phase execution

**WF_003: Approval Required**

- **Message**: "Operation requires approval"
- **Cause**: Operation needs approval before proceeding
- **Resolution**: Request approval from appropriate role
- **Prevention**: Understand approval requirements, plan ahead

---

## FAQ

### Getting Started

**Q: How do I initialize a workspace?**

A: Run `wst workspace init` in the workspace root directory. This creates the necessary directory structure and initializes metadata.

```bash
cd /path/to/workspace
wst workspace init
```

**Q: How do I create my first project?**

A: Use `wst project create` to create a new project. You'll be prompted for project name, architecture, and technology stack.

```bash
wst project create
# Follow interactive prompts
```

**Q: What are the system requirements?**

A:

- Rust 1.70+ (for building from source)
- 2GB RAM minimum
- 1GB disk space minimum
- Git (for version control)
- Technology-specific tools (npm, cargo, etc.)

### Project Management

**Q: How do I add entities to a project?**

A: Use `wst entity add` to add entities incrementally after project creation.

```bash
wst entity add --project my-project --name User
```

**Q: How do I generate code?**

A: Use `wst generate` to generate code from templates.

```bash
wst generate --template domain/entity --language TypeScript --name User
```

**Q: How do I handle generation conflicts?**

A: Use the conflict resolution workflow:

1. Review conflicting changes
2. Choose resolution strategy (keep, replace, merge)
3. Regenerate code
4. Validate results

### Governance and Rules

**Q: How do I define workspace rules?**

A: Define rules in `.kiro/steering/` directory as Markdown files. Rules are automatically loaded and applied.

**Q: How do I enforce compliance?**

A: Define compliance requirements in project metadata, then use `wst validate-schemas` to check compliance.

**Q: How do I manage access control?**

A: Define roles and permissions in workspace configuration, then use `wst workspace configure` to set up access control.

### Troubleshooting

**Q: Why did generation fail?**

A: Check the error message for specific cause. Common causes:

- Template not found (check template path)
- Validation failed (check validation errors)
- Permission denied (check file permissions)
- Metadata invalid (run `wst workspace health`)

**Q: How do I rollback changes?**

A: Use `wst rollback` to restore previous state:

```bash
# List available snapshots
wst snapshot list

# Rollback to specific snapshot
wst rollback --snapshot <snapshot-id>
```

**Q: How do I recover from errors?**

A: Follow these steps:

1. Identify the error (check error code)
2. Review error details (check logs)
3. Follow resolution steps (see error reference)
4. Verify fix (run validation)
5. Document issue (for future reference)

### Advanced Topics

**Q: How do I create custom templates?**

A: Create template files in `templates/` directory with placeholders:

```
templates/
├── domain/
│   └── entity.template.ts
└── api/
    └── controller.template.ts
```

Use `{{Name}}`, `{{name}}`, etc. for placeholders.

**Q: How do I extend the system?**

A: Create custom generators, validators, or transformers:

1. Implement required interface
2. Register with system
3. Test thoroughly
4. Document usage

**Q: How do I integrate with external tools?**

A: Use the MCP (Model Context Protocol) interface:

```bash
wst mcp --port 3000
```

Then connect external tools to the MCP server.

---

## Getting Help

### Resources

- **Documentation**: See `automation/` directory for detailed docs
- **Examples**: Check `automation/EXAMPLES.md` for usage examples
- **Architecture**: Review `automation/ARCHITECTURE.md` for system design
- **Build Issues**: See `automation/BUILD.md` for build troubleshooting

### Reporting Issues

When reporting issues, include:

1. Error message and error code
2. Steps to reproduce
3. Expected behavior
4. Actual behavior
5. System information (OS, Rust version, etc.)
6. Relevant logs

### Getting Support

- Check this troubleshooting guide first
- Review error reference for your error code
- Check FAQ for common questions
- Review related issues for similar problems
- Contact workspace administrator for governance issues

---

## Maintenance

This troubleshooting guide is maintained as part of the workspace documentation. Updates are made as:

- New issues are discovered
- Solutions are refined
- System changes are made
- User feedback is received

Last updated: 2024-11-17
