---
inclusion: always
---

# Command Output Logging

**Agent Hooks Available**:

- "Test Runner with Logging" - Automatic test execution with logging
- "Build with Logging" - Automatic build with logging

This document provides the rules for manual command logging or hook reference.

## Core Principle

**Commands with large outputs must be logged to files for easier analysis and searching.**

Never try to capture large outputs directly in the terminal. Always pipe or redirect to log files.

## Commands That Require Logging

### 1. Test Execution

**All test commands** produce large outputs with multiple test results:

```bash
# ❌ Wrong - output floods terminal
npm test

# ✅ Correct - log to file
npm test > test-results.log 2>&1

# ✅ Also correct - with timestamp
npm test > test-results-$(date +%Y%m%d-%H%M%S).log 2>&1
```

**Applies to:**

- `npm test`, `yarn test`, `pnpm test`
- `pytest`, `python -m pytest`
- `cargo test`
- `dotnet test`
- `go test ./...`
- `mvn test`, `gradle test`
- `jest`, `vitest`, `mocha`
- Any test runner command

### 2. Application Startup/Server Logs

**Development servers and application startup** produce continuous logs:

```bash
# ❌ Wrong - blocks terminal and hard to search
npm run dev

# ✅ Correct - use background process with logging
# (Use controlPwshProcess for long-running servers)
# For one-time startup checks:
npm run dev > dev-server.log 2>&1 &
```

**Applies to:**

- `npm run dev`, `npm start`
- `python manage.py runserver`
- `cargo run`
- `dotnet run`
- `go run main.go`
- `rails server`
- Any development server

**Note**: For actual development servers, use `controlPwshProcess` tool, then read logs with `getProcessOutput`.

### 3. Build Processes

**Build commands** produce verbose compilation output:

```bash
# ❌ Wrong
npm run build

# ✅ Correct
npm run build > build.log 2>&1
```

**Applies to:**

- `npm run build`, `yarn build`
- `webpack`, `vite build`, `rollup`
- `tsc` (TypeScript compiler)
- `cargo build`
- `dotnet build`
- `go build`
- `mvn package`, `gradle build`
- `make`

### 4. Linting and Type Checking

**Linters and type checkers** can produce many warnings/errors:

```bash
# ❌ Wrong
eslint .

# ✅ Correct
eslint . > lint-results.log 2>&1
```

**Applies to:**

- `eslint`, `tslint`
- `pylint`, `flake8`, `mypy`
- `cargo clippy`
- `rubocop`
- `tsc --noEmit` (type checking only)

**Exception**: Use `getDiagnostics` tool instead when checking specific files for errors.

### 5. Dependency Installation

**Package installation** produces verbose output:

```bash
# ❌ Wrong
npm install

# ✅ Correct
npm install > install.log 2>&1
```

**Applies to:**

- `npm install`, `yarn install`, `pnpm install`
- `pip install -r requirements.txt`
- `cargo build` (first time, downloads deps)
- `dotnet restore`
- `go mod download`
- `bundle install`

### 6. Database Migrations

**Migration commands** show detailed SQL and status:

```bash
# ❌ Wrong
npm run migrate

# ✅ Correct
npm run migrate > migration.log 2>&1
```

**Applies to:**

- `npm run migrate`, `yarn migrate`
- `python manage.py migrate`
- `rails db:migrate`
- `dotnet ef database update`
- Any ORM migration command

### 7. Code Generation

**Generators** produce lists of created files:

```bash
# ❌ Wrong
npm run generate:api

# ✅ Correct
npm run generate:api > generation.log 2>&1
```

**Applies to:**

- API generators
- Schema generators
- Scaffold commands
- Code generation tools

### 8. Git Operations (Large Repos)

**Git commands in large repos** can be verbose:

```bash
# ❌ Wrong (for large diffs)
git diff

# ✅ Correct
git diff > changes.log 2>&1
```

**Applies to:**

- `git log` (with many commits)
- `git diff` (large changes)
- `git status` (many files)

### 9. Search Operations

**Searching large codebases** produces many results:

```bash
# ❌ Wrong
grep -r "pattern" .

# ✅ Correct
grep -r "pattern" . > search-results.log 2>&1
```

**Note**: Use `grepSearch` tool instead, which handles output automatically.

### 10. Performance Profiling

**Profilers and benchmarks** produce detailed metrics:

```bash
# ❌ Wrong
npm run benchmark

# ✅ Correct
npm run benchmark > benchmark-results.log 2>&1
```

## Log File Organization

### Location

Store logs in a dedicated directory:

```
projects/<project-name>/
  └── logs/
      ├── test-results-20241115-143022.log
      ├── build.log
      ├── dev-server.log
      └── migration.log
```

Add `logs/` to `.gitignore`:

```gitignore
# Log files
logs/
*.log
```

### Naming Convention

Use descriptive names with timestamps for repeated operations:

- **One-time logs**: `build.log`, `install.log`
- **Repeated logs**: `test-results-YYYYMMDD-HHMMSS.log`
- **Continuous logs**: `dev-server.log` (overwrite each time)

## Windows-Specific Syntax

On Windows with CMD shell, use:

```cmd
REM Redirect both stdout and stderr
npm test > test-results.log 2>&1

REM Append to existing log
npm test >> test-results.log 2>&1
```

On Windows with PowerShell, use:

```powershell
# Redirect both streams
npm test *> test-results.log

# Append to existing log
npm test *>> test-results.log
```

## After Logging

Once logged, you can:

1. **Read the log file** with `readFile` tool
2. **Search the log** with `grepSearch` tool
3. **Analyze specific sections** by reading line ranges
4. **Share relevant excerpts** with the user

## Example Workflow

```bash
# 1. Run tests with logging
npm test > logs/test-results.log 2>&1

# 2. Check if tests passed
echo $? # Exit code: 0 = success, non-zero = failure

# 3. Read the log to analyze failures
# Use readFile tool: logs/test-results.log

# 4. Search for specific errors
# Use grepSearch tool: query="FAIL" includePattern="logs/*.log"
```

## Benefits

- **Easier analysis**: Search and filter large outputs
- **Persistent record**: Logs remain after command completes
- **Better debugging**: Can review logs multiple times
- **Reduced noise**: Terminal stays clean
- **Searchable history**: Track changes over time

## When NOT to Log

Don't log for:

- ✅ Simple commands with minimal output (`ls`, `pwd`, `echo`)
- ✅ Commands where you need real-time interaction
- ✅ Quick checks with expected small output
- ✅ Commands using Kiro tools (`getDiagnostics`, `grepSearch`, etc.)

## Summary

**Always log to files when running:**

- Tests
- Builds
- Linters (bulk operations)
- Installations
- Migrations
- Generators
- Large git operations
- Search operations (or use `grepSearch`)
- Benchmarks/profiling

**Then analyze the log files** using Kiro's file reading and search tools.
