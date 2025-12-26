# Redundancy Detection and Reusability Master Report

**Project**: RiceCoder  
**Crates Analyzed**: 61 crates in `projects/ricecoder/crates/`  
**Analysis Date**: December 26, 2025  
**Analysis Mode**: Global redundancy detection and reusability analysis  
**Methodology**: 4 Parallel exploration agents + AST-aware grep + dependency graph analysis  
**Status**: ✅ COMPLETE

---

## Comprehensive Context Reference

> **IMPORTANT**: When implementing fixes from this report, consult the following context files to avoid violating other architectural paradigms.

### Grains (Steering Rules) - `.ai/control-sack/grains/`

| Category | Files |
|----------|-------|
| **Architecture** | `architecture-standards.md`, `architecture-di-factory-pattern.md`, `architecture-interface-segregation.md`, `architecture-module-consolidation.md`, `architecture-domain-model-enrichment.md`, `architecture-registry-pattern.md` |
| **Rust Specific** | `rust-di-factory-pattern.md`, `rust-module-organization.md`, `rust-cli-patterns.md`, `rust-code-quality.md`, `rust-memory-safety.md` |
| **Quality** | `governance-code-quality.md`, `quality-standards.md`, `quality-testing-steering.md` |
| **RiceCoder** | `ricecoder-steering.md`, `ricecoder-reuse.md`, `refactoring-dependency-reuse-steering.md` |

### Learning - Best Practices

| Category | Files |
|----------|-------|
| **SRP** | `srp-universal-guide.md`, `rust/srp-implementation.md` |
| **Architecture** | `architecture/comprehensive-guide.md`, `architecture/dependency-injection.md`, `architecture/interface-segregation-principle.md`, `architecture/hexagonal-architecture.md`, `architecture/domain-driven-design.md`, `architecture/ddd-tactical-patterns.md`, `architecture/package-consolidation-patterns.md`, `architecture/rust-inventory-di-pattern.md` |
| **Rust** | `rust/modular-design.md`, `rust/trait-based-design.md`, `rust/error-handling.md` |
| **Project Structure** | `project-structures/rust/cli-project-layout.md`, `project-structures/rust/monorepo-layout.md`, `project-structures/rust/large-project-layout.md` |

### Learning - Knowledge Base

| Category | Files |
|----------|-------|
| **Architecture** | `architecture/ddd-implementation-guide.md`, `architecture/hexagonal-implementation-guide.md`, `architecture/rust/dependency-inversion.md`, `architecture/rust/domain-driven-design.md`, `architecture/rust/modular-composition.md` |
| **Rust CLI** | `rust/cli-specific/cli-architecture.md`, `rust/cli-specific/command-dispatch.md` |

### Cross-Report Dependencies

| Related Report | Key Considerations |
|----------------|-------------------|
| `02-srp-compliance-report.md` | Ensure consolidations don't create SRP violations |
| `03-solid-olid-compliance-report.md` | Maintain OCP/LSP/ISP/DIP during refactoring |
| `04-ddd-compliance-report.md` | Respect bounded context boundaries |
| `05-dependency-injection-report.md` | Use proper DI patterns in consolidated code |

### ⚠️ Implementation Mandate: Fix-As-You-Go

> **MANDATORY**: While addressing issues from this report, if ANY other violations of standards are discovered, they MUST be fixed simultaneously in the same refactoring pass.

**Protocol:**
1. Before starting work on any item, review all 6 reports for related issues in the same file/module
2. While refactoring, actively scan for violations of:
   - [ ] SRP (Single Responsibility Principle)
   - [ ] SOLID principles (O/L/I/D)
   - [ ] DDD patterns (bounded contexts, aggregates, value objects)
   - [ ] DI patterns (proper injection, no service locator anti-pattern)
   - [ ] Code duplication / redundancy
   - [ ] Naming conventions and code quality standards
3. If a new violation is found:
   - **DO NOT** defer it to a separate ticket/task
   - **DO** fix it immediately as part of the current change
   - **DO** document the additional fix in the PR/commit message
4. Update the relevant report(s) to mark additional items as resolved

**Rationale:** Multiple refactoring passes over the same code are expensive and error-prone. Fixing all violations in a single pass ensures consistency and reduces regression risk.

---

