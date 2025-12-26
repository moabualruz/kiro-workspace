# Phase 2: Target Standards Declaration

**Phase:** 2 of 6  
**Prerequisites:** Phase 1 complete (RS verified, tests pass)  
**Estimated Effort:** 2 days (small), 3-5 days (medium), 1 week (large)  
**Next Phase:** Phase 3 (Conformance Boundary Introduction)

---

## Objectives

Define **explicit standards** that will govern the Target System (TS):

1. **Structural rules:** Architecture, layering, module boundaries
2. **Behavioral rules:** Error handling, logging, transactions, observability
3. **Code rules:** Naming conventions, formatting, interface design
4. **Document standards** in `05_target_standards.md`
5. **Create example implementations** demonstrating each standard

**Exit Criteria:** Standards documented, examples exist, team reviewed and approved.

---

## Tasks

### Task 2.1: Define Structural Rules (Architecture, Layering)
**Owner:** Architect + Tech Lead  
**Effort:** 4-8 hours

- [ ] Choose architectural pattern:
  - [ ] **Hexagonal Architecture** (ports & adapters)
  - [ ] **Clean Architecture** (entities, use cases, interfaces, frameworks)
  - [ ] **Layered Architecture** (presentation, business, data)
  - [ ] **Domain-Driven Design** (bounded contexts, aggregates)
  - [ ] **Custom** (document rationale)
- [ ] Define module boundaries:
  - [ ] List modules/packages
  - [ ] Define dependencies (which module can call which)
  - [ ] Document forbidden dependencies (no circular refs)
- [ ] Define directory structure:
  ```
  system/
    target_system/
      domain/        # Core business logic
      application/   # Use cases, orchestration
      infrastructure/ # External adapters (DB, HTTP, file I/O)
      interfaces/    # Public API definitions
  ```
- [ ] Create architecture diagram:
  - [ ] Visual representation of layers
  - [ ] Dependency flow (top → bottom, never reverse)
  - [ ] Save to `docs/architecture.md`
- [ ] Document in `05_target_standards.md` under **"Structural Rules"**

**Completion Check:**
- [ ] Architectural pattern chosen and documented
- [ ] Module boundaries defined
- [ ] Directory structure specified
- [ ] Architecture diagram created

---

### Task 2.2: Define Behavioral Rules (Error Handling, Transactions)
**Owner:** Tech Lead + Senior Developer  
**Effort:** 4-6 hours

#### Error Handling Model
- [ ] Choose error handling strategy:
  - [ ] **Result types** (Rust: `Result<T, E>`, Go: `(T, error)`)
  - [ ] **Exceptions** (TypeScript/Python: try/catch)
  - [ ] **Error codes** (C-style)
- [ ] Define error types:
  - [ ] Domain errors (business logic failures)
  - [ ] Infrastructure errors (I/O, network, DB)
  - [ ] Validation errors (input validation)
- [ ] Define error propagation rules:
  - [ ] When to wrap errors (add context)
  - [ ] When to handle errors (retry, fallback)
  - [ ] When to fail fast (panic/abort)
- [ ] Example:
  ```rust
  // STANDARD: All I/O operations return Result<T, AppError>
  pub enum AppError {
      IoError(std::io::Error),
      ValidationError(String),
      NotFound(String),
  }
  ```

#### Logging & Observability
- [ ] Define log levels (DEBUG, INFO, WARN, ERROR)
- [ ] Define log format (structured JSON, plain text)
- [ ] Define logging locations:
  - [ ] Entry/exit of public functions
  - [ ] Error boundaries
  - [ ] Critical business events
- [ ] Define metrics/tracing (if applicable):
  - [ ] Performance counters
  - [ ] Distributed tracing headers

#### Transaction Handling
- [ ] Define transaction boundaries:
  - [ ] Where transactions start/end
  - [ ] Rollback behavior on errors
- [ ] Define idempotency requirements (if applicable)

- [ ] Document in `05_target_standards.md` under **"Behavioral Rules"**

