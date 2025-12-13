## Section 4: File Operations

This section covers requirements for file references, reading, writing, editing, and file watching.

---

### Requirement 11: File References with `@`

**User Story**: As a user, I want to reference files in my prompts using `@`, so that I can easily include file content without manual copying.

**Priority**: 🔴 High | **Crate**: ricecoder-files

**Acceptance Criteria**:

11.1. WHEN the user types `@`, THE system SHALL show file picker

- The system SHALL display file picker overlay
- The system SHALL show files in current directory
- The system SHALL show file tree with expand/collapse
- The system SHALL support fuzzy search filtering

11.2. WHEN the user selects a file, THE system SHALL include in message

- The system SHALL read file content
- The system SHALL include file path in message
- The system SHALL include file content in message
- The system SHALL show file reference indicator

11.3. WHEN multiple files are selected, THE system SHALL include all

- The system SHALL support multi-select
- The system SHALL include all selected files
- The system SHALL show file count indicator
- The system SHALL limit total file size (configurable)

11.4. WHEN a file is too large, THE system SHALL handle gracefully

- The system SHALL detect large files (> 1MB default)
- The system SHALL warn user about large file
- The system SHALL support partial file inclusion
- The system SHALL support line range selection

11.5. WHEN a binary file is selected, THE system SHALL handle appropriately

- The system SHALL detect binary files
- The system SHALL show binary file warning
- The system SHALL prevent binary file inclusion
- The system SHALL suggest alternative actions

---

### Requirement 15: File Reading Tool

**User Story**: As a user, I want the AI to read files accurately, so that it can understand my codebase.

**Priority**: 🔴 High | **Crate**: ricecoder-tools

**Acceptance Criteria**:

15.1. WHEN the file read tool is invoked, THE system SHALL read file content

- The system SHALL validate file path
- The system SHALL check file permissions
- The system SHALL read file content
- The system SHALL return content with metadata

15.2. WHEN reading files, THE system SHALL support line-based reading

- The system SHALL support offset parameter (start line)
- The system SHALL support limit parameter (line count)
- The system SHALL return line numbers with content
- The system SHALL handle line range validation

15.3. WHEN reading files, THE system SHALL detect file type

- The system SHALL detect text vs binary files
- The system SHALL detect file encoding
- The system SHALL detect programming language
- The system SHALL apply appropriate handling

15.4. WHEN reading fails, THE system SHALL handle errors

- The system SHALL handle file not found
- The system SHALL handle permission denied
- The system SHALL handle encoding errors
- The system SHALL return descriptive error messages

15.5. WHEN reading sensitive files, THE system SHALL enforce restrictions

- The system SHALL block .env files by default
- The system SHALL block files matching ignore patterns
- The system SHALL support allowlist configuration
- The system SHALL log blocked file access via ricecoder-logging

---

### Requirement 16: File Writing Tool

**User Story**: As a user, I want the AI to write files safely, so that my codebase is modified correctly.

**Priority**: 🔴 High | **Crate**: ricecoder-tools

**Acceptance Criteria**:

16.1. WHEN the file write tool is invoked, THE system SHALL write file content

- The system SHALL validate file path
- The system SHALL check write permissions
- The system SHALL write content atomically
- The system SHALL return write confirmation

16.2. WHEN writing files, THE system SHALL use atomic operations

- The system SHALL write to temporary file first
- The system SHALL rename temporary to target
- The system SHALL preserve file permissions
- The system SHALL handle atomic write failures

16.3. WHEN writing files, THE system SHALL create directories

- The system SHALL detect missing parent directories
- The system SHALL create directories recursively
- The system SHALL apply appropriate permissions
- The system SHALL log directory creation via ricecoder-logging

16.4. WHEN writing fails, THE system SHALL handle errors

- The system SHALL handle permission denied
- The system SHALL handle disk full
- The system SHALL handle path too long
- The system SHALL return descriptive error messages

16.5. WHEN writing completes, THE system SHALL trigger diagnostics

- The system SHALL notify LSP of file change
- The system SHALL request diagnostics for file
- The system SHALL display diagnostics in UI
- The system SHALL log diagnostics via ricecoder-logging

---

### Requirement 20: File Editing Tool (9 Strategies)

**User Story**: As a user, I want the AI to edit files intelligently, so that changes are applied correctly even with minor variations.

**Priority**: 🔴 High | **Crate**: ricecoder-tools

**Acceptance Criteria**:

20.1. WHEN the file edit tool is invoked, THE system SHALL apply edit strategies

- The system SHALL try strategies in order until one succeeds
- The system SHALL return success on first match
- The system SHALL return error if all strategies fail
- The system SHALL log strategy attempts via ricecoder-logging

20.2. WHEN editing files, THE system SHALL support 9 replacement strategies

