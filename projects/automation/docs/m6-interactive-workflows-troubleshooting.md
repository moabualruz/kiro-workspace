# M6-2: Interactive Workflows — Troubleshooting Guide

This guide helps you troubleshoot common issues with interactive workflows in the AutoHelper CLI tool.

## Table of Contents

1. [Common Issues](#common-issues)
2. [Validation Error Messages](#validation-error-messages)
3. [Workflow Execution Errors](#workflow-execution-errors)
4. [Input Handling Issues](#input-handling-issues)
5. [Progress and Summary Issues](#progress-and-summary-issues)
6. [Recovery Procedures](#recovery-procedures)
7. [Getting Help](#getting-help)

---

## Common Issues

### Issue: Workflow Appears to Be Stuck

**Symptoms:**

- No output for several seconds
- Cursor blinking but no response
- Appears to be waiting for something

**Causes:**

- Waiting for user input (prompt not visible)
- Long-running operation in progress
- Network connectivity issue
- Process deadlock

**Solutions:**

1. **Check for hidden prompts:**

   ```bash
   # Press Enter to see if there's a hidden prompt
   # Or press Ctrl+C to cancel
   ```

2. **Wait longer:**
   - Some operations take time (code generation, dependency installation)
   - Wait at least 30 seconds before assuming it's stuck

3. **Check system resources:**

   ```bash
   # Check CPU and memory usage
   top
   
   # Check disk space
   df -h
   ```

4. **Cancel and retry:**

   ```bash
   # Cancel the workflow
   Ctrl+C
   
   # Try again
   wst entity add my-api
   ```

5. **Check logs:**

   ```bash
   # Look for error logs
   tail -f ~/.wst/logs/wst.log
   ```

---

### Issue: Validation Keeps Failing

**Symptoms:**

- Same validation error appears repeatedly
- Can't proceed past a certain input
- Error message seems unclear

**Causes:**

- Incorrect input format
- Misunderstanding validation rules
- Typo in input
- Special characters not allowed

**Solutions:**

1. **Read the error message carefully:**
   - Error messages explain what's wrong
   - They include examples of valid input
   - They suggest how to fix the issue

2. **Check the format:**

   ```
   ✗ Invalid project name
   Error: Project names must use kebab-case
   Example: my-api, web-app, backend-service
   
   ? Project name: my-project
   ✓ Valid
   ```

3. **Use the provided example:**
   - Copy the example format
   - Replace with your values
   - Try again

4. **Check for special characters:**

   ```
   # Bad - contains underscore
   ? Project name: my_api
   ✗ Invalid
   
   # Good - uses hyphen
   ? Project name: my-api
   ✓ Valid
   ```

5. **Try a simpler value:**

   ```
   # If complex value fails, try simpler
   ? Entity name: UserAccountProfile
   ✗ Invalid (too long or invalid characters)
   
   ? Entity name: User
   ✓ Valid
   ```

---

### Issue: Workflow Fails Partway Through

**Symptoms:**

- Some steps complete successfully
- Workflow stops at a particular step
- Error message explains what went wrong

**Causes:**

- File already exists
- Permission denied
- Dependency not installed
- Invalid configuration
- Resource limit exceeded

**Solutions:**

1. **Read the error message:**
   - It explains what went wrong
   - It suggests recovery options
   - It provides next steps

2. **Follow the recovery options:**

   ```
   RECOVERY OPTIONS:
   1. Delete the existing file: rm migrations/2024_01_15_create_users_table.sql
   2. Retry the workflow: wst entity add my-api --name User --force
   3. Use a different name: wst entity add my-api --name User2
   ```

3. **Fix the underlying issue:**
   - Delete conflicting files
   - Fix permissions
   - Install missing dependencies
   - Update configuration

4. **Retry the workflow:**

   ```bash
   # After fixing the issue, retry
   wst entity add my-api --name User
   ```

---

### Issue: Can't Find a Command

**Symptoms:**

- "command not found" error
- Command doesn't appear in help
- Unsure of correct syntax

**Causes:**

- Typo in command name
- Command doesn't exist
- Tool not installed
- Wrong tool version

**Solutions:**

1. **Check available commands:**

   ```bash
   # Show all commands
   wst --help
   
   # Show help for a specific command
   wst entity --help
   ```

2. **Check spelling:**

   ```bash
   # Wrong
   wst entitty add my-api
   
   # Correct
   wst entity add my-api
   ```

3. **Check tool version:**

   ```bash
   # Show version
   wst --version
   
   # Update if needed
   cargo install --path automation/
   ```

4. **Check installation:**

   ```bash
   # Verify wst is in PATH
   which wst
   
   # If not found, reinstall
   cargo install --path automation/
   ```

---

### Issue: Permission Denied

**Symptoms:**

- "permission denied" error
- Can't write to directory
- Can't create files

**Causes:**

- Insufficient file permissions
- Directory is read-only
- Running as wrong user
- File is locked by another process

**Solutions:**

1. **Check permissions:**

   ```bash
   # Check directory permissions
   ls -la projects/
   
   # Check file permissions
   ls -la projects/my-api/
   ```

2. **Fix permissions:**

   ```bash
   # Make directory writable
   chmod 755 projects/
   
   # Make file writable
   chmod 644 projects/my-api/file.txt
   ```

3. **Check if file is locked:**

   ```bash
   # On Linux/Mac
   lsof projects/my-api/file.txt
   
   # On Windows
   tasklist | findstr wst
   ```

4. **Run with appropriate privileges:**

   ```bash
   # If needed, run with sudo (use with caution)
   sudo wst entity add my-api
   ```

---

## Validation Error Messages

### Error: Invalid Project Name

**Message:**

```
✗ Invalid project name
Error: Project names must use kebab-case (lowercase letters, numbers, hyphens)
Example: my-api, web-app, backend-service
```

**Causes:**

- Contains uppercase letters
- Contains underscores
- Contains spaces
- Contains special characters

**Solutions:**

```
# Bad examples
MyProject          # Contains uppercase
my_project         # Contains underscore
my project         # Contains space
my-project!        # Contains special character

# Good examples
my-project
web-app
backend-service
my-api-v2
```

---

### Error: Invalid Entity Name

**Message:**

```
✗ Invalid entity name
Error: Entity names must use PascalCase (uppercase first letter, no spaces)
Example: User, Order, Product
```

**Causes:**

- Starts with lowercase letter
- Contains spaces
- Contains special characters
- Contains underscores

**Solutions:**

```
# Bad examples
user               # Starts with lowercase
User Name          # Contains space
user_entity        # Contains underscore
user-entity        # Contains hyphen

# Good examples
User
Order
Product
UserAccount
OrderItem
```

---

### Error: Invalid Email Format

**Message:**

```
✗ Invalid email format
Error: Email must be a valid email address
Example: user@example.com
```

**Causes:**

- Missing @ symbol
- Missing domain
- Invalid characters
- Spaces in email

**Solutions:**

```
# Bad examples
user               # Missing @ and domain
user@              # Missing domain
user@.com          # Missing domain name
user @example.com  # Contains space

# Good examples
user@example.com
john.doe@company.co.uk
admin+test@example.com
```

---

### Error: Invalid URL Format

**Message:**

```
✗ Invalid URL format
Error: URL must be a valid URL
Example: https://example.com
```

**Causes:**

- Missing protocol (http:// or https://)
- Invalid characters
- Spaces in URL
- Incomplete URL

**Solutions:**

```
# Bad examples
example.com        # Missing protocol
http://            # Missing domain
http://example     # Missing TLD
http://exam ple    # Contains space

# Good examples
https://example.com
http://localhost:3000
https://github.com/user/repo
```

---

### Error: Invalid File Path

**Message:**

```
✗ Invalid file path
Error: File path must be a valid path
Example: src/services/user.service.ts
```

**Causes:**

- Invalid characters
- Non-existent parent directory
- Spaces without escaping
- Invalid path syntax

**Solutions:**

```
# Bad examples
src/services/user service.ts    # Contains space
src/services/user@service.ts    # Contains invalid character
/invalid/path/file.ts           # Parent directory doesn't exist

# Good examples
src/services/user.service.ts
./config/app.yaml
migrations/2024_01_15_create_users.sql
```

---

### Error: Value Not in Allowed List

**Message:**

```
✗ Invalid technology
Error: Technology must be one of: rust-axum, typescript-nestjs, python-fastapi, go-gin, kotlin-spring-boot
Example: rust-axum
```

**Causes:**

- Selected value not in allowed list
- Typo in value
- Case mismatch

**Solutions:**

```
# Bad examples
rust-axium         # Typo (axium instead of axum)
Rust-Axum          # Wrong case
typescript          # Incomplete

# Good examples
rust-axum
typescript-nestjs
python-fastapi
go-gin
kotlin-spring-boot
```

---

### Error: Value Out of Range

**Message:**

```
✗ Invalid port number
Error: Port must be between 1000 and 65535
Example: 3000
```

**Causes:**

- Number too small
- Number too large
- Not a number

**Solutions:**

```
# Bad examples
80                 # Too small (< 1000)
99999              # Too large (> 65535)
abc                # Not a number

# Good examples
3000
8000
5432
```

---

### Error: String Too Short

**Message:**

```
✗ Invalid project name
Error: Project name must be at least 1 character
Example: my-api
```

**Causes:**

- Empty input
- Only whitespace
- Too few characters

**Solutions:**

```
# Bad examples
                   # Empty
   (spaces only)   # Only whitespace
a                  # Too short (if min > 1)

# Good examples
my-api
web-app
backend-service
```

---

### Error: String Too Long

**Message:**

```
✗ Invalid project name
Error: Project name must be at most 50 characters
Example: my-api
```

**Causes:**

- Too many characters
- Exceeds maximum length

**Solutions:**

```
# Bad example (51 characters)
this-is-a-very-long-project-name-that-exceeds-limit

# Good example (50 characters or less)
this-is-a-long-project-name-within-limit
```

---

## Workflow Execution Errors

### Error: File Already Exists

**Message:**

```
✗ Step 4: Creating database migration
Error: Migration file already exists at migrations/2024_01_15_create_users_table.sql

This can happen if:
• The entity was already created previously
• A migration with the same name exists
• The migration directory has conflicting files
```

**Solutions:**

1. **Delete the existing file:**

   ```bash
   rm migrations/2024_01_15_create_users_table.sql
   ```

2. **Use a different name:**

   ```bash
   wst entity add my-api --name User2
   ```

3. **Use --force to overwrite:**

   ```bash
   wst entity add my-api --name User --force
   ```

---

### Error: Permission Denied

**Message:**

```
✗ Step 2: Creating entity definition
Error: Permission denied: Cannot write to src/entities/user.entity.ts

This can happen if:
• You don't have write permissions to the directory
• The file is read-only
• The directory is owned by another user
```

**Solutions:**

1. **Fix directory permissions:**

   ```bash
   chmod 755 src/entities/
   ```

2. **Fix file permissions:**

   ```bash
   chmod 644 src/entities/user.entity.ts
   ```

3. **Check file ownership:**

   ```bash
   ls -la src/entities/
   ```

---

### Error: Dependency Not Found

**Message:**

```
✗ Step 3: Generating CRUD endpoints
Error: Required dependency not found: typescript

This can happen if:
• TypeScript is not installed
• Node modules are not installed
• Wrong Node version
```

**Solutions:**

1. **Install dependencies:**

   ```bash
   npm install
   ```

2. **Check installation:**

   ```bash
   npm list typescript
   ```

3. **Reinstall if needed:**

   ```bash
   rm -rf node_modules package-lock.json
   npm install
   ```

---

### Error: Command Not Found

**Message:**

```
✗ Step 2: Creating entity definition
Error: Command not found: create_entity

This can happen if:
• The command is not registered
• The command name is misspelled
• The tool is not properly installed
```

**Solutions:**

1. **Check available commands:**

   ```bash
   wst --help
   ```

2. **Verify command name:**

   ```bash
   wst entity --help
   ```

3. **Reinstall tool:**

   ```bash
   cargo install --path automation/
   ```

---

### Error: Timeout

**Message:**

```
✗ Step 5: Running tests
Error: Operation timed out after 60 seconds

This can happen if:
• The operation is taking longer than expected
• The system is under heavy load
• There's a network connectivity issue
```

**Solutions:**

1. **Wait longer:**
   - Some operations legitimately take time
   - Try again with more patience

2. **Check system resources:**

   ```bash
   # Check CPU and memory
   top
   
   # Check disk space
   df -h
   ```

3. **Increase timeout:**
   - Edit the workflow definition
   - Increase the timeout value
   - Retry the workflow

4. **Check network:**

   ```bash
   # Test connectivity
   ping example.com
   ```

---

## Input Handling Issues

### Issue: Input Not Being Accepted

**Symptoms:**

- Typed input doesn't appear
- Pressing Enter doesn't work
- Cursor doesn't move

**Causes:**

- Terminal input buffering issue
- Terminal not in raw mode
- Input stream redirected
- Terminal encoding issue

**Solutions:**

1. **Try pressing Enter:**

   ```bash
   # Sometimes input is buffered
   # Press Enter to submit
   ```

2. **Try Ctrl+C to cancel:**

   ```bash
   # If stuck, cancel and retry
   Ctrl+C
   ```

3. **Check terminal settings:**

   ```bash
   # Reset terminal
   reset
   
   # Try again
   wst entity add my-api
   ```

4. **Use non-interactive mode:**

   ```bash
   # Specify all parameters to avoid prompts
   wst entity add my-api --name User
   ```

---

### Issue: Special Characters Not Accepted

**Symptoms:**

- Can't type certain characters
- Characters appear as gibberish
- Validation fails for valid input

**Causes:**

- Terminal encoding issue
- Keyboard layout issue
- Character not allowed by validation
- Terminal doesn't support character

**Solutions:**

1. **Check terminal encoding:**

   ```bash
   # Check current encoding
   echo $LANG
   
   # Set to UTF-8
   export LANG=en_US.UTF-8
   ```

2. **Use ASCII characters:**
   - Stick to letters, numbers, hyphens
   - Avoid special characters
   - Use underscores instead of spaces

3. **Check validation rules:**
   - Some characters may not be allowed
   - Use only allowed characters
   - See validation error message for details

---

### Issue: Multiline Input Not Working

**Symptoms:**

- Can't enter multiple lines
- Pressing Enter submits instead of creating new line
- Ctrl+D doesn't work

**Causes:**

- Terminal not in multiline mode
- Wrong key combination
- Terminal doesn't support multiline input

**Solutions:**

1. **Use correct key combination:**

   ```bash
   # On Linux/Mac: Ctrl+D to finish
   # On Windows: Ctrl+Z then Enter to finish
   ```

2. **Try alternative approach:**

   ```bash
   # Use single-line input instead
   # Or use non-interactive mode with file input
   ```

3. **Check terminal settings:**

   ```bash
   # Reset terminal
   reset
   
   # Try again
   ```

---

## Progress and Summary Issues

### Issue: Progress Not Updating

**Symptoms:**

- Progress bar doesn't move
- No status updates
- Appears to be stuck

**Causes:**

- Long-running operation
- Progress reporting disabled
- Terminal doesn't support progress display
- Output buffering issue

**Solutions:**

1. **Wait longer:**
   - Some operations take time
   - Progress updates may be infrequent

2. **Use verbose mode:**

   ```bash
   # Show more detailed output
   wst entity add my-api --verbose
   ```

3. **Check terminal:**

   ```bash
   # Some terminals don't support progress bars
   # Try a different terminal
   ```

---

### Issue: Summary Not Displayed

**Symptoms:**

- Workflow completes but no summary shown
- Summary appears incomplete
- Summary is cut off

**Causes:**

- Terminal too small
- Output buffering issue
- Summary generation failed
- Terminal doesn't support formatting

**Solutions:**

1. **Resize terminal:**

   ```bash
   # Make terminal larger
   # Try again
   ```

2. **Check terminal output:**

   ```bash
   # Scroll up to see full output
   # Or redirect to file
   wst entity add my-api > output.txt 2>&1
   ```

3. **Use non-interactive mode:**

   ```bash
   # Specify all parameters
   wst entity add my-api --name User
   ```

---

## Recovery Procedures

### Procedure: Recover from Failed Workflow

**Steps:**

1. **Read the error message:**
   - Understand what went wrong
   - Note the recovery options

2. **Fix the underlying issue:**
   - Delete conflicting files
   - Fix permissions
   - Install missing dependencies
   - Update configuration

3. **Verify the fix:**

   ```bash
   # Check that the issue is resolved
   ls -la projects/my-api/
   ```

4. **Retry the workflow:**

   ```bash
   # Run the workflow again
   wst entity add my-api --name User
   ```

5. **Verify success:**
   - Check the summary
   - Verify all steps completed
   - Check generated files

---

### Procedure: Recover from Stuck Workflow

**Steps:**

1. **Cancel the workflow:**

   ```bash
   Ctrl+C
   ```

2. **Check system status:**

   ```bash
   # Check processes
   ps aux | grep wst
   
   # Check resources
   top
   ```

3. **Clean up:**

   ```bash
   # Kill any stuck processes
   pkill -f wst
   
   # Remove temporary files
   rm -rf /tmp/wst-*
   ```

4. **Retry:**

   ```bash
   # Try the workflow again
   wst entity add my-api
   ```

---

### Procedure: Recover from Validation Loop

**Steps:**

1. **Read the error message carefully:**
   - Understand the validation rule
   - Note the example

2. **Use the example:**
   - Copy the example format
   - Replace with your values

3. **Try again:**

   ```bash
   ? Project name: my-api
   ✓ Valid
   ```

4. **If still failing:**
   - Try a simpler value
   - Check for typos
   - Use non-interactive mode

---

## Getting Help

### Getting Help for a Command

```bash
# Show help for a command
wst entity add --help

# Show help for a subcommand
wst entity --help

# Show general help
wst --help
```

### Checking Logs

```bash
# View recent logs
tail -f ~/.wst/logs/wst.log

# View logs for a specific date
cat ~/.wst/logs/wst-2024-01-15.log

# Search logs for errors
grep ERROR ~/.wst/logs/wst.log
```

### Reporting Issues

When reporting an issue, include:

1. **Command you ran:**

   ```bash
   wst entity add my-api --name User
   ```

2. **Error message:**

   ```
   ✗ Invalid entity name
   Error: Entity names must use PascalCase
   ```

3. **System information:**

   ```bash
   # Show version
   wst --version
   
   # Show OS
   uname -a
   ```

4. **Steps to reproduce:**
   - What you did
   - What happened
   - What you expected

---

### Useful Commands for Debugging

```bash
# Show version
wst --version

# Show help
wst --help

# Show detailed help
wst entity add --help

# Run with verbose output
wst entity add my-api --verbose

# Check logs
tail -f ~/.wst/logs/wst.log

# Check system resources
top

# Check disk space
df -h

# Check file permissions
ls -la projects/

# Check if command exists
which wst

# Check PATH
echo $PATH
```

---

## See Also

- [User Guide](m6-interactive-workflows-user-guide.md)
- [Workflow Definition Guide](m6-interactive-workflows-definition-guide.md)
- [CLI Commands Reference](cli-commands.md)
- [Error Codes Reference](error-codes.md)

</content>
