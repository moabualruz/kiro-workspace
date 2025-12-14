# Release Artifacts Troubleshooting Guide

## Common Issues and Solutions

### Tag Creation Issues

#### Error: "Tag already exists"

**Symptoms:**
```
Error: Tag v1.2.3 already exists
```

**Causes:**
- Tag was already created in a previous release attempt
- Tag exists locally but not on remote
- Attempting to create a tag that already exists

**Solutions:**

1. **Delete local tag and try again:**
   ```bash
   git tag -d v1.2.3
   wst release create-tag
   ```

2. **Delete both local and remote tags:**
   ```bash
   git tag -d v1.2.3
   git push origin :refs/tags/v1.2.3
   wst release create-tag
   ```

3. **Use a different version:**
   - Update `Cargo.toml` with a new version number
   - Commit the change
   - Try again

#### Error: "Version mismatch"

**Symptoms:**
```
Error: Version mismatch - expected 1.2.3, found 1.2.2
```

**Causes:**
- `Cargo.toml` version doesn't match the version being tagged
- Version in `Cargo.toml` wasn't updated before running release

**Solutions:**

1. **Update Cargo.toml:**
   ```toml
   [package]
   version = "1.2.3"
   ```

2. **Commit the change:**
   ```bash
   git add Cargo.toml
   git commit -m "Bump version to 1.2.3"
   ```

3. **Try again:**
   ```bash
   wst release create-tag
   ```

#### Error: "Permission denied" when pushing tag

**Symptoms:**
```
Error: Permission denied (publickey)
```

**Causes:**
- SSH key not configured
- No push access to remote repository
- SSH agent not running

**Solutions:**

1. **Check SSH configuration:**
   ```bash
   ssh -T git@github.com
   ```

2. **Add SSH key to agent:**
   ```bash
   ssh-add ~/.ssh/id_rsa
   ```

3. **Use HTTPS instead of SSH:**
   ```bash
   git remote set-url origin https://github.com/user/repo.git
   ```

4. **Verify push access:**
   ```bash
   git push origin main
   ```

### Release Notes Generation Issues

#### Error: "No commits found"

**Symptoms:**
```
Error: No commits found between v1.2.2 and v1.2.3
```

**Causes:**
- No commits exist between the two tags
- Previous tag doesn't exist
- Commits were made but not pushed

**Solutions:**

1. **Check commit history:**
   ```bash
   git log --oneline v1.2.2..HEAD
   ```

2. **If no commits, make some:**
   ```bash
   echo "# Changes" >> README.md
   git add README.md
   git commit -m "feat: Update documentation"
   ```

3. **If previous tag doesn't exist, create it:**
   ```bash
   git tag v1.2.2
   git push origin v1.2.2
   ```

#### Error: "Previous tag not found"

**Symptoms:**
```
Error: Previous tag not found
```

**Causes:**
- This is the first release (no previous tag exists)
- Previous tag was deleted
- Tag naming convention is inconsistent

**Solutions:**

1. **For first release, this is expected:**
   - The system will generate notes from all commits
   - This is normal behavior

2. **If tag was deleted, recreate it:**
   ```bash
   git tag v1.2.2 <commit-hash>
   git push origin v1.2.2
   ```

3. **Check existing tags:**
   ```bash
   git tag -l
   ```

#### Release notes are empty or incomplete

**Symptoms:**
- Generated `RELEASE_NOTES.md` has no features or bug fixes
- All commits appear in "Other" category
- Issue links not appearing

**Causes:**
- Commit messages don't follow conventional commit format
- Issue references not included in commit messages
- Commits were made before tag was created

**Solutions:**

1. **Use conventional commit format:**
   ```
   feat: Add new feature
   fix: Fix a bug
   docs: Update documentation
   breaking: Breaking change
   ```

2. **Include issue references:**
   ```
   feat: Add new feature (fixes #123)
   fix: Fix bug reported in #456
   ```

3. **Amend commit messages:**
   ```bash
   git log --oneline
   git rebase -i HEAD~5
   # Edit commit messages to follow format
   ```

4. **Manually edit RELEASE_NOTES.md:**
   - Review generated file
   - Add context or clarifications
   - Reorganize sections as needed

### Binary Building Issues

#### Error: "Build failed"

**Symptoms:**
```
Error: Binary build failed for Linux x86_64: compilation failed
```

**Causes:**
- Code doesn't compile
- Dependencies are missing
- Rust toolchain is outdated
- Cross-compilation targets not installed

**Solutions:**

