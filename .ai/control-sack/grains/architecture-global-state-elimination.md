# Architecture: Global State Elimination

**Category:** Architecture  
**Scope:** Language-agnostic  
**Authority:** Generic steering → Spawn language-specific versions as needed

---

## 1. Purpose

**When to Apply:**
- New feature development with shared dependencies
- Refactoring code with testing difficulties
- Addressing concurrency bugs or race conditions
- Improving code modularity and boundary clarity
- Preparing for multi-tenancy or parallel execution

**Goal:** Replace global state with explicit dependency management, improving testability, concurrency safety, and code clarity.

---

## 2. Problem Statement

### Core Issues with Global State

| Problem | Impact | Example |
|---------|--------|---------|
| **Hidden Dependencies** | Function signatures lie about requirements | `processUser()` secretly uses global DB connection |
| **Testing Complexity** | Shared state between tests, setup/teardown burden | Test A pollutes cache, Test B fails |
| **Concurrency Hazards** | Race conditions, unpredictable behavior | Two threads modify global config simultaneously |
| **Initialization Order** | Fragile startup sequences, circular dependencies | Module A initializes before Module B, crashes |
| **Tight Coupling** | Cannot swap implementations, hard to refactor | All code tied to single global logger implementation |
| **Violation of Principles** | Breaks Dependency Inversion, LSP, SRP | Global state creates implicit contracts |

### Common Anti-patterns

1. **Service Locator Pattern**
   ```
   // Anti-pattern: Global registry
   function getService(name) { return GLOBAL_REGISTRY[name]; }
   ```

2. **Ambient Context**
   ```
   // Anti-pattern: Implicit thread-local or module-level state
   setCurrentUser(user);  // Stored globally
   processRequest();       // Uses global current user
   ```

3. **Static/Module-level Singletons**
   ```
   // Anti-pattern: One instance for entire application
   static Database instance = new Database();
   ```

4. **Mutable Global Configuration**
   ```
   // Anti-pattern: Config can be modified anywhere
   GLOBAL_CONFIG.timeout = 5000;
   ```

---

## 3. Assessment Checklist

### Identifying Global State

Run these checks across your codebase:

- [ ] **Singleton Patterns** — Classes with `getInstance()` or equivalent static access
- [ ] **Module-level Variables** — Variables declared at file/module scope (mutable or lazy-initialized)
- [ ] **Static Fields** — Class-level state shared across all instances
- [ ] **Global Registries** — Maps/dictionaries for service lookup
- [ ] **Thread-local Storage** — Implicit context propagation via thread variables
- [ ] **Process-level State** — Environment variables mutated at runtime
- [ ] **Hidden I/O** — Functions performing I/O without declaring dependencies

### Language-Specific Indicators

| Language | Look For |
|----------|----------|
| **Rust** | `static`, `OnceLock`, `Mutex<T>` at module level, `lazy_static!` |
| **TypeScript/JavaScript** | Module-level `const`/`let` with mutable state, default exports of instances |
| **Go** | Package-level `var`, `init()` functions, `sync.Once` |
| **Python** | Module-level variables, `__init__.py` side effects |
| **Java/C#** | Static fields, singleton classes, DI container as service locator |

### Detection Commands

```bash
# Find singleton patterns (adjust for language)
rg "getInstance|Singleton|static.*instance"

# Find module-level mutable state
rg "^(static|let|var|mut)\s+\w+\s*[:=]" --type [lang]

# Find global registries
rg "REGISTRY|GLOBAL_|APP_STATE"
```

---

## 4. Elimination Strategies

### Strategy 1: Constructor Injection (Preferred)

**Before:**
```
function processOrder(orderId) {
    const db = getGlobalDatabase();
    const logger = getGlobalLogger();
    // ... use db and logger
}
```

**After:**
```
class OrderProcessor {
    constructor(database, logger) {
        this.database = database;
        this.logger = logger;
    }
    
    processOrder(orderId) {
        // ... use this.database and this.logger
    }
}
```

**Benefits:** Dependencies explicit, testable with mocks, no hidden state.

---

### Strategy 2: Scoped Containers (Request/Session Scope)

Replace global singletons with scoped instances:

**Before:**
```
static UserContext CURRENT_USER;  // Global, one user at a time
```

**After:**
```
class RequestContext {
    constructor(user, session) {
        this.user = user;
        this.session = session;
    }
}

// Each request gets its own context
function handleRequest(req) {
    const ctx = new RequestContext(req.user, req.session);
    return processRequest(ctx);
}
```

**Benefits:** Supports concurrency, clear lifetime boundaries.

---

### Strategy 3: Context Passing (Functional Approach)

**Before:**
```
setGlobalConfig({ timeout: 5000 });
callService();  // Uses global config
```

**After:**
```
function callService(config) {
    // ... use config parameter
}

const config = { timeout: 5000 };
callService(config);
```

**Benefits:** Pure functions, easy to trace data flow.

---

### Strategy 4: Dependency Inversion with Traits/Interfaces

Decouple from concrete implementations:

**Before:**
```
static Logger logger = FileLogger.instance();
```

**After:**
```
interface Logger {
    log(message);
}

class Service {
    constructor(logger: Logger) {
        this.logger = logger;
    }
}

// Can inject FileLogger, ConsoleLogger, MockLogger, etc.
```

**Benefits:** Swap implementations, test with mocks.

---

## 5. Migration Path

### Incremental Replacement (Zero Downtime)

