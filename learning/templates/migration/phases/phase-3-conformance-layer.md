# Phase 3: Conformance Boundary Introduction

**Phase:** 3 of 6  
**Prerequisites:** Phase 2 complete (standards defined and approved)  
**Estimated Effort:** 1-2 weeks (small), 2-3 weeks (medium), 3-4 weeks (large)  
**Next Phase:** Phase 4 (Alignment Without Movement)

---

## Objectives

Create an **isolation layer** between Reference System (RS) and Target System (TS):

1. **Define ports/interfaces** in Target System (TS defines contracts)
2. **Create adapter stubs** in Conformance Layer (CL)
3. **Implement adapters** that call RS
4. **Update mapping tables** with type/error/API translations
5. **Wire TS to use CL** which delegates to RS

**Exit Criteria:** CL exists, all RS functionality accessible through CL, TS can call CL.

---

## Directory Structure

```
system/
  reference_system/      # Faithful behavior (from Phase 1) - FROZEN
  conformance_layer/     # Translators/adapters (NEW in Phase 3)
    adapters/            # RS → TS adapters
    ports/               # Interface definitions (trait/protocol/interface)
  target_system/         # Standards-compliant (shell/stubs for now)
    domain/              # Core business logic (stubs)
    application/         # Use cases (stubs)
    infrastructure/      # External adapters (use CL for now)
```

**Key Principle:** TS → CL → RS (TS never calls RS directly)

---

## Tasks

### Task 3.1: Define Ports/Interfaces in Target System
**Owner:** Architect + Developer  
**Effort:** 1-2 days

**Goal:** Define the contracts that TS will use (TS defines "what", CL implements "how").

- [ ] Identify public API from RS (use `03_behavioral_contracts.md`)
- [ ] For each RS module, define corresponding TS port (interface/trait):
  ```rust
  // Example: User repository port
  // File: system/target_system/domain/ports/user_repository.rs
  pub trait UserRepository {
      fn find_user(&self, id: UserId) -> Result<User, DomainError>;
      fn save_user(&self, user: &User) -> Result<(), DomainError>;
  }
  ```
- [ ] Define ports for:
  - [ ] Domain logic (business rules)
  - [ ] Data access (repositories, queries)
  - [ ] External services (HTTP clients, file I/O)
  - [ ] Infrastructure (logging, metrics)
- [ ] Use types from `05_target_standards.md` (error types, domain types)
- [ ] Document port signatures in `06_mapping_tables.md` under "API Mappings"

**Completion Check:**
- [ ] All RS public functions have corresponding TS ports
- [ ] Port signatures use TS types (not RS types)
- [ ] Ports documented in `target_system/domain/ports/`

---

### Task 3.2: Create Adapter Stubs in Conformance Layer
**Owner:** Developer(s)  
**Effort:** 2-3 days

**Goal:** Create empty adapter implementations that will bridge TS ↔ RS.

- [ ] For each port defined in Task 3.1, create an adapter stub:
  ```rust
  // Example: UserRepositoryAdapter (stub)
  // File: system/conformance_layer/adapters/user_repository_adapter.rs
  pub struct UserRepositoryAdapter {
      // Will hold reference to RS implementation
  }
  
  impl UserRepository for UserRepositoryAdapter {
      fn find_user(&self, id: UserId) -> Result<User, DomainError> {
          todo!("Implement RS call in Task 3.3")
      }
      
      fn save_user(&self, user: &User) -> Result<(), DomainError> {
          todo!("Implement RS call in Task 3.3")
      }
  }
  ```
- [ ] Create stubs for all ports (build will fail, OK for now)
- [ ] Organize adapters by module:
  ```
  conformance_layer/
    adapters/
      user_repository_adapter.rs
      file_system_adapter.rs
      http_client_adapter.rs
  ```

**Completion Check:**
- [ ] One adapter stub per port
- [ ] Stubs compile (with `todo!()` macros or equivalent)
- [ ] Adapter organization matches port organization

---

### Task 3.3: Implement Adapters That Call RS
**Owner:** Developer(s)  
**Effort:** 5-10 days (small), 2-3 weeks (medium), 3-4 weeks (large)

**Goal:** Fill in adapter implementations to delegate to RS.

