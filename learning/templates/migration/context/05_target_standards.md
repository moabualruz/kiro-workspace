# Target Standard Specification (TSS)

## Purpose

Defines the **architectural, behavioral, and code standards** for the target system. These rules ensure:
1. Target implementation meets quality standards
2. Target architecture is maintainable and scalable
3. Target code follows conventions
4. Compliance is **automated** (linting, architecture tests)

**⚠️ CRITICAL:** TSS rules are enforced AUTOMATICALLY, not manually reviewed.

## TSS Definition

| Field | Value |
|-------|-------|
| **Target System** | `{{target_language}}` + `{{target_framework}}` |
| **Target Language** | `{{target_language}}` v`{{target_language_version}}` |
| **Target Framework** | `{{target_framework}}` v`{{target_framework_version}}` |
| **Architecture Style** | <!-- FILL: Layered / Hexagonal / Clean / Microservices / Monolith --> |
| **Last Updated** | `{{last_updated_date}}` |

---

## Structural Rules

**Purpose:** Define module organization, dependency direction, and layering.

### Layering Architecture

<!-- FILL: Define layers and dependency rules -->

```
┌─────────────────────────────────────┐
│  Layer 1: {{layer_1_name}}          │  Example: Presentation Layer (API handlers, UI)
├─────────────────────────────────────┤
│  Layer 2: {{layer_2_name}}          │  Example: Application Layer (business logic)
├─────────────────────────────────────┤
│  Layer 3: {{layer_3_name}}          │  Example: Domain Layer (core models, entities)
├─────────────────────────────────────┤
│  Layer 4: {{layer_4_name}}          │  Example: Infrastructure Layer (DB, external APIs)
└─────────────────────────────────────┘
```

**Dependency Rules:**
- [ ] Layer N can depend on Layer N+1 (downward dependencies only)
- [ ] NO upward dependencies (Layer 3 cannot import Layer 2)
- [ ] NO cross-layer jumping (Layer 1 cannot import Layer 3 directly)

**Enforcement:**
- Tool: `{{architecture_test_tool}}` (e.g., ArchUnit, dependency-cruiser)
- Command: `{{architecture_test_command}}`
- CI Gate: `{{ci_gate_name}}`

### Module Organization

| Module Type | Location | Purpose | Allowed Imports |
|-------------|----------|---------|-----------------|
| `{{module_type}}` | `{{module_path}}` | <!-- FILL --> | <!-- FILL: List allowed dependency patterns --> |
| <!-- Example --> API Handlers | `src/handlers/` | HTTP request handling | Only from `src/services/` and `src/models/` |
| <!-- Example --> Business Logic | `src/services/` | Application logic | Only from `src/domain/` and `src/repositories/` |
| <!-- Example --> Domain Models | `src/domain/` | Core entities | NO external dependencies (pure) |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Forbidden Couplings

**⚠️ These couplings are NEVER allowed:**

| From | To | Rationale | Enforcement |
|------|-----|-----------|-------------|
| `{{from_module}}` | `{{to_module}}` | <!-- FILL --> | `{{tool_name}}` |
| <!-- Example --> `src/domain/` | `src/handlers/` | Domain must not know about HTTP | ArchUnit test |
| <!-- Example --> `src/services/` | `src/database/` | Services use repositories, not direct DB | Linter rule |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

### Dependency Injection

| Rule | Description | Example |
|------|-------------|---------|
| **Constructor Injection** | All dependencies passed via constructor | `new UserService(userRepo, emailService)` |
| **Interface Dependencies** | Depend on interfaces, not concrete types | `UserService` depends on `IUserRepository`, not `PostgresUserRepository` |
| **No Global State** | No global variables or singletons (except DI container) | Use dependency injection instead of `Database.getInstance()` |

**Enforcement:**
- Tool: `{{di_check_tool}}`
- Command: `{{di_check_command}}`

---

## Behavioral Rules

**Purpose:** Define error handling, transaction semantics, event patterns.

### Error Handling