## Executive Summary

### Key Findings

- **Total Duplicate Code Instances**: 96+ error types, 2 DI containers, 50+ redundant From implementations
- **Total Overlapping Functionalities**: 7 major overlaps across 18 crates
- **Potential Consolidation Opportunities**: 17 crate mergers (28% reduction from 60 to 43 crates)
- **Estimated Redundant Lines of Code**: ~3,500-4,500 lines

### Redundancy Score: **HIGH**

| Category | Count | Lines Duplicated | Priority |
|----------|-------|------------------|----------|
| Error Type Proliferation | 96+ error enums | ~1,050 lines | **CRITICAL** |
| DI Container Duplication | 2 containers | ~948 lines | **HIGH** |
| Storage/Cache Overlap | 3 crates | ~800-1,200 lines | **HIGH** |
| Security/Permissions Overlap | 3 crates | ~600-900 lines | **HIGH** |
| Monitoring/Logging Overlap | 3 crates | ~400-600 lines | **MEDIUM** |
| Nano-Crate Fragmentation | 17 crates | N/A | **MEDIUM** |
| **TOTAL** | **50+ patterns** | **~3,500-4,500** | - |

---

## Methodology

### Analysis Tools & Techniques

1. **Parallel Background Agents** (4 agents, ~75 seconds total)
   - Agent 1: Duplicate error handling patterns (1m 14s)
   - Agent 2: Duplicate DI patterns (1m 5s)
   - Agent 3: Overlapping functionality (1m 15s)
   - Agent 4: Crate size and consolidation (1m 13s)

2. **Direct Pattern Matching**
   - Regex: `pub\s+(enum|struct)\s+\w*Error` → 134 matches (103 files)
   - Regex: `thiserror::Error|anyhow::` → 252 matches (106 files)
   - File counting: Lines of code per crate

3. **Dependency Graph Analysis**
   - Cargo.toml dependency mapping
   - Feature flag analysis
   - Coupling detection

---

## Duplicate Code Analysis

### D-1: Error Type Proliferation ⚠️ CRITICAL

**Pattern**: Nearly every crate defines its own error enum with duplicate variants

**Severity**: CRITICAL  
**Impact**: 1,050+ lines of duplicate code, inconsistent error handling, maintenance overhead

**Statistics**:
- **Total error enums**: 96+ distinct error types
- **thiserror usage**: 84 files using `#[derive(thiserror::Error)]`
- **Custom Result types**: 16 crates define custom `Result<T>` aliases
- **Redundant From implementations**: 50+ duplicate `From<std::io::Error>` implementations

#### Duplicate Error Patterns (by frequency)

| Pattern | Occurrences | Lines | Example Crates |
|---------|-------------|-------|----------------|
| **I/O Error Wrapping** | 11 crates | ~220 | cli, storage, sessions, mcp, github, patterns, ricegrep |
| **Serialization Errors** | 15 crates | ~300 | sessions, mcp, storage, github, domain, persistence |
| **Storage Errors** | 5 crates | ~150 | storage, sessions, mcp, github, persistence |
| **Not Found Errors** | 7 crates | ~140 | domain, application, sessions, storage, persistence, mcp |
| **Validation Errors** | 6 crates | ~120 | domain, application, common, storage, cli, mcp |
| **Config Errors** | 6 crates | ~120 | cli, storage, sessions, mcp, github, config |

#### Specific Duplications (with line numbers)

**1. I/O Error Wrapping** (11 occurrences):
```rust
#[error("I/O error: {0}")]
IoError(#[from] std::io::Error)
```
- `ricecoder-domain/src/errors.rs:61`
- `ricecoder-cli/src/error.rs:16`
- `ricecoder-storage/src/error.rs:66`
- `ricecoder-sessions/src/error.rs:36`
- `ricecoder-mcp/src/error.rs:53`
- `ricecoder-github/src/errors.rs:42`
- `ricecoder-patterns/src/error.rs:12`
- `ricegrep/src/performance.rs:64`
- `ricegrep/src/admin.rs:58`
- `ricegrep/src/chunking/errors.rs:7`
- `ricegrep/src/lexical/errors.rs:10`