#### For Each Adapter:

1. **Import RS module:**
   ```rust
   use crate::reference_system::user_repository as rs_user_repo;
   ```

2. **Translate TS types → RS types:**
   ```rust
   fn find_user(&self, id: UserId) -> Result<User, DomainError> {
       // Convert TS UserId → RS UserId
       let rs_id = id.into(); // Implement Into trait or manual conversion
       
       // Call RS
       let rs_user = rs_user_repo::find_user(rs_id)
           .map_err(|e| self.map_error(e))?;
       
       // Convert RS User → TS User
       let ts_user = User::from(rs_user);
       
       Ok(ts_user)
   }
   ```

3. **Map errors (RS error types → TS error types):**
   ```rust
   fn map_error(&self, e: RSError) -> DomainError {
       match e {
           RSError::NotFound => DomainError::NotFound("User not found".into()),
           RSError::IoError(io_err) => DomainError::Infrastructure(io_err),
           // Add more mappings
       }
   }
   ```

4. **Document type conversions in `06_mapping_tables.md`:**
   | RS Type | TS Type | Conversion Logic |
   |---------|---------|------------------|
   | `RSUserId(i64)` | `UserId(Uuid)` | Generate UUID from i64 seed |
   | `RSError::NotFound` | `DomainError::NotFound` | Direct mapping |

- [ ] Implement all adapters (remove `todo!()` macros)
- [ ] Handle all error cases
- [ ] Add logging at adapter boundaries (per `05_target_standards.md`)
- [ ] Write unit tests for adapters:
  ```rust
  #[test]
  fn test_user_repository_adapter_find_user() {
      let adapter = UserRepositoryAdapter::new();
      let user = adapter.find_user(UserId::new()).unwrap();
      assert_eq!(user.id, UserId::new());
  }
  ```

**Completion Check:**
- [ ] All adapters implemented (no `todo!()`)
- [ ] All type conversions documented in `06_mapping_tables.md`
- [ ] Adapter unit tests pass

---

### Task 3.4: Update Mapping Tables
**Owner:** Developer(s)  
**Effort:** 1-2 days

**Goal:** Document all translations in `06_mapping_tables.md`.

- [ ] **Type mappings:**
  | RS Type | TS Type | Conversion Logic | Notes |
  |---------|---------|------------------|-------|
  | `RSUserId(i64)` | `UserId(Uuid)` | `Uuid::from_u64_pair(id, 0)` | Deterministic UUID generation |

- [ ] **Error mappings:**
  | RS Error | TS Error | Context Added |
  |----------|----------|---------------|
  | `RSError::NotFound` | `DomainError::NotFound(msg)` | "User not found" |

- [ ] **API mappings:**
  | RS Function | TS Port Method | Adapter |
  |-------------|----------------|---------|
  | `rs_user_repo::find_user(id)` | `UserRepository::find_user(id)` | `UserRepositoryAdapter` |

- [ ] **State/data structure mappings:**
  | RS Structure | TS Structure | Differences |
  |--------------|--------------|-------------|
  | `RSUser { id, name }` | `User { id, email, name }` | TS adds `email` field (default to empty) |

**Completion Check:**
- [ ] All mapping tables complete
- [ ] All conversions documented
- [ ] No undocumented translations in adapter code

---

### Task 3.5: Wire TS to Use CL (Which Calls RS)
**Owner:** Developer(s)  
**Effort:** 2-3 days

**Goal:** Set up dependency injection so TS uses CL adapters.

- [ ] Create TS application shell:
  ```rust
  // File: system/target_system/application/app.rs
  pub struct App {
      user_repo: Box<dyn UserRepository>,
  }
  
  impl App {
      pub fn new(user_repo: Box<dyn UserRepository>) -> Self {
          Self { user_repo }
      }
      
      pub fn get_user(&self, id: UserId) -> Result<User, DomainError> {
          self.user_repo.find_user(id)
      }
  }
  ```

- [ ] Wire up CL adapters in main/initialization:
  ```rust
  // File: system/target_system/main.rs
  fn main() {
      let user_repo = Box::new(UserRepositoryAdapter::new());
      let app = App::new(user_repo);
      
      // Use app (which uses CL, which uses RS)
      let user = app.get_user(UserId::new()).unwrap();
      println!("User: {:?}", user);
  }
  ```