| Rule | Description | Example | Enforcement |
|------|-------------|---------|-------------|
| **Error Type** | <!-- FILL: Result types / Exceptions / Error codes --> | `Result<User, AppError>` | Type system |
| **Error Propagation** | <!-- FILL: ? operator / try-catch / error callbacks --> | `user_repo.find(id)?` | Code review + linting |
| **Error Recovery** | <!-- FILL: Retry strategy / Fallback / Fail fast --> | Retry 3 times with exponential backoff | Integration tests |
| **Error Logging** | <!-- FILL: Structured logging / Log levels --> | `error!("Failed to fetch user: {:?}", err)` | Logging audit |

**Error Handling Pattern:**
```{{target_language}}
<!-- FILL: Provide code example of standard error handling -->

// Example (Rust):
fn get_user(id: UserId) -> Result<User, AppError> {
    let user = user_repo.find(id)
        .map_err(|e| AppError::DatabaseError(e))?;
    Ok(user)
}
```

**Enforcement:**
- Tool: `{{error_check_tool}}`
- Command: `{{error_check_command}}`

### Transaction Semantics

| Rule | Description | Example |
|------|-------------|---------|
| **Transaction Scope** | <!-- FILL: Where transactions start/end --> | Transactions at service layer, not domain |
| **Isolation Level** | <!-- FILL: Read Committed / Serializable / etc. --> | `READ COMMITTED` (default) |
| **Rollback Strategy** | <!-- FILL: On error / On panic / Manual --> | Automatic rollback on `Result::Err` |
| **Nested Transactions** | <!-- FILL: Allowed / Forbidden / Savepoints --> | Forbidden (use savepoints if needed) |

**Transaction Pattern:**
```{{target_language}}
<!-- FILL: Provide code example of transaction pattern -->

// Example (Rust + Diesel):
db_conn.transaction::<_, AppError, _>(|| {
    user_repo.update(user)?;
    audit_repo.log(event)?;
    Ok(())
})
```

**Enforcement:**
- Integration tests verifying rollback behavior
- Code review checklist

### Event Handling

| Rule | Description | Example |
|------|-------------|---------|
| **Event Type** | <!-- FILL: Domain events / Integration events / Both --> | Domain events for internal, integration events for external |
| **Event Publication** | <!-- FILL: Synchronous / Asynchronous / Both --> | Async via message queue |
| **Event Ordering** | <!-- FILL: Guaranteed / Best-effort / None --> | Best-effort (idempotent handlers required) |
| **Event Schema** | <!-- FILL: Versioning strategy --> | Semantic versioning (backward-compatible changes only) |

**Event Pattern:**
```{{target_language}}
<!-- FILL: Provide code example of event publishing -->

// Example:
event_bus.publish(UserCreatedEvent {
    user_id: user.id,
    timestamp: Utc::now(),
})?;
```

**Enforcement:**
- Event schema validation tests
- Integration tests for event flow

---

## Code Rules

**Purpose:** Define naming, formatting, mutability, interfaces.

### Naming Conventions

| Entity | Convention | Example | Enforcement |
|--------|------------|---------|-------------|
| **Modules** | `{{naming_style}}` | <!-- FILL: snake_case / kebab-case / PascalCase --> | Linter |
| **Types/Structs** | `{{naming_style}}` | <!-- FILL: PascalCase / snake_case --> | Linter |
| **Functions** | `{{naming_style}}` | <!-- FILL: snake_case / camelCase --> | Linter |
| **Constants** | `{{naming_style}}` | <!-- FILL: SCREAMING_SNAKE_CASE / PascalCase --> | Linter |
| **Variables** | `{{naming_style}}` | <!-- FILL: snake_case / camelCase --> | Linter |
| **Private Members** | `{{prefix}}` | <!-- FILL: underscore / no prefix --> | Linter |

**Examples:**
```{{target_language}}
<!-- FILL: Provide examples -->

// Example (Rust):
mod user_service;           // snake_case module
struct UserService;         // PascalCase type
fn create_user() { }        // snake_case function
const MAX_RETRIES: u32 = 3; // SCREAMING_SNAKE_CASE constant
let user_name = "Alice";    // snake_case variable
```