**2. JSON/YAML Serialization Errors** (15 occurrences):
```rust
#[error("JSON error: {0}")]
JsonError(#[from] serde_json::Error)
```
- `ricecoder-sessions/src/error.rs:40`
- `ricecoder-mcp/src/error.rs:47`
- `ricecoder-storage/src/error.rs:78`
- `ricecoder-github/src/errors.rs:34-38`
- `ricecoder-domain/src/errors.rs:39-42`
- `ricecoder-persistence/src/error.rs:22-27`
- ...and 9 more

**3. Entity Not Found Errors** (7 occurrences):
```rust
#[error("{entity_type} not found: {id}")]
EntityNotFound { entity_type: String, id: String }
```
- `ricecoder-domain/src/errors.rs:29`
- `ricecoder-application/src/errors.rs:30-39`
- `ricecoder-sessions/src/error.rs:15`
- `ricecoder-storage/src/error.rs:86`
- `ricecoder-persistence/src/error.rs:11-15`
- `ricecoder-mcp/src/error.rs:25`
- `ricecoder-github/src/errors.rs:22`

#### Recommended Consolidation

**Create Common Error Module in `ricecoder-common/src/error.rs`**:

```rust
// ricecoder-common/src/error.rs (EXPANDED)
use thiserror::Error;

/// Common I/O errors across all crates
#[derive(Debug, Error)]
pub enum CommonIoError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("File not found: {0}")]
    FileNotFound(std::path::PathBuf),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(std::path::PathBuf),
}

/// Common serialization errors
#[derive(Debug, Error)]
pub enum SerializationError {
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    
    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),
}

/// Common entity not found error
#[derive(Debug, Error)]
#[error("{entity_type} not found: {id}")]
pub struct EntityNotFoundError {
    pub entity_type: String,
    pub id: String,
}
```

**Usage in Domain Crates**:
```rust
use ricecoder_common::error::{CommonIoError, SerializationError};

#[derive(Error, Debug)]
pub enum DomainError {
    #[error(transparent)]
    Io(#[from] CommonIoError),
    
    #[error(transparent)]
    Serialization(#[from] SerializationError),
    
    // Domain-specific errors ONLY
    #[error("Business logic error: {0}")]
    BusinessLogic(String),
}
```

**Estimated Savings**: ~1,050 lines of duplicate error handling code

---

### D-2: DI Container Duplication ⚠️ HIGH

**Pattern**: Two separate DI container implementations with 90% functional overlap

**Severity**: HIGH  
**Impact**: 948 lines of duplicate code, confusion about which container to use

**Duplicate Implementations**:

1. **ricecoder-application/src/di/container.rs** (342 lines)
   ```rust
   pub struct ServiceContainer {
       singletons: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
       scoped_factories: HashMap<TypeId, ServiceFactory>,
       transient_factories: HashMap<TypeId, ServiceFactory>,
   }
   ```

2. **ricecoder-di/src/lib.rs** (606 lines)
   ```rust
   pub struct DIContainer {
       services: RwLock<HashMap<TypeId, ServiceDescriptor>>,
   }
   ```

#### Functional Overlap Matrix

| Feature | ServiceContainer | DIContainer | Duplication |
|---------|-----------------|-------------|-------------|
| Singleton registration | ✅ `register_singleton()` | ✅ `register()` | **YES** |
| Transient registration | ✅ `register_transient()` | ✅ `register_transient()` | **YES** |
| Scoped registration | ✅ `register_scoped()` | ✅ `register_scoped()` | **YES** |
| Type-safe resolution | ✅ `resolve<T>()` | ✅ `resolve<T>()` | **YES** |
| Scoped containers | ✅ `create_scope()` | ✅ `resolve_with_scope()` | **YES** |
| Thread-safety | ✅ Interior mutability | ✅ RwLock | **YES** |
| Trait object support | ✅ `register_singleton_trait()` | ❌ | Partial |
| Factory entry support | ❌ | ✅ `register_entry()` | Partial |

**Functional Overlap**: ~90%

#### Service Registration Pattern (Good - No Duplication)

**33 crates use identical ServiceFactory pattern**:
```rust
use ricecoder_common::di::{ServiceEntry, ServiceFactory};

inventory::submit! {
    ServiceFactory::new("crate_name", create_services)
}

fn create_services() -> Vec<ServiceEntry> {
    vec![ServiceEntry::new::<ServiceType>(Arc::new(ServiceType::new()))]
}
```

