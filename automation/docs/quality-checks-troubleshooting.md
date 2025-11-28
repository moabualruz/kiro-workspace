# Quality Checks Troubleshooting Guide

## Common Issues and Solutions

### Formatting Check Issues

#### Issue: "File not formatted according to rustfmt standards"

**Problem**: Formatting check fails because code doesn't match rustfmt standards

**Symptoms**:
```
Formatting: ✗ FAILED
  [error] src/main.rs: File not formatted
      → Run 'rustfmt src/main.rs' to fix formatting
```

**Solutions**:

1. **Fix formatting automatically**:
   ```bash
   # Fix single file
   rustfmt src/main.rs
   
   # Fix all files
   cargo fmt --all
   ```

2. **Check formatting without fixing**:
   ```bash
   cargo fmt --all -- --check
   ```

3. **Verify rustfmt is installed**:
   ```bash
   rustfmt --version
   
   # If not installed
   rustup component add rustfmt
   ```

4. **Check rustfmt configuration**:
   - Look for `rustfmt.toml` or `.rustfmt.toml` in project root
   - Verify configuration is valid
   - See [rustfmt documentation](https://rust-lang.github.io/rustfmt/) for options

#### Issue: "rustfmt: command not found"

**Problem**: rustfmt is not installed or not in PATH

**Solutions**:

1. **Install rustfmt**:
   ```bash
   rustup component add rustfmt
   ```

2. **Verify installation**:
   ```bash
   rustfmt --version
   ```

3. **Check PATH**:
   ```bash
   which rustfmt
   echo $PATH
   ```

4. **Use full path**:
   ```bash
   ~/.cargo/bin/rustfmt src/main.rs
   ```

---

### Linting Check Issues

#### Issue: "unnecessary clone" or other clippy warnings

**Problem**: Clippy detects code quality issues

**Symptoms**:
```
Linting: ✗ FAILED
  ⚠ src/main.rs:42:10: unnecessary clone
      → Remove unnecessary clone to improve performance
```

**Solutions**:

1. **Fix automatically**:
   ```bash
   cargo clippy --fix
   ```

2. **Fix manually**:
   - Read the warning message carefully
   - Understand what the issue is
   - Apply the suggested fix
   - Re-run checks

3. **Suppress with justification** (if necessary):
   ```rust
   #[allow(clippy::unnecessary_clone)]
   let cloned = original.clone();  // Justification: needed for specific reason
   ```

4. **Verify clippy is installed**:
   ```bash
   cargo clippy --version
   
   # If not installed
   rustup component add clippy
   ```

#### Issue: "clippy: command not found"

**Problem**: Clippy is not installed

**Solutions**:

1. **Install clippy**:
   ```bash
   rustup component add clippy
   ```

2. **Verify installation**:
   ```bash
   cargo clippy --version
   ```

#### Issue: "error: could not compile `workspace-tools`"

**Problem**: Clippy fails because code doesn't compile

**Solutions**:

1. **Fix compilation errors first** (see Compilation Check Issues)
2. **Run compilation check first**:
   ```bash
   cargo check --all-targets --all-features
   ```
3. **Fix errors, then re-run linting**:
   ```bash
   cargo clippy --all-targets --all-features -- -D warnings
   ```

#### Issue: "warning: unused variable" or similar

**Problem**: Clippy detects unused code

**Solutions**:

1. **Remove unused code**:
   ```rust
   // Before
   let unused_var = 42;
   
   // After
   // (remove the line)
   ```

2. **Use the variable**:
   ```rust
   // Before
   let unused_var = 42;
   
   // After
   println!("{}", unused_var);
   ```

3. **Suppress if intentional**:
   ```rust
   #[allow(dead_code)]
   let intentionally_unused = 42;
   ```

---

### Compilation Check Issues

#### Issue: "cannot find function `foo` in this scope"

**Problem**: Function is not defined or not imported

**Symptoms**:
```
Compilation: ✗ FAILED
  [E0425] cannot find function `foo` in this scope at src/main.rs:15:8
      → Check function name spelling or ensure function is imported
```

**Solutions**:

1. **Check function name spelling**:
   ```rust
   // Before (wrong)
   foo();
   
   // After (correct)
   process_data();
   ```

2. **Import the function**:
   ```rust
   // Add import
   use crate::utils::process_data;
   
   // Or use full path
   crate::utils::process_data();
   ```

3. **Check function is public**:
   ```rust
   // Before (private)
   fn process_data() { }
   
   // After (public)
   pub fn process_data() { }
   ```

#### Issue: "mismatched types"

**Problem**: Type mismatch in code

**Symptoms**:
```
Compilation: ✗ FAILED
  [E0308] mismatched types at src/main.rs:20:5
      → Expected `String`, found `&str`
```

**Solutions**:

1. **Convert types**:
   ```rust
   // Before
   let s: String = "hello";
   
   // After
   let s: String = "hello".to_string();
   ```

2. **Use correct type**:
   ```rust
   // Before
   let s: String = "hello";
   
   // After
   let s: &str = "hello";
   ```

3. **Check function signature**:
   ```rust
   // Before
   fn process(s: String) { }
   process("hello");  // Error: &str, not String
   
   // After
   fn process(s: &str) { }
   process("hello");  // OK
   ```

#### Issue: "cargo: command not found"

**Problem**: Cargo is not installed or not in PATH

**Solutions**:

1. **Install Rust**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Verify installation**:
   ```bash
   cargo --version
   ```

3. **Check PATH**:
   ```bash
   which cargo
   echo $PATH
   ```

#### Issue: "error: could not compile `workspace-tools`"

**Problem**: Build fails with compilation errors

**Solutions**:

1. **Read error messages carefully**:
   - Note the file and line number
   - Understand the error type
   - Apply the suggested fix

2. **Check dependencies**:
   ```bash
   cargo tree
   cargo update
   ```

3. **Clean and rebuild**:
   ```bash
   cargo clean
   cargo check --all-targets --all-features
   ```

4. **Check Rust version**:
   ```bash
   rustc --version
   rustup update
   ```

---

### Security Audit Issues

#### Issue: "Vulnerability detected in dependency"

**Problem**: Known vulnerability found in a dependency

**Symptoms**:
```
Security: ✗ FAILED
  [error] openssl 0.10.0 (RUSTSEC-2021-0001): Buffer overflow in OpenSSL
      → Update to version 0.10.30 or later
```

**Solutions**:

1. **Update vulnerable dependency**:
   ```bash
   # Update all dependencies
   cargo update
   
   # Update specific dependency
   cargo update -p openssl
   ```

2. **Check for available updates**:
   ```bash
   cargo outdated
   ```

3. **Review advisory**:
   - Visit [RUSTSEC database](https://rustsec.org/)
   - Search for advisory ID (e.g., RUSTSEC-2021-0001)
   - Review details and remediation

4. **If no fix available**:
   - Document exception with justification
   - Plan upgrade path
   - Set reminder to check for updates

#### Issue: "cargo-audit: command not found"

**Problem**: cargo-audit is not installed

**Solutions**:

1. **Install cargo-audit**:
   ```bash
   cargo install cargo-audit
   ```

2. **Verify installation**:
   ```bash
   cargo audit --version
   ```

3. **Update cargo-audit**:
   ```bash
   cargo install --force cargo-audit
   ```

#### Issue: "Failed to fetch advisory database"

**Problem**: Cannot download vulnerability database

**Symptoms**:
```
Security: ✗ FAILED
  Failed to fetch advisory database
```

**Solutions**:

1. **Check internet connection**:
   ```bash
   ping rustsec.org
   ```

2. **Try again**:
   ```bash
   cargo audit
   ```

3. **Use offline database**:
   ```bash
   cargo audit --offline
   ```

4. **Update cargo-audit**:
   ```bash
   cargo install --force cargo-audit
   ```

---

### CLI Issues

#### Issue: "quality-checks: command not found"

**Problem**: Quality checks CLI is not available

**Solutions**:

1. **Build the binary**:
   ```bash
   cd automation
   cargo build --bin workspace-tools
   ```

2. **Use full command**:
   ```bash
   cargo run --bin workspace-tools -- quality-checks run
   ```

3. **Check binary exists**:
   ```bash
   ls -la target/debug/workspace-tools
   ```

#### Issue: "Invalid check type: foo"

**Problem**: Unknown check type specified

**Solutions**:

1. **Use valid check types**:
   ```bash
   # Valid
   cargo run --bin workspace-tools -- quality-checks run --check formatting
   cargo run --bin workspace-tools -- quality-checks run --check linting
   cargo run --bin workspace-tools -- quality-checks run --check compilation
   cargo run --bin workspace-tools -- quality-checks run --check security
   ```

2. **Use subcommands instead**:
   ```bash
   cargo run --bin workspace-tools -- quality-checks format
   cargo run --bin workspace-tools -- quality-checks lint
   cargo run --bin workspace-tools -- quality-checks compile
   cargo run --bin workspace-tools -- quality-checks audit
   ```

#### Issue: "Permission denied"

**Problem**: Cannot run checks due to permissions

**Solutions**:

1. **Fix directory permissions**:
   ```bash
   chmod -R u+rw .
   ```

2. **Run with appropriate permissions**:
   ```bash
   sudo cargo run --bin workspace-tools -- quality-checks run
   ```

3. **Check file ownership**:
   ```bash
   ls -la
   chown -R $USER:$USER .
   ```

---

### Performance Issues

#### Issue: "Checks are running slowly"

**Problem**: Quality checks take longer than expected

**Solutions**:

1. **Check system resources**:
   ```bash
   top
   free -h
   df -h
   ```

2. **Clean build artifacts**:
   ```bash
   cargo clean
   ```

3. **Run checks individually**:
   ```bash
   cargo run --bin workspace-tools -- quality-checks format
   cargo run --bin workspace-tools -- quality-checks lint
   cargo run --bin workspace-tools -- quality-checks compile
   cargo run --bin workspace-tools -- quality-checks audit
   ```

4. **Check for background processes**:
   ```bash
   ps aux | grep cargo
   ```

5. **Increase system resources**:
   - Close other applications
   - Increase available memory
   - Use faster storage (SSD)

---

### CI/CD Issues

#### Issue: "Workflow not triggering"

**Problem**: GitHub Actions workflow doesn't run

**Solutions**:

1. **Check workflow file**:
   - File should be in `.github/workflows/quality-checks.yml`
   - Verify YAML syntax is valid

2. **Check trigger conditions**:
   ```yaml
   on:
     pull_request:
       branches: [main, develop]
     push:
       branches: [main]
   ```

3. **Manually trigger workflow**:
   - Go to Actions tab
   - Select workflow
   - Click "Run workflow"

4. **Check workflow logs**:
   - Go to Actions tab
   - Click on workflow run
   - Review logs for errors

#### Issue: "Build fails in CI but passes locally"

**Problem**: Checks pass locally but fail in CI

**Solutions**:

1. **Match CI environment locally**:
   ```bash
   # Use same Rust version
   rustup install 1.70.0
   rustup default 1.70.0
   ```

2. **Run in Docker**:
   ```bash
   docker run --rm -v $(pwd):/workspace -w /workspace rust:latest \
     cargo run --bin workspace-tools -- quality-checks run
   ```

3. **Check for environment variables**:
   ```bash
   env | grep -i rust
   ```

4. **Review CI logs carefully**:
   - Look for specific error messages
   - Check for file permission issues
   - Verify all dependencies are available

---

## Getting Help

### Resources

- [Quality Checks Feature Overview](./quality-checks-feature-overview.md)
- [CLI Usage Guide](./quality-checks-cli-guide.md)
- [CI/CD Integration Guide](./quality-checks-cicd-guide.md)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Rustfmt Documentation](https://rust-lang.github.io/rustfmt/)
- [Clippy Documentation](https://doc.rust-lang.org/clippy/)
- [Cargo Documentation](https://doc.rust-lang.org/cargo/)

### Reporting Issues

If you encounter an issue not covered here:

1. **Gather information**:
   ```bash
   rustc --version
   cargo --version
   rustfmt --version
   cargo clippy --version
   cargo audit --version
   ```

2. **Run with verbose output**:
   ```bash
   cargo run --bin workspace-tools -- quality-checks run --verbose
   ```

3. **Check logs**:
   ```bash
   cargo run --bin workspace-tools -- quality-checks run --format json
   ```

4. **Report issue** with:
   - Error message
   - Steps to reproduce
   - System information
   - Relevant logs