**Enforcement:**
- Tool: `{{linter_name}}` (e.g., clippy, eslint, pylint)
- Command: `{{linter_command}}`

### Code Formatting

| Rule | Value | Example |
|------|-------|---------|
| **Indentation** | <!-- FILL: 2 spaces / 4 spaces / tabs --> | 4 spaces |
| **Line Length** | <!-- FILL: 80 / 100 / 120 chars --> | 100 characters |
| **Trailing Commas** | <!-- FILL: Required / Forbidden / Optional --> | Required (multiline) |
| **Imports Order** | <!-- FILL: Alphabetical / Grouped / etc. --> | Grouped: std, external, internal |

**Enforcement:**
- Tool: `{{formatter_name}}` (e.g., rustfmt, prettier, black)
- Command: `{{formatter_command}}`
- CI Gate: Format check fails on non-formatted code

### Mutability

| Rule | Description | Example | Enforcement |
|------|-------------|---------|-------------|
| **Default Mutability** | <!-- FILL: Immutable by default / Mutable by default --> | Immutable (Rust: `let x`, not `let mut x`) | Type system |
| **Shared Mutability** | <!-- FILL: Interior mutability / Locks / Channels --> | Use `Arc<Mutex<T>>` for shared mutable state | Code review |
| **Function Purity** | <!-- FILL: Prefer pure functions / Allow side effects --> | Pure functions preferred, side effects isolated | Testing + review |

### Interface Design

| Rule | Description | Example | Enforcement |
|------|-------------|---------|-------------|
| **Trait/Interface Usage** | <!-- FILL: When to use --> | All repository dependencies use traits | Code review |
| **Public API Surface** | <!-- FILL: Minimize / Explicit --> | Mark non-public items as private/internal | Linter |
| **Backward Compatibility** | <!-- FILL: Versioning strategy --> | Semver: breaking changes = major version bump | API diff tool |

**Interface Pattern:**
```{{target_language}}
<!-- FILL: Provide example of trait/interface definition -->

// Example (Rust):
trait UserRepository {
    fn find(&self, id: UserId) -> Result<User, RepoError>;
    fn save(&mut self, user: User) -> Result<(), RepoError>;
}
```

**Enforcement:**
- API compatibility tests
- Trait/interface coverage metrics

### Comments & Documentation

| Rule | Description | Example | Enforcement |
|------|-------------|---------|-------------|
| **Public API Docs** | <!-- FILL: Required / Recommended --> | Required for all public functions/types | Doc linter |
| **Inline Comments** | <!-- FILL: Explain why, not what --> | `// Retry logic required for transient DB errors` | Code review |
| **TODO/FIXME** | <!-- FILL: Forbidden / Allowed with ticket --> | Allowed only with issue reference: `// TODO(#123): ...` | Linter |

**Documentation Pattern:**
```{{target_language}}
<!-- FILL: Provide documentation example -->

// Example (Rust):
/// Retrieves a user by ID from the repository.
///
/// # Arguments
/// * `id` - The unique user identifier
///
/// # Returns
/// * `Ok(User)` - User found
/// * `Err(RepoError::NotFound)` - User does not exist
fn find_user(id: UserId) -> Result<User, RepoError> { }
```

**Enforcement:**
- Tool: `{{doc_check_tool}}`
- Command: `{{doc_check_command}}`

---

## Testing Standards

### Test Organization

| Rule | Description | Example |
|------|-------------|---------|
| **Test Location** | <!-- FILL: Inline / Separate directory --> | `src/module.rs` + `tests/module_test.rs` |
| **Test Naming** | <!-- FILL: Convention --> | `test_<function>_<scenario>_<expected>` |
| **Test Structure** | <!-- FILL: AAA / GWT / etc. --> | Arrange-Act-Assert |

### Test Coverage Requirements

| Metric | Threshold | Enforcement |
|--------|-----------|-------------|
| **Line Coverage** | ≥ `{{line_coverage_percent}}%` | CI gate fails if below |
| **Branch Coverage** | ≥ `{{branch_coverage_percent}}%` | CI gate fails if below |
| **Critical Path Coverage** | 100% | Manual review |