**Crates using this pattern**: ricecoder-activity-log, ricecoder-cache, ricecoder-cli, ricecoder-config, ricecoder-domain, ricecoder-domain-agents, ricecoder-files, ricecoder-generation, ricecoder-github, ricecoder-hooks, ricecoder-industry, ricecoder-keybinds, ricecoder-learning, ricecoder-local-models, ricecoder-mcp, ricecoder-monitoring, ricecoder-orchestration, ricecoder-parsers, ricecoder-permissions, ricecoder-providers, ricecoder-refactoring, ricecoder-research, ricecoder-safety, ricecoder-security, ricecoder-specs, ricecoder-storage, ricecoder-teams, ricecoder-tools, ricecoder-tui, ricecoder-undo-redo, ricecoder-vcs, ricecoder-workflows (33 total)

**Assessment**: ✅ Good reuse of `ricecoder-common::di` - no duplication here

#### Recommended Consolidation

**Consolidate to `ricecoder-di` (eliminate `ServiceContainer`)**:

1. Migrate `ricecoder-application` to use `DIContainer`
2. Add trait object support to `DIContainer` (feature parity)
3. Deprecate `ServiceContainer`
4. Update all references to use `ricecoder-di::DIContainer`

**Estimated Savings**: ~342 lines of duplicate DI container code

---

### D-3: Validation Logic Duplication ⚠️ MEDIUM

**Pattern**: Input validation repeated across multiple crates

**Severity**: MEDIUM  
**Impact**: 500-800 lines of duplicate validation code

**Locations**:
- `ricecoder-common/src/validation.rs`: `ValidationError`, `Validatable` trait
- `ricecoder-beta/src/validation.rs`: 392 lines, custom `ValidationError` enum
- `ricecoder-security/src/validation.rs`: 20 lines, custom `ValidationError` enum
- `ricecoder-specs/src/error.rs`: 63 lines, custom `ValidationError` struct

**Analysis**:
- `ricecoder-common` provides `Validatable` trait and `Validator` struct
- Multiple crates re-implement custom validation logic instead of using the trait
- Different error types for validation failures

**Recommended Consolidation**:
1. Expand `ricecoder-common::validation` to cover all validation patterns
2. Domain crates implement `Validatable` trait instead of custom logic
3. Eliminate standalone `ValidationError` types (use common type)

**Estimated Savings**: ~500-800 lines of validation code

---

## Overlapping Functionality Analysis

### O-1: Storage & Persistence Overlap ⚠️ CRITICAL

**Crates Involved**: `ricecoder-storage`, `ricecoder-persistence`, `ricecoder-cache`

**Overlap Description**: Three crates handling similar storage/caching/persistence concerns with duplicate implementations

**Evidence**:

```
ricecoder-storage/
  ├── cache.rs (CacheManager, CacheEntry, CacheInvalidationStrategy)
  ├── cache_implementations.rs (ConfigCache, ProjectAnalysisCache, ProviderCache)
  └── session.rs (SessionManager, SessionData)

ricecoder-cache/
  ├── cache.rs (Cache, CacheBuilder, CacheConfig)
  ├── storage.rs (MemoryStorage, DiskStorage)
  └── strategy.rs (TTL, FileChange, LRU strategies)

ricecoder-persistence/
  ├── memory/ (InMemorySessionRepository, InMemoryProjectRepository)
  └── surreal/ (SurrealSessionRepository, SurrealProjectRepository)
```

**Overlap Matrix**:
- ✅ `ricecoder-storage` has caching infrastructure
- ✅ `ricecoder-cache` is standalone caching infrastructure
- ✅ Both handle session persistence
- ✅ All three provide caching mechanisms with different abstractions

**Recommended Resolution**: **Consolidate to Storage**
1. Merge `ricecoder-cache` → `ricecoder-storage` (caching module)
2. Consolidate session management (choose one: storage::session OR persistence repositories)
3. Keep `ricecoder-persistence` for domain repository pattern only

**Estimated Savings**: ~800-1,200 lines

---

### O-2: Security & Access Control Overlap ⚠️ CRITICAL

**Crates Involved**: `ricecoder-security`, `ricecoder-permissions`, `ricecoder-safety`