1. **Test compilation locally:**
   ```bash
   cargo build --release
   ```

2. **Fix compilation errors:**
   - Review error messages
   - Update dependencies if needed
   - Fix code issues

3. **Install missing targets:**
   ```bash
   rustup target add x86_64-unknown-linux-musl
   rustup target add aarch64-apple-darwin
   rustup target add x86_64-pc-windows-gnu
   ```

4. **Update Rust toolchain:**
   ```bash
   rustup update
   ```

5. **Clean build artifacts:**
   ```bash
   cargo clean
   cargo build --release
   ```

#### Error: "Cross-compilation failed"

**Symptoms:**
```
Error: Cross-compilation to x86_64-unknown-linux-musl failed
```

**Causes:**
- Cross-compilation tools not installed
- Target triple not recognized
- Incompatible dependencies

**Solutions:**

1. **Install cross-compilation tools:**
   ```bash
   # For Linux targets
   rustup target add x86_64-unknown-linux-musl
   
   # For macOS targets
   rustup target add x86_64-apple-darwin
   rustup target add aarch64-apple-darwin
   
   # For Windows targets
   rustup target add x86_64-pc-windows-gnu
   ```

2. **Install system dependencies:**
   ```bash
   # Ubuntu/Debian
   sudo apt-get install musl-tools
   
   # macOS
   brew install mingw-w64
   ```

3. **Use cross tool:**
   ```bash
   cargo install cross
   cross build --release --target x86_64-unknown-linux-musl
   ```

#### Error: "Disk space error"

**Symptoms:**
```
Error: No space left on device
```

**Causes:**
- Insufficient disk space for builds
- Build artifacts taking up space
- Multiple build targets accumulating

**Solutions:**

1. **Check disk space:**
   ```bash
   df -h
   ```

2. **Clean build artifacts:**
   ```bash
   cargo clean
   ```

3. **Remove old binaries:**
   ```bash
   rm -rf target/release/
   ```

4. **Free up space:**
   - Delete unnecessary files
   - Archive old builds
   - Expand disk if needed

#### Binaries are too large

**Symptoms:**
- Binary size is larger than expected
- Binary contains debug symbols
- Binary is not optimized

**Solutions:**

1. **Verify release profile:**
   ```toml
   [profile.release]
   opt-level = 3
   lto = true
   codegen-units = 1
   strip = true
   ```

2. **Strip debug symbols:**
   ```bash
   strip target/release/wst
   ```

3. **Use UPX compression (optional):**
   ```bash
   upx --best --lzma target/release/wst
   ```

4. **Check for unnecessary dependencies:**
   ```bash
   cargo tree
   ```

### Verification Issues

#### Error: "Verification failed"

**Symptoms:**
```
Error: Verification failed: Binary version check failed
```

**Causes:**
- Binary version output doesn't match release version
- Help text is missing
- Tests are failing
- Checksums don't match

**Solutions:**

1. **Check binary version output:**
   ```bash
   ./target/release/wst --version
   ```
   Should output: `wst 1.2.3`

2. **Check help text:**
   ```bash
   ./target/release/wst --help
   ```
   Should display usage information

3. **Run tests:**
   ```bash
   cargo test --release
   ```
   All tests should pass

4. **Verify checksums:**
   ```bash
   sha256sum -c SHA256SUMS
   ```
   All checksums should match

#### Error: "Binary version mismatch"

**Symptoms:**
```
Error: Binary version check failed - expected 1.2.3, got 1.2.2
```

**Causes:**
- Binary was built from old code
- Version wasn't updated in code
- Binary is from previous build

**Solutions:**

1. **Rebuild binaries:**
   ```bash
   cargo clean
   wst release prepare-binaries
   ```

2. **Update version in code:**
   - Check where version is defined
   - Update to match Cargo.toml
   - Rebuild

3. **Verify Cargo.toml version:**
   ```bash
   grep "^version" Cargo.toml
   ```

#### Error: "Help text missing"

**Symptoms:**
```
Error: Help text check failed - no help text found
```

**Causes:**
- `--help` flag not implemented
- Help text is empty
- Binary crashed when running `--help`

**Solutions:**

1. **Test help flag:**
   ```bash
   ./target/release/wst --help
   ```

2. **Implement help text:**
   - Add `--help` flag to CLI
   - Provide usage information
   - Include available commands

3. **Rebuild and test:**
   ```bash
   cargo build --release
   ./target/release/wst --help
   ```

#### Error: "Tests failing"