### Test Types

| Test Type | Purpose | Coverage Target | Tool |
|-----------|---------|----------------|------|
| **Unit Tests** | Function-level behavior | 80% | `{{unit_test_tool}}` |
| **Integration Tests** | Module interaction | 60% | `{{integration_test_tool}}` |
| **Characterization Tests** | RS behavioral equivalence | 100% (critical paths) | `{{char_test_tool}}` |
| **Property Tests** | Invariant verification | 20% (where applicable) | `{{property_test_tool}}` |

---

## Compliance Enforcement

### Automated Checks

| Check | Tool | Command | CI Gate |
|-------|------|---------|---------|
| **Architecture Tests** | `{{arch_test_tool}}` | `{{arch_test_command}}` | <!-- FILL: Yes/No --> |
| **Linting** | `{{linter_name}}` | `{{linter_command}}` | <!-- FILL: Yes/No --> |
| **Formatting** | `{{formatter_name}}` | `{{formatter_command}}` | <!-- FILL: Yes/No --> |
| **Test Coverage** | `{{coverage_tool}}` | `{{coverage_command}}` | <!-- FILL: Yes/No --> |
| **Documentation** | `{{doc_tool}}` | `{{doc_command}}` | <!-- FILL: Yes/No --> |
| **Dependency Audit** | `{{audit_tool}}` | `{{audit_command}}` | <!-- FILL: Yes/No --> |

### CI/CD Pipeline

```yaml
# Example CI pipeline (adapt to your CI system)
name: TSS Compliance

on: [push, pull_request]

jobs:
  compliance:
    runs-on: {{runner_os}}
    steps:
      - name: Checkout
        uses: actions/checkout@v2
      
      - name: Install {{target_language}}
        # ... setup steps ...
      
      - name: Lint
        run: {{linter_command}}
      
      - name: Format Check
        run: {{formatter_check_command}}
      
      - name: Architecture Tests
        run: {{arch_test_command}}
      
      - name: Unit Tests
        run: {{unit_test_command}}
      
      - name: Coverage Check
        run: {{coverage_command}}
        # Fail if coverage < threshold
```

### Exception Process

**When TSS rule cannot be followed:**

1. Document exception in `TSS_EXCEPTIONS.md`
2. Get approval from `{{tss_approver}}`
3. Add suppression annotation with justification
4. Link to approval ticket/decision

**Exception Template:**
```
## Exception: {{exception_id}}

**Rule Violated:** {{tss_rule_name}}
**Location:** {{file_path}}:{{line_number}}
**Justification:** {{reason}}
**Approved By:** {{approver}} on {{approval_date}}
**Ticket:** {{ticket_url}}
**Expiration:** {{expiration_date}} (if temporary)
```

---

## TSS Evolution

### Change Process

1. Propose change in `TSS_PROPOSALS.md`
2. Review with team
3. Update this document
4. Update enforcement tools (linter configs, etc.)
5. Announce to team
6. Grace period (if breaking): `{{grace_period_days}}` days

### Version History

| Version | Date | Changes | Author |
|---------|------|---------|--------|
| `{{version}}` | `{{date}}` | <!-- FILL: Summary of changes --> | `{{author}}` |
| <!-- Example --> v1.1.0 | 2024-01-20 | Added error handling rules, updated naming conventions | @tech_lead |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

---

## Validation Checklist

- [ ] All structural rules defined and enforced
- [ ] All behavioral rules defined and enforced
- [ ] All code rules defined and enforced
- [ ] Automated enforcement in place (linting, arch tests, CI)
- [ ] Exception process documented
- [ ] TSS versioned and change-controlled
- [ ] No "TODO" or "FILL" markers remain

## Project-Specific Standards

**Link to project-specific docs:**
- `{{project_repo}}/docs/architecture.md`
- `{{project_repo}}/docs/coding-standards.md`
- `{{project_repo}}/.eslintrc.json` (or equivalent config)

## Notes

<!-- FILL: Any additional context, rationale, or open questions -->

**Next Steps:**  
Use these TSS rules to guide port execution and verify target implementation compliance.