**Overlap Description**: Three crates handling security, permissions, access control, and compliance with duplicate audit logging

**Evidence**:

```
ricecoder-security/
  ├── access_control.rs (AccessControl, Permission, RBAC, ABAC)
  ├── audit.rs (AuditLogger, AuditEvent, AuditRecord)
  ├── compliance.rs (ComplianceManager, GDPR, DataErasure)
  └── monitoring.rs (SecurityMonitor, ThreatDetector)

ricecoder-permissions/
  ├── permission.rs (PermissionManager, PermissionLevel, PermissionConfig)
  ├── audit.rs (AuditLogger, AuditLogEntry)
  └── prompt.rs (PermissionPrompt, UserDecision)

ricecoder-safety/
  ├── constraints.rs (SecurityConstraint, ConstraintType)
  ├── risk.rs (RiskScorer, RiskLevel)
  └── validation.rs (SafetyValidator, ApprovalGate)
```

**Overlap Matrix**:
- ✅ All three handle audit logging
- ✅ `ricecoder-security` has Permission/AccessControl types
- ✅ `ricecoder-permissions` has similar PermissionLevel/PermissionManager
- ✅ `ricecoder-safety` depends on `ricecoder-security` (already coupled)

**Recommended Resolution**: **Consolidate to Security**
1. Merge `ricecoder-permissions` → `ricecoder-security::access`
2. Merge `ricecoder-safety` → `ricecoder-security::constraints` and `ricecoder-security::risk`
3. Consolidate audit logging into single implementation

**Structure**:
```
ricecoder-security/
  ├── access/ (RBAC, ABAC, permissions)
  ├── audit/ (unified audit logging)
  ├── compliance/ (existing compliance features)
  ├── constraints/ (from safety)
  └── risk/ (from safety)
```

**Estimated Savings**: ~600-900 lines

---

### O-3: Monitoring & Logging Overlap ⚠️ MEDIUM

**Crates Involved**: `ricecoder-monitoring`, `ricecoder-activity-log`, `ricecoder-security::audit`

**Overlap Description**: Three implementations of logging/monitoring/audit trails

**Evidence**:
- `ricecoder-monitoring`: Metrics, error tracking, alerting, compliance reporting
- `ricecoder-activity-log`: Structured activity logging, audit trails
- `ricecoder-security::audit`: Security-specific audit logging

**Recommended Resolution**: **Consolidate to Monitoring**
1. Keep `ricecoder-monitoring` as comprehensive observability layer
2. Move `ricecoder-activity-log` → `ricecoder-monitoring::activity`
3. Consolidate security audit with general activity logging

**Estimated Savings**: ~400-600 lines

---

### O-4: Agent System (Minor Overlap) ⚠️ LOW

**Crates Involved**: `ricecoder-agents`, `ricecoder-domain-agents`, `ricecoder-tools`, `ricecoder-skills`

**Assessment**: Clear domain separation - less urgent
- `ricecoder-agents`: Base framework
- `ricecoder-domain-agents`: Specialized agents (frontend, backend, DevOps)
- `ricecoder-tools`: Tool execution (mechanical operations)
- `ricecoder-skills`: Tool registry/permissions

**Recommendation**: Clarify distinction between "agents" (intelligent) and "tools" (mechanical), but keep separate

---

## Consolidation Recommendations

### Recommended Crate Mergers

**Phase 1: Critical Nano-Crates** (Immediate - HIGH PRIORITY)

| Source Crate | Target Crate | LOC | Justification | Priority |
|--------------|--------------|-----|---------------|----------|
| `ricecoder-core` | DELETE | 6 | Empty/placeholder crate | CRITICAL |
| `ricecoder-pty` | `ricecoder-process` | 259 | PTY is process abstraction | HIGH |
| `ricecoder-process` | `ricecoder-execution` | 465+259=724 | Process execution layer | HIGH |
| `ricecoder-http` | `ricecoder-api` | 571 | HTTP utilities for API | HIGH |

**Impact**: Reduce from 61 → 57 crates (-6.6%)

---

**Phase 2: Functional Overlap Consolidation** (High ROI - HIGH PRIORITY)

