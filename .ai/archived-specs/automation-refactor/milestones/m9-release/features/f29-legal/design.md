# Design: M9.F29 - Legal Compliance

## Overview

The Legal Compliance feature provides automated verification and enforcement of legal requirements for open-source release. The system performs four complementary checks: LICENSE file validation, copyright header verification, third-party license compatibility analysis, and private reference detection and removal.

The design emphasizes automation, clear reporting, and actionable feedback to help maintainers prepare projects for public distribution.

## Architecture

### High-Level Components

```
┌─────────────────────────────────────────────────────────────┐
│                    Legal Compliance System                   │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  ┌──────────────────┐  ┌──────────────────┐                 │
│  │  License Checker │  │ Header Validator │                 │
│  │  - File exists   │  │ - Scan files     │                 │
│  │  - Valid format  │  │ - Check headers  │                 │
│  │  - Known license │  │ - Report status  │                 │
│  └──────────────────┘  └──────────────────┘                 │
│                                                               │
│  ┌──────────────────┐  ┌──────────────────┐                 │
│  │ Dependency Check │  │ Private Ref Scan │                 │
│  │ - Extract deps   │  │ - Pattern match   │                 │
│  │ - Get licenses   │  │ - Flag locations  │                 │
│  │ - Verify compat  │  │ - Remove refs     │                 │
│  └──────────────────┘  └──────────────────┘                 │
│                                                               │
│  ┌──────────────────────────────────────────────────────────┐
│  │           Compliance Report Generator                     │
│  │  - Aggregate results from all checks                      │
│  │  - Generate human-readable report                         │
│  │  - Provide actionable recommendations                     │
│  └──────────────────────────────────────────────────────────┘
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

### Component Responsibilities

#### License Checker

- Verify LICENSE file exists in project root directory
- Validate file format (plain text or markdown, no binary encoding)
- Identify license type from file content (MIT, Apache 2.0, GPL, BSD, etc.)
- Report validity status and identified license name
- Provide suggestions for unrecognized licenses

#### Header Validator

- Scan all source code files by supported extension (.rs, .ts, .py, .go, etc.)
- Check for copyright header presence in each file
- Validate header format matches standard: `// Copyright [YEAR] [HOLDER]. Licensed under [LICENSE]`
- Support multiple comment styles (// for Rust/TypeScript, # for Python, etc.)
- Report coverage statistics (total files, files with headers, files without headers)
- Flag missing or malformed headers with file paths and line numbers

#### Dependency Checker

- Parse dependency manifests (Cargo.toml, package.json, requirements.txt, go.mod, etc.)
- Extract both direct and transitive dependencies with versions
- Retrieve license information from package metadata or license databases
- Verify compatibility of each dependency license with project's primary license
- Apply compatibility rules (permissive, copyleft, weak copyleft, strong copyleft)
- Generate detailed dependency license report with compatibility status

#### Private Reference Scanner

- Define and maintain patterns for private references (internal URLs, private IPs, endpoints, service names, proprietary identifiers)
- Scan source code and configuration files for pattern matches
- Flag locations of detected private references with file path, line number, and context
- Support removal or replacement with generic placeholders
- Verify complete removal after remediation

#### Report Generator

- Aggregate results from all four compliance checks
- Format results for human consumption (text, JSON, or HTML)
- Provide summary section with overall compliance status
- Include detailed sections for each check with findings and recommendations
- Generate actionable remediation steps for any issues found

## Components and Interfaces

### Core Interfaces

```rust
// License verification
pub trait LicenseChecker {
    fn check_license_file(&self, project_root: &Path) -> Result<LicenseCheckResult>;
    fn validate_license_format(&self, content: &str) -> Result<LicenseType>;
}

// Copyright header validation
pub trait HeaderValidator {
    fn scan_headers(&self, project_root: &Path) -> Result<HeaderScanResult>;
    fn validate_header_format(&self, header: &str) -> Result<bool>;
}

// Dependency license checking
pub trait DependencyChecker {
    fn extract_dependencies(&self, project_root: &Path) -> Result<Vec<Dependency>>;
    fn check_license_compatibility(&self, deps: &[Dependency], project_license: &LicenseType) -> Result<CompatibilityReport>;
}

// Private reference detection
pub trait PrivateRefScanner {
    fn scan_private_refs(&self, project_root: &Path) -> Result<Vec<PrivateReference>>;
    fn remove_private_refs(&self, project_root: &Path) -> Result<RemovalReport>;
}

// Report generation
pub trait ReportGenerator {
    fn generate_report(&self, results: &ComplianceResults) -> Result<String>;
}
```

### Data Models

```rust
pub struct LicenseCheckResult {
    pub exists: bool,
    pub license_type: Option<LicenseType>,
    pub format_valid: bool,
    pub message: String,
}

pub struct HeaderScanResult {
    pub total_files: usize,
    pub files_with_headers: usize,
    pub files_without_headers: Vec<PathBuf>,
    pub malformed_headers: Vec<(PathBuf, String)>,
}

pub struct Dependency {
    pub name: String,
    pub version: String,
    pub license: Option<String>,
}

pub struct CompatibilityReport {
    pub compatible_count: usize,
    pub incompatible_count: usize,
    pub incompatibilities: Vec<IncompatibilityDetail>,
}

pub struct PrivateReference {
    pub file: PathBuf,
    pub line: usize,
    pub pattern_type: String,
    pub content: String,
}

pub struct ComplianceResults {
    pub license_check: LicenseCheckResult,
    pub header_scan: HeaderScanResult,
    pub dependency_check: CompatibilityReport,
    pub private_refs: Vec<PrivateReference>,
    pub timestamp: DateTime<Utc>,
}
```

## Data Models

### License Types

Supported open-source licenses:

- MIT
- Apache 2.0
- GPL v2, v3
- BSD (2-Clause, 3-Clause)
- ISC
- MPL 2.0
- AGPL v3
- LGPL v2, v3

### Supported File Types for Header Scanning

The header validator scans the following source code file extensions:

- `.rs` (Rust)
- `.ts`, `.tsx`, `.js`, `.jsx` (TypeScript/JavaScript)
- `.py` (Python)
- `.go` (Go)
- `.kt`, `.kts` (Kotlin)
- `.java` (Java)
- `.php` (PHP)
- `.dart` (Dart)
- `.c`, `.cpp`, `.h`, `.hpp` (C/C++)
- `.cs` (C#)

### Supported Dependency Manifests

The dependency checker extracts dependencies from the following manifest files:

- `Cargo.toml` (Rust)
- `package.json`, `package-lock.json`, `yarn.lock` (Node.js)
- `requirements.txt`, `setup.py`, `pyproject.toml` (Python)
- `go.mod` (Go)
- `pom.xml`, `build.gradle`, `build.gradle.kts` (Java/Kotlin)
- `composer.json` (PHP)
- `pubspec.yaml` (Dart)

### Copyright Header Format

Standard format:

```
// Copyright [YEAR] [HOLDER]. Licensed under [LICENSE]
```

Supported comment styles:

- `//` (Rust, TypeScript, Go, Kotlin, Java)
- `#` (Python, Shell)
- `<!--` (HTML, XML)
- `/*` (Multi-line for any language)

### Private Reference Patterns

Patterns to detect:

- Internal URLs: `internal.company.com`, `10.x.x.x` (private IPs)
- Private endpoints: `/internal/`, `/admin/`, `/private/`
- Service names: `internal-service`, `private-api`
- Proprietary identifiers: Company-specific codes or IDs

### License Compatibility Rules

The system verifies compatibility based on these rules:

- **Permissive licenses** (MIT, Apache 2.0, BSD, ISC) are compatible with most other licenses
- **Copyleft licenses** (GPL, AGPL, LGPL) require all dependencies to use compatible licenses
- **Weak copyleft** (LGPL, MPL 2.0) allow linking with proprietary code but require source disclosure
- **Strong copyleft** (GPL, AGPL) require all derivative works to use the same license
- **Incompatible combinations** are flagged (e.g., GPL dependency in MIT project)

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: License File Existence and Validity

*For any* project directory, if a LICENSE file exists at the root, the system SHALL successfully parse it and identify a recognized open-source license type.

**Validates: Requirements F29-1.1, F29-1.2**

### Property 2: Header Coverage Consistency

*For any* source code file in the project, if the file has a valid copyright header, the header SHALL follow the standard format and contain year and copyright holder information.

**Validates: Requirements F29-2.2, F29-2.3**

### Property 3: Dependency License Compatibility

*For any* set of dependencies with identified licenses, the system SHALL correctly determine compatibility with the project's primary license and flag all incompatible combinations.

**Validates: Requirements F29-3.2, F29-3.3**

### Property 4: Private Reference Detection Completeness

*For any* source code containing patterns matching private reference definitions, the system SHALL detect and flag all instances with accurate location information.

**Validates: Requirements F29-4.1, F29-4.2**

### Property 5: Report Accuracy

*For any* compliance check execution, the generated report SHALL accurately reflect the results of all four checks and provide actionable recommendations.

**Validates: Requirements F29-1.4, F29-2.4, F29-3.4, F29-4.4**

## Error Handling

### License Checker Errors

- **LICENSE file not found**: Report missing file with path suggestion
- **Invalid format**: Report format issue and suggest correction
- **Unrecognized license**: Report unknown license and suggest recognized alternatives
- **File read error**: Report I/O error with context

### Header Validator Errors

- **File scan error**: Report which files couldn't be scanned and why
- **Encoding issues**: Report files with encoding problems
- **Malformed headers**: Report specific format violations

### Dependency Checker Errors

- **Manifest parse error**: Report which manifest couldn't be parsed
- **License lookup failure**: Report dependencies with unknown licenses
- **Incompatibility detection**: Report specific incompatible combinations

### Private Reference Scanner Errors

- **Pattern match error**: Report regex or pattern compilation issues
- **File access error**: Report files that couldn't be scanned
- **Removal error**: Report files that couldn't be modified

### General Errors

- **Permission denied**: Report insufficient permissions for file access
- **Timeout**: Report if scanning takes too long
- **Out of memory**: Report if processing large projects fails

## Testing Strategy

### Unit Testing

Unit tests verify individual components in isolation:

- **License Checker**: Test with various LICENSE file formats and content
- **Header Validator**: Test with different header formats and file types
- **Dependency Checker**: Test with mock dependency manifests
- **Private Reference Scanner**: Test with various pattern matches
- **Report Generator**: Test report formatting and content

### Property-Based Testing

Property-based tests verify universal properties across many inputs:

- **Property 1**: Generate random project structures with LICENSE files; verify parsing succeeds
- **Property 2**: Generate random source files with headers; verify format validation
- **Property 3**: Generate random dependency sets; verify compatibility checking
- **Property 4**: Generate random code with private reference patterns; verify detection
- **Property 5**: Generate random compliance results; verify report accuracy

### Integration Testing

Integration tests verify components working together:

- **Full compliance check**: Run all checks on sample projects
- **Report generation**: Verify complete report from all check results
- **Error handling**: Verify graceful handling of missing files, parse errors, etc.

### Test Framework

- **Language**: Rust
- **Unit Testing**: Built-in `#[test]` attribute
- **Property-Based Testing**: `proptest` crate with 100+ iterations per property
- **Integration Testing**: Custom test fixtures with sample projects

### Test Coverage Goals

- Unit tests: 80%+ coverage of core logic
- Property tests: All correctness properties implemented
- Integration tests: All major workflows covered

## Exit Criteria

- [ ] All four compliance checks implemented and tested
- [ ] Report generator produces clear, actionable output
- [ ] All correctness properties pass with 100+ iterations
- [ ] Error handling covers all identified failure modes
- [ ] Documentation includes usage examples
- [ ] Integration tests pass on sample projects
- [ ] Code compiles without warnings
- [ ] All tests pass