**Phase 1: Introduce Abstraction (No Breaking Changes)**
1. Create interface/trait for global dependency
2. Add optional constructor parameter (default to global for now)
3. Existing code continues using global

**Phase 2: Gradual Adoption**
1. New code passes dependencies explicitly
2. Refactor high-value modules (tests, critical paths)
3. Metrics: Track % of calls using injection vs. global

**Phase 3: Deprecation**
1. Mark global access as deprecated
2. CI/CD warns on new global usages
3. Migration guide for remaining consumers

**Phase 4: Removal**
1. Delete global state infrastructure
2. All dependencies injected
3. Update documentation

### Example Migration

**Step 1: Add Shim**
```
class Database {
    constructor(config) { ... }
}

// Temporary global (marked deprecated)
let _GLOBAL_DB = null;
function getGlobalDB() {
    if (!_GLOBAL_DB) _GLOBAL_DB = new Database(loadConfig());
    return _GLOBAL_DB;
}
```

**Step 2: Refactor Callers**
```
// Old code (still works)
function oldFunction() {
    const db = getGlobalDB();
}

// New code (preferred)
class NewService {
    constructor(db) {
        this.db = db;
    }
}
```

**Step 3: Remove Global**
```
// Delete getGlobalDB() once all callers migrated
```

---

## 6. Testing Improvements

### Before Global State Elimination

```
test("processOrder") {
    setupGlobalDatabase();  // Expensive, shared
    setupGlobalLogger();
    
    processOrder(123);
    
    // Must clean up or next test fails
    teardownGlobalDatabase();
}
```

**Problems:**
- Tests cannot run in parallel (shared state)
- Slow setup/teardown
- Flaky tests due to pollution

---

### After Global State Elimination

```
test("processOrder") {
    const mockDB = new MockDatabase();
    const mockLogger = new MockLogger();
    const processor = new OrderProcessor(mockDB, mockLogger);
    
    processor.processOrder(123);
    
    // No teardown, no pollution
}
```

**Benefits:**
- **Parallel Execution** — Each test has isolated dependencies
- **Fast** — Mock objects, no real DB connections
- **Deterministic** — No shared state between tests
- **Clear Dependencies** — Constructor shows exactly what's needed

---

## 7. Exceptions (Acceptable Global State)

### When Global State is Reasonable

| Use Case | Justification | Guidelines |
|----------|---------------|------------|
| **Logging Infrastructure** | Performance, ubiquity | Immutable after init, or use structured context passing |
| **Feature Flags** | Read-only configuration | Load once at startup, never mutate |
| **Metrics/Telemetry** | Low-level, cross-cutting | Use thread-safe collectors, consider context-based |
| **Constants** | Truly immutable values | Must be compile-time or init-time constants |
| **Process-level Config** | Environment variables (read-only) | Load once, validate early, never write |

### Rules for Acceptable Globals

1. **Immutability** — Global state must be read-only after initialization
2. **Thread-Safety** — If mutable, must use proper synchronization
3. **Initialization Order** — No circular dependencies, fail-fast on errors
4. **Testing Escape Hatch** — Provide way to override in tests (e.g., inject mock logger)

**Example: Acceptable Global Logger**
```
// Initialized once at startup
static LOGGER = createLogger(config);

// Usage: Read-only access
LOGGER.info("message");

// Testing: Allow override
function setLoggerForTest(mockLogger) {
    LOGGER = mockLogger;  // Only in test mode
}
```

---

## 8. Language-Specific Investigation

### When to Create Language-Specific Steering

If working in a specific language, create:

```
.ai/control-sack/grains/architecture-global-state-[language].md
```

**Include:**
- Language-specific patterns (e.g., Rust's `Arc<Mutex<T>>`, TypeScript module singletons)
- Idiomatic DI approaches (e.g., Rust's builder pattern, TypeScript decorators)
- Standard library helpers (e.g., Go's `context.Context`, Python's `contextlib`)
- Testing frameworks and mocking libraries
- Migration examples from real codebases

**Reference this generic steering:**
```markdown
See: `.ai/control-sack/grains/architecture-global-state-elimination.md` for principles.
This document applies those principles to [Language].
```

---

## 9. Decision Tree

```
Does code use global state?
├─ No → ✅ Good, maintain this
└─ Yes → Is it acceptable per Section 7?
    ├─ Yes (logging, constants, etc.) → ✅ Document justification, ensure immutability
    └─ No → Apply elimination strategy
        ├─ New code → Use Constructor Injection (Strategy 1)
        ├─ Legacy code → Incremental Migration (Section 5)
        └─ Complex system → Consider Scoped Containers (Strategy 2)
```

---

## 10. Related Steering

- `architecture-dependency-injection.md` — DI patterns and containers
- `architecture-bounded-contexts.md` — Module boundaries and state ownership
- `quality-testing-unit-isolation.md` — Writing isolated unit tests
- `concurrency-shared-state.md` — Thread-safety patterns
- `refactoring-legacy-boundaries.md` — Working with existing codebases

---

## 11. Success Metrics

Track progress on global state elimination:

- **Coverage:** % of modules using dependency injection
- **Test Speed:** Reduction in test suite runtime (parallel execution)
- **Test Flakiness:** Reduction in non-deterministic test failures
- **Initialization Time:** Faster startup (fewer global init sequences)
- **Code Churn:** Less cross-module coupling (measured by dependency graphs)

---

**Last Updated:** {{DATE}}  
**Applies To:** All languages and frameworks  
**Supersedes:** N/A (new steering)