1. **Simple**: Exact string match and replace
2. **Line-trimmed**: Match with leading/trailing whitespace trimmed
3. **Block-anchor**: Match using first and last lines as anchors
4. **Indent-normalized**: Match with normalized indentation
5. **Whitespace-normalized**: Match with all whitespace normalized
6. **Levenshtein**: Fuzzy match using edit distance (threshold: 10%)
7. **Line-by-line**: Match and replace line by line
8. **Regex**: Match using regular expression
9. **AST-based**: Match using abstract syntax tree (language-specific)

20.3. WHEN using Levenshtein strategy, THE system SHALL calculate edit distance

- The system SHALL calculate Levenshtein distance
- The system SHALL compare against threshold
- The system SHALL prefer lower distance matches
- The system SHALL handle multiple potential matches

20.4. WHEN edit succeeds, THE system SHALL return diff

- The system SHALL generate unified diff
- The system SHALL show lines changed
- The system SHALL show context lines
- The system SHALL support diff preview before apply

20.5. WHEN edit fails, THE system SHALL provide helpful error

- The system SHALL show which strategies were tried
- The system SHALL show closest match found
- The system SHALL suggest manual edit location
- The system SHALL support retry with different parameters

---

### Requirement 21: Batch File Editing

**User Story**: As a user, I want the AI to edit multiple files at once, so that refactoring is efficient.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tools

**Acceptance Criteria**:

21.1. WHEN batch edit is invoked, THE system SHALL process files sequentially

- The system SHALL validate all file paths first
- The system SHALL process edits in order
- The system SHALL track success/failure per file
- The system SHALL return aggregated results

21.2. WHEN batch edit encounters error, THE system SHALL handle gracefully

- The system SHALL continue with remaining files (configurable)
- The system SHALL track failed files
- The system SHALL support rollback on failure
- The system SHALL return detailed error report

21.3. WHEN batch edit completes, THE system SHALL report results

- The system SHALL show files modified count
- The system SHALL show files failed count
- The system SHALL show total lines changed
- The system SHALL log batch results via ricecoder-logging

---

### Requirement 34: Filesystem Utilities

**User Story**: As a user, I want the AI to navigate and search my filesystem, so that it can find relevant files.

**Priority**: 🟡 Medium | **Crate**: ricecoder-files

**Acceptance Criteria**:

34.1. WHEN generating file tree, THE system SHALL show directory structure

- The system SHALL show directories and files
- The system SHALL respect .gitignore patterns
- The system SHALL support depth limit
- The system SHALL support file type filtering

34.2. WHEN searching files, THE system SHALL use ripgrep integration

- The system SHALL support regex patterns
- The system SHALL support file type filtering
- The system SHALL support case sensitivity options
- The system SHALL return matches with context

34.3. WHEN listing files, THE system SHALL support glob patterns

- The system SHALL support * and ** wildcards
- The system SHALL support file extension filtering
- The system SHALL support exclusion patterns
- The system SHALL return sorted results

---

### Requirement 38: File Watching and Change Detection

**User Story**: As a user, I want the system to detect file changes, so that I can work with external editors.

**Priority**: 🟡 Medium | **Crate**: ricecoder-files

**Acceptance Criteria**:

38.1. WHEN a file is modified externally, THE system SHALL detect the change

- The system SHALL use file system watcher
- The system SHALL track file modification time
- The system SHALL detect file creation and deletion
- The system SHALL batch file change events
- The system SHALL log file changes via ricecoder-logging

38.2. WHEN a file change is detected, THE system SHALL update the UI

- The system SHALL update file tree in sidebar
- The system SHALL show file modification indicator
- The system SHALL prompt user to reload file if open
- The system SHALL support auto-reload configuration

38.3. WHEN the user modifies a file, THE system SHALL track changes

- The system SHALL track file modification time
- The system SHALL detect conflicts with external changes
- The system SHALL prompt user on conflict
- The system SHALL support merge or overwrite options

---

### FR-21: File Operations (Functional Requirement)

**Description**: The system shall support comprehensive file operations.

**Functional Behavior**:

- Read files with line-based offset/limit
- Write files with atomic operations
- Edit files with multiple replacement strategies
- Batch edit multiple files
- Watch files for changes
- Generate file tree
- Support glob pattern matching
- Support ripgrep integration

**File Operation Limits**:

| Operation | Default Limit | Configurable |
|-----------|---------------|--------------|
| Max file size read | 10MB | Yes |
| Max files in batch | 50 | Yes |
| Max search results | 1000 | Yes |
| File tree depth | 10 | Yes |
| Watch debounce | 100ms | Yes |

**Related Crates**: ricecoder-files, ricecoder-tools, ricecoder-ripgrep

---