**Completion Check:**
- [ ] Error handling strategy documented
- [ ] Logging rules defined
- [ ] Transaction boundaries specified

---

### Task 2.3: Define Code Rules (Naming, Formatting, Interfaces)
**Owner:** Tech Lead + Developer  
**Effort:** 2-4 hours

#### Naming Conventions
- [ ] Functions: `snake_case`, `camelCase`, `PascalCase`?
- [ ] Types: `PascalCase`, `UpperCamelCase`?
- [ ] Constants: `SCREAMING_SNAKE_CASE`?
- [ ] Private vs public markers: `_prefix`, `pub` keyword, etc.

#### Code Formatting
- [ ] Choose formatter:
  - [ ] Rust: `rustfmt`
  - [ ] TypeScript: `prettier`
  - [ ] Python: `black`
- [ ] Configure formatter (save config file):
  - [ ] Line length (80, 100, 120 chars?)
  - [ ] Indentation (tabs vs spaces, size)
  - [ ] Trailing commas, semicolons, etc.
- [ ] Add pre-commit hook to enforce formatting

#### Interface Design
- [ ] Define trait/interface usage:
  - [ ] When to use traits vs concrete types
  - [ ] Trait bounds (prefer generic `impl Trait` or explicit `T: Trait`?)
- [ ] Define function signatures:
  - [ ] Prefer `&str` over `String` for read-only?
  - [ ] Prefer `Option<T>` over nullable?
  - [ ] Max number of function parameters (4-6?)
- [ ] Define documentation requirements:
  - [ ] Public functions must have doc comments
  - [ ] Include examples in doc comments
  - [ ] Document error conditions

- [ ] Document in `05_target_standards.md` under **"Code Rules"**

**Completion Check:**
- [ ] Naming conventions specified
- [ ] Formatter configured
- [ ] Interface design rules documented

---

### Task 2.4: Create Example Implementations
**Owner:** Developer(s)  
**Effort:** 4-8 hours

For each standard, create a small code example demonstrating **correct usage**.

- [ ] **Structural example:**
  ```rust
  // Example: Hexagonal architecture - domain layer
  // File: system/target_system/domain/user.rs
  pub struct User {
      pub id: UserId,
      pub email: Email,
  }
  
  impl User {
      pub fn new(email: Email) -> Result<Self, DomainError> {
          // Business logic here
      }
  }
  ```

- [ ] **Behavioral example (error handling):**
  ```rust
  // Example: Result-based error handling
  pub fn load_user(id: UserId) -> Result<User, AppError> {
      let db = Database::connect()
          .map_err(|e| AppError::IoError(e))?;
      
      db.find_user(id)
          .ok_or(AppError::NotFound(format!("User {}", id)))
  }
  ```

- [ ] **Behavioral example (logging):**
  ```rust
  // Example: Structured logging at entry/exit
  pub fn process_request(req: Request) -> Result<Response, AppError> {
      log::info!("Processing request: {:?}", req);
      let result = internal_logic(req)?;
      log::info!("Request processed successfully");
      Ok(result)
  }
  ```

- [ ] **Code example (naming):**
  ```rust
  // Example: snake_case functions, PascalCase types
  pub fn calculate_total_price(items: &[LineItem]) -> Money {
      items.iter().map(|item| item.price).sum()
  }
  ```

- [ ] Save examples to `docs/examples/` or include in `05_target_standards.md`

**Completion Check:**
- [ ] At least one example per standard
- [ ] Examples compile and run
- [ ] Examples referenced in standards doc

---

### Task 2.5: Review & Approval
**Owner:** Migration Lead + Team  
**Effort:** 2-4 hours

- [ ] Schedule standards review meeting
- [ ] Present standards to team:
  - [ ] Rationale for each standard
  - [ ] Trade-offs considered
  - [ ] Examples demonstrating usage
- [ ] Collect feedback:
  - [ ] Are standards too strict? Too loose?
  - [ ] Are examples clear?
  - [ ] Any missing standards?