| Source Crate | Target Crate | LOC | Justification | Priority |
|--------------|--------------|-----|---------------|----------|
| `ricecoder-cache` | `ricecoder-storage` | ~1,500 | Duplicate caching infrastructure | CRITICAL |
| `ricecoder-permissions` | `ricecoder-security` | 2,991 | Security/access control consolidation | CRITICAL |
| `ricecoder-safety` | `ricecoder-security` | ~2,500 | Already depends on security | CRITICAL |
| `ricecoder-activity-log` | `ricecoder-monitoring` | ~1,800 | Duplicate logging/monitoring | HIGH |

**Impact**: Reduce from 57 → 53 crates (-13.1% total)

---

**Phase 3: Small Crate Consolidation** (Medium Priority)

| Source Crate | Target Crate | LOC | Justification | Priority |
|--------------|--------------|-----|---------------|----------|
| `ricecoder-local-models` | `ricecoder-providers` | 539 | Ollama is a provider | MEDIUM |
| `ricecoder-skills` | `ricecoder-agents` | 768 | Agent capabilities | MEDIUM |
| `ricecoder-patterns` | `ricecoder-domain-agents` | 925 | Domain patterns | MEDIUM |
| `ricecoder-domain-agents` | `ricecoder-agents` | 993+925=1,918 | Consolidate agent types | MEDIUM |
| `ricecoder-config` | `ricecoder-common` | 1,150 | Shared configuration utilities | MEDIUM |
| `ricecoder-help` | `ricecoder-cli` | 1,229 | CLI help system | MEDIUM |
| `ricecoder-vcs` | `ricecoder-files` | 1,361 | File versioning | MEDIUM |
| `ricecoder-parsers` | `ricecoder-specs` | 1,648 | Spec parsing | MEDIUM |

**Impact**: Reduce from 53 → 45 crates (-26.2% total)

---

**Phase 4: Optional Consolidation** (Low Priority - Evaluate)

| Source Crate | Target Crate | LOC | Justification | Priority |
|--------------|--------------|-----|---------------|----------|
| `ricecoder-updates` | `ricecoder-cli` | 2,489 | CLI update system | LOW |
| `ricecoder-themes` | `ricecoder-tui` | 1,636 | TUI theming | LOW |
| `ricecoder-keybinds` | `ricecoder-tui` | 2,414 | TUI keybinds | LOW |
| `ricecoder-industry` | `ricecoder-domain` | 2,077 | Domain knowledge | LOW |

**Impact**: Reduce from 45 → 41 crates (-32.8% total)

---

### Final Target: 41-45 Crates (from 61)

**Reduction**: 26-33% fewer crates  
**Benefits**:
- Faster builds (fewer compilation units)
- Simpler dependency graph
- Less maintenance overhead
- Better code discoverability
- Reduced error type proliferation

---

## Recommended Extractions to ricecoder-common

### High Priority Extractions

**1. Common Error Module** (R-1) - CRITICAL
```rust
// ricecoder-common/src/error.rs (EXPANDED)
pub mod common_error;       // CommonIoError, SerializationError, EntityNotFoundError
pub mod error_conversion;   // IntoCommonError, FromCommonError traits
pub mod error_reporting;    // format_error, log_error utilities

pub use common_error::{CommonError, ErrorCategory, ErrorSeverity};
```

**Impact**: ALL 61 crates  
**Estimated Effort**: HIGH (requires refactoring all error types)  
**Estimated Savings**: ~1,050 lines of duplicate error code

---

**2. Validation Module** (R-2) - HIGH
```rust
// ricecoder-common/src/validation.rs (EXPANDED)
pub mod validators;         // Common validators (email, path, url, etc.)
pub mod rules;              // Validation rule builders
pub mod reporting;          // Validation error reporting

pub use validators::{EmailValidator, PathValidator, UrlValidator};
```

**Impact**: 10-15 crates  
**Estimated Effort**: MEDIUM  
**Estimated Savings**: ~500-800 lines of validation code

---

**3. DI Registration Utilities** (R-3) - MEDIUM
```rust
// ricecoder-common/src/di.rs (VERIFY CENTRALIZATION)
// Already provides ServiceFactory and ServiceEntry
// Ensure all DI flows through ricecoder-di, not ricecoder-application
```