**Symptoms:**
```
Error: Test suite check failed - 3 tests failed
```

**Causes:**
- Code changes broke tests
- Tests are flaky
- Test environment not set up correctly

**Solutions:**

1. **Run tests locally:**
   ```bash
   cargo test --release
   ```

2. **Fix failing tests:**
   - Review test output
   - Fix code or test as appropriate
   - Ensure all tests pass

3. **Run tests again:**
   ```bash
   cargo test --release
   ```

#### Error: "Checksum mismatch"

**Symptoms:**
```
Error: Checksum verification failed - SHA256 mismatch
```

**Causes:**
- Binary was modified after checksum generation
- Checksum file is corrupted
- Wrong binary being verified

**Solutions:**

1. **Regenerate checksums:**
   ```bash
   sha256sum target/release/wst-* > SHA256SUMS
   ```

2. **Verify checksums:**
   ```bash
   sha256sum -c SHA256SUMS
   ```

3. **Rebuild binaries:**
   ```bash
   cargo clean
   wst release prepare-binaries
   ```

### General Issues

#### Error: "Repository not clean"

**Symptoms:**
```
Error: Repository has uncommitted changes
```

**Causes:**
- Uncommitted changes in working directory
- Untracked files
- Staged but not committed changes

**Solutions:**

1. **Check status:**
   ```bash
   git status
   ```

2. **Commit changes:**
   ```bash
   git add .
   git commit -m "Your commit message"
   ```

3. **Or stash changes:**
   ```bash
   git stash
   ```

4. **Try again:**
   ```bash
   wst release full
   ```

#### Error: "Cargo.toml not found"

**Symptoms:**
```
Error: Cargo.toml not found
```

**Causes:**
- Running from wrong directory
- Cargo.toml was deleted
- Not in a Rust project

**Solutions:**

1. **Check current directory:**
   ```bash
   pwd
   ls -la Cargo.toml
   ```

2. **Navigate to project root:**
   ```bash
   cd /path/to/project
   ```

3. **Verify Cargo.toml exists:**
   ```bash
   cat Cargo.toml
   ```

#### Error: "Git not initialized"

**Symptoms:**
```
Error: Not a git repository
```

**Causes:**
- Directory is not a Git repository
- `.git` directory was deleted
- Running from wrong directory

**Solutions:**

1. **Initialize Git:**
   ```bash
   git init
   git add .
   git commit -m "Initial commit"
   ```

2. **Add remote:**
   ```bash
   git remote add origin https://github.com/user/repo.git
   ```

3. **Try again:**
   ```bash
   wst release full
   ```

## Debugging Tips

### Enable verbose logging

Set environment variable for more detailed output:

```bash
RUST_LOG=debug wst release full
```

### Check release logs

Review operation logs:

```bash
cat .release/operations.log
```

### Inspect generated files

Review generated artifacts:

```bash
cat RELEASE_NOTES.md
cat VERIFICATION_REPORT.md
cat SHA256SUMS
```

### Test individual steps

Run each step separately to isolate issues:

```bash
wst release create-tag
wst release generate-notes
wst release prepare-binaries
wst release verify
```

### Rollback changes

If something goes wrong, you can rollback:

```bash
# Delete local tag
git tag -d v1.2.3

# Delete remote tag
git push origin :refs/tags/v1.2.3

# Delete generated files
rm RELEASE_NOTES.md VERIFICATION_REPORT.md SHA256SUMS
```

## Getting Help

If you encounter issues not covered here:

1. **Check the logs:**
   ```bash
   cat .release/operations.log
   ```

2. **Review error messages carefully** - they often contain helpful hints

3. **Check the API reference:**
   - [Release Artifacts API Reference](./release-artifacts-api-reference.md)

4. **Review the user guide:**
   - [Release Artifacts User Guide](./release-artifacts-user-guide.md)

5. **Check Git status:**
   ```bash
   git status
   git log --oneline -10
   ```

6. **Test components individually:**
   - Test Git operations: `git tag -l`
   - Test Cargo: `cargo build --release`
   - Test binaries: `./target/release/wst --version`

## See Also

- [Release Artifacts User Guide](./release-artifacts-user-guide.md)
- [Release Artifacts API Reference](./release-artifacts-api-reference.md)
- [Semantic Versioning](https://semver.org/)
- [Conventional Commits](https://www.conventionalcommits.org/)
- [Git Documentation](https://git-scm.com/doc)
- [Cargo Documentation](https://doc.rust-lang.org/cargo/)