- [ ] Revise standards based on feedback
- [ ] Obtain formal approval:
  - [ ] Architect sign-off
  - [ ] Tech Lead sign-off
  - [ ] Stakeholder sign-off (if required)
- [ ] Mark `05_target_standards.md` as "Approved" with date and approvers

**Completion Check:**
- [ ] Standards reviewed by team
- [ ] Feedback incorporated
- [ ] Formal approval obtained

---

## Exit Criteria (Phase 2 Complete)

- [ ] **`05_target_standards.md` complete** with:
  - [ ] Structural rules (architecture, modules)
  - [ ] Behavioral rules (errors, logging, transactions)
  - [ ] Code rules (naming, formatting, interfaces)
- [ ] **Example implementations exist** for each standard
- [ ] **Examples compile** and demonstrate correct usage
- [ ] **Standards reviewed** and approved by team
- [ ] **Formatter configured** and pre-commit hook added

**Gate Keeper:** Architect + Tech Lead must approve before Phase 3.

---

## AI Agent Rules (Phase 2)

### Allowed Actions
✅ Research target language/framework best practices  
✅ Create example code demonstrating standards  
✅ Update `05_target_standards.md`  
✅ Create architecture diagrams  

### Prohibited Actions
❌ Modify Reference System (RS) code  
❌ Create Conformance Layer (CL) code  
❌ Modify existing standards without approval  
❌ Apply standards to RS (defer to Phase 4)  

### Agent Prompt Template
```markdown
You are assisting with Phase 2 of a migration: Target Standards Declaration.

Your task: {{task_description}}

Context:
- Target language: {{target_language}}
- Target framework: {{target_framework}}
- Migration scope: {{scope}}

Rules:
1. Research best practices for {{target_language}}
2. Define standards in 05_target_standards.md
3. Create code examples demonstrating each standard
4. Do NOT modify RS code
5. Do NOT apply standards yet (Phase 4)

Output:
- Updated 05_target_standards.md
- Example code in docs/examples/
```

---

## Common Pitfalls

1. **Over-specifying standards:** Too rigid, hard to follow → reduce team velocity
2. **Under-specifying standards:** Too loose, inconsistent code → defeats purpose
3. **Not providing examples:** Standards ambiguous → developers guess intent
4. **Skipping review:** Standards imposed top-down → low buy-in
5. **Not configuring formatter:** Standards not enforced → drift over time

---

## Validation Checklist

```bash
# Verify standards document exists
test -f context/05_target_standards.md && echo "✓ Standards doc exists" || echo "✗ Missing standards"

# Verify examples compile
cd docs/examples
cargo build --examples && echo "✓ Examples compile" || echo "✗ Examples broken"

# Verify formatter configured
test -f .rustfmt.toml || test -f .prettierrc && echo "✓ Formatter config exists" || echo "✗ No formatter config"
```

---

## Rollback Procedure

If Phase 2 cannot be completed:

1. **Identify blocker:**
   - Team disagrees on architectural pattern?
   - No consensus on error handling?
   - Standards too complex?
2. **Escalate:**
   - Schedule architecture decision record (ADR) meeting
   - Consult external experts if needed
3. **Revise standards:**
   - Simplify if too complex
   - Add rationale if unclear
4. **Pause migration:** Do NOT proceed to Phase 3 until standards approved

---

## Success Metrics

- **Standard completeness:** All 3 categories (structural, behavioral, code) documented
- **Example coverage:** ≥1 example per standard
- **Team approval:** 100% sign-off required
- **Formatter compliance:** 100% of code passes formatter check

---

## References

- **Parent Guide:** `learning/templates/migration/phases/README.md`
- **Context File:** `context/05_target_standards.md`
- **Architecture Patterns:** `learning/knowledge-base/architecture/`
- **Error Handling:** `learning/best-practices/error-handling/`
- **Next Phase:** `phase-3-conformance-layer.md`