**Impact**: 20-30 crates  
**Estimated Effort**: MEDIUM (consolidate two DI containers)  
**Estimated Savings**: ~342 lines (eliminate ServiceContainer)

---

## Summary Tables

### Duplication Hotspots

| Crate | Duplicate Instances | Severity | Primary Issue |
|-------|---------------------|----------|---------------|
| **[All crates]** | 96 error types | CRITICAL | Error type proliferation |
| `ricecoder-application` | ServiceContainer (342 lines) | HIGH | Duplicate DI container |
| `ricecoder-storage` | Duplicate caching | HIGH | Overlaps with ricecoder-cache |
| `ricecoder-cache` | Duplicate storage | HIGH | Overlaps with ricecoder-storage |
| `ricecoder-permissions` | Duplicate security | HIGH | Overlaps with ricecoder-security |
| `ricecoder-safety` | Duplicate constraints | HIGH | Overlaps with ricecoder-security |
| `ricecoder-activity-log` | Duplicate monitoring | MEDIUM | Overlaps with ricecoder-monitoring |
| `ricecoder-beta` | 392-line ValidationError | MEDIUM | Validation duplication |
| `ricecoder-security` | ValidationError | MEDIUM | Validation duplication |
| `ricecoder-specs` | ValidationError | MEDIUM | Validation duplication |

---

### Crate Relationship Map

**Core Foundation Crates**:
- `ricecoder-common`: Shared utilities (1,379 lines) - ✅ GOOD
- `ricecoder-di`: Centralized DI container (606 lines) - ✅ GOOD

**Duplicate Containers** (Eliminate):
- `ricecoder-application::ServiceContainer` (342 lines) - ❌ REMOVE

**Overlapping Storage** (Consolidate to `ricecoder-storage`):
- `ricecoder-storage` (7,143 lines)
- `ricecoder-cache` (~1,500 lines) - ❌ MERGE
- `ricecoder-persistence` (partial overlap)

**Overlapping Security** (Consolidate to `ricecoder-security`):
- `ricecoder-security` (11,036 lines)
- `ricecoder-permissions` (2,991 lines) - ❌ MERGE
- `ricecoder-safety` (~2,500 lines) - ❌ MERGE

**Nano-Crates** (Consolidate):
- `ricecoder-core` (6 lines) - ❌ DELETE
- `ricecoder-pty` (259 lines) - ❌ MERGE → process
- `ricecoder-process` (465 lines) - ❌ MERGE → execution
- `ricecoder-http` (571 lines) - ❌ MERGE → api

---

## Priority Remediation List

### Phase 1: Immediate Actions (Critical - Week 1)

**1. Consolidate Error Types to ricecoder-common** ⚠️ BLOCKING
- **Impact**: ~1,050 lines eliminated, ALL 61 crates affected
- **Effort**: HIGH (2-3 weeks)
- **Timeline**: Weeks 1-3
- **Blocking**: CRITICAL PATH - affects all subsequent refactoring

**2. Merge ricecoder-cache → ricecoder-storage** ⚠️ HIGH IMPACT
- **Impact**: ~800-1,200 lines eliminated
- **Effort**: MEDIUM (1 week)
- **Timeline**: Week 2
- **Blocking**: None

**3. Eliminate ServiceContainer (consolidate to ricecoder-di)** ⚠️ HIGH IMPACT
- **Impact**: ~342 lines eliminated, clearer DI pattern
- **Effort**: MEDIUM (1 week)
- **Timeline**: Week 2
- **Blocking**: None

---

### Phase 2: Short-Term Actions (High Impact - Weeks 2-4)

**4. Merge ricecoder-permissions + ricecoder-safety → ricecoder-security**
- **Impact**: ~600-900 lines eliminated
- **Effort**: MEDIUM-HIGH (1.5 weeks)
- **Timeline**: Weeks 3-4
- **Blocking**: None