- [ ] Verify dependency flow: `TS → CL → RS`
  - [ ] TS never imports RS directly
  - [ ] TS only depends on port traits
  - [ ] CL implements ports by calling RS

**Completion Check:**
- [ ] TS builds successfully
- [ ] TS runs and delegates to RS via CL
- [ ] Dependency graph verified (no direct TS → RS imports)

---

## Exit Criteria (Phase 3 Complete)

- [ ] **Conformance Layer directory exists**
- [ ] **All RS functionality accessible** through CL adapters
- [ ] **Target System can call CL** (TS → CL → RS wired)
- [ ] **Mapping tables complete** in `06_mapping_tables.md`
- [ ] **Adapter unit tests pass**
- [ ] **Dependency graph correct:** TS → CL → RS (no direct TS → RS)

**Gate Keeper:** Tech Lead must verify architecture before Phase 4.

---

## AI Agent Rules (Phase 3)

### Allowed Actions
✅ Create Conformance Layer code  
✅ Create Target System ports/interfaces  
✅ Implement adapters (CL code)  
✅ Update `06_mapping_tables.md`  
✅ Write adapter unit tests  

### Prohibited Actions
❌ Modify Reference System (RS) code  
❌ Move code from RS to TS (defer to Phase 5)  
❌ Bypass CL (TS must NOT call RS directly)  
❌ Apply TS standards to RS (RS stays frozen)  

### Agent Prompt Template
```markdown
You are assisting with Phase 3 of a migration: Conformance Layer Creation.

Your task: {{task_description}}

Context:
- RS location: system/reference_system/
- CL location: system/conformance_layer/
- TS location: system/target_system/
- Standards: context/05_target_standards.md

Rules:
1. Create ports in TS (define contracts)
2. Create adapters in CL (implement contracts)
3. Adapters MUST delegate to RS
4. Document type conversions in 06_mapping_tables.md
5. Do NOT modify RS code
6. Do NOT move code from RS to TS yet

Output:
- TS ports in target_system/domain/ports/
- CL adapters in conformance_layer/adapters/
- Updated 06_mapping_tables.md
- Adapter unit tests
```

---

## Common Pitfalls

1. **Bypassing CL:** TS calling RS directly → breaks isolation, Phase 5 impossible
2. **Leaking RS types into TS:** TS using `RSError` → defeats purpose of CL
3. **Incomplete mapping tables:** Undocumented conversions → hard to debug Phase 5
4. **No adapter tests:** Bugs discovered late in Phase 5
5. **Over-complex adapters:** Business logic in adapters → should be in TS domain

---

## Validation Checklist

```bash
# Verify CL directory exists
test -d system/conformance_layer && echo "✓ CL exists" || echo "✗ Missing CL"

# Verify TS builds
cd system/target_system
cargo build && echo "✓ TS builds" || echo "✗ Build failed"

# Verify adapter tests pass
cargo test --package conformance_layer && echo "✓ Adapter tests pass" || echo "✗ Tests failed"

# Verify no direct TS → RS imports
! grep -r "use.*reference_system" system/target_system/ && echo "✓ No direct RS imports" || echo "✗ Direct RS imports found"
```

---

## Rollback Procedure

If Phase 3 cannot be completed:

1. **Identify blocker:**
   - Type conversions too complex?
   - RS API too unstable?
   - Adapter logic too intricate?
2. **Escalate to Phase 2:**
   - Revise TS standards if incompatible with RS
   - Simplify port definitions
3. **Pause migration:** Do NOT proceed to Phase 4 until CL stable

---

## Success Metrics

- **Adapter coverage:** 100% of RS public API wrapped
- **Type mapping completeness:** All conversions documented
- **Test pass rate:** 100% of adapter unit tests pass
- **Dependency isolation:** 0 direct TS → RS imports

---

## References

- **Parent Guide:** `learning/templates/migration/phases/README.md`
- **Mapping Tables:** `context/06_mapping_tables.md`
- **Adapter Pattern:** `learning/knowledge-base/architecture/adapter-pattern.md`
- **Next Phase:** `phase-4-alignment.md`