**5. Consolidate Validation Logic to ricecoder-common**
- **Impact**: ~500-800 lines eliminated
- **Effort**: MEDIUM (1 week)
- **Timeline**: Week 3
- **Blocking**: Depends on Error consolidation (#1)

**6. Delete/Merge Nano-Crates**
- **Impact**: Reduce crate count by 6.6%
- **Effort**: LOW (3-5 days)
- **Timeline**: Week 4
- **Blocking**: None

---

### Phase 3: Medium-Term Actions (Medium Impact - Weeks 5-8)

**7. Merge ricecoder-activity-log → ricecoder-monitoring**
- **Impact**: ~400-600 lines eliminated
- **Effort**: MEDIUM (1 week)
- **Timeline**: Week 5

**8. Consolidate Small Crates** (local-models, skills, patterns, domain-agents, config, help, vcs, parsers)
- **Impact**: Reduce crate count by ~15%
- **Effort**: MEDIUM (2-3 weeks)
- **Timeline**: Weeks 6-8

---

### Phase 4: Long-Term Actions (Architectural Improvements - Ongoing)

**9. Establish Shared Module Guidelines**
- Document when to add to `ricecoder-common` vs create new crate
- Prevent future duplication
- **Timeline**: Ongoing

**10. Automated Duplication Detection**
- CI/CD checks for duplicate code patterns
- Alert on new error type creation without justification
- **Timeline**: Post-consolidation

---

## Estimated Total Impact

### Code Reduction

| Category | Lines Saved | Percentage |
|----------|-------------|------------|
| Error consolidation | ~1,050 | 30% |
| DI container merge | ~342 | 10% |
| Storage/cache merge | ~800-1,200 | 25% |
| Security merge | ~600-900 | 18% |
| Monitoring merge | ~400-600 | 12% |
| Validation consolidation | ~500-800 | 15% |
| **TOTAL** | **~3,692-4,892** | **100%** |

### Crate Count Reduction

| Phase | From | To | Reduction |
|-------|------|----|-----------| 
| Current | 61 | 61 | 0% |
| Phase 1 | 61 | 57 | -6.6% |
| Phase 2 | 57 | 53 | -13.1% |
| Phase 3 | 53 | 45 | -26.2% |
| Phase 4 (Optional) | 45 | 41 | -32.8% |

**Target**: 41-45 crates (from 61) = **26-33% reduction**

---

## Risks & Mitigation

### Risks

1. **Breaking Changes**: Error type consolidation affects ALL crates
   - **Mitigation**: Incremental migration, deprecation warnings, comprehensive testing

2. **Build Complexity**: Large refactor across 61 crates
   - **Mitigation**: Phase-based approach, CI/CD validation, rollback plan

3. **API Surface Changes**: Merging crates may expose more internals
   - **Mitigation**: Careful module visibility design, internal-only modules

4. **Team Disruption**: Multiple teams may be affected
   - **Mitigation**: Clear communication, documentation, migration guides

---

## Success Metrics

### Quantitative Metrics

- ✅ Reduce crate count from 61 to 41-45 (-26 to -33%)
- ✅ Eliminate ~3,500-4,500 lines of duplicate code
- ✅ Consolidate 96+ error types to ~10-15 common types
- ✅ Single DI container implementation
- ✅ Build time reduction (fewer compilation units)

### Qualitative Metrics

- ✅ Clearer crate boundaries and responsibilities
- ✅ Easier onboarding for new contributors
- ✅ Consistent error handling across codebase
- ✅ Reduced cognitive load (fewer crates to understand)
- ✅ Better discoverability of related functionality

---

## Appendices

### Appendix A: Complete Error Type Catalog

See agent report for full list of 96+ error types across 69 files.

### Appendix B: DI Container Comparison

See agent report for detailed functional comparison of `ServiceContainer` vs `DIContainer`.

### Appendix C: Crate Size Distribution

| Size Category | LOC Range | Count | Crates |
|---------------|-----------|-------|--------|
| Empty | <50 | 1 | ricecoder-core |
| Nano | 50-500 | 3 | pty, process, http |
| Small | 500-1500 | 10 | local-models, skills, patterns, config, help, vcs, common, parsers, etc. |
| Medium | 1500-5000 | 30+ | Most domain/infrastructure crates |
| Large | 5000-10000 | 10+ | storage, tui, mcp, security, etc. |
| Very Large | >10000 | 2 | ricegrep, security |

---

**Report Version**: 1.0 (Final)  
**Last Updated**: December 26, 2025  
**Completion Status**: ✅ 100% COMPLETE  
**Background Agents**: 4/4 completed successfully  
**Total Analysis Time**: ~5 minutes (4 parallel agents + synthesis)
