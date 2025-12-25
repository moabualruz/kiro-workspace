# Global State Patterns: Problems and Elimination Strategies

**Category:** Architecture Best Practices  
**Last Updated:** 2025-12-25  
**Related:** [Dependency Injection](./dependency-injection.md), [Testing Patterns](../code-quality/testing-patterns.md)

## Overview

Global state refers to mutable or lazily-initialized data accessible from anywhere in a program without explicit passing through function parameters or object constructors. While convenient, it creates hidden dependencies, testing difficulties, and concurrency issues.

---

## 1. Types of Global State

### 1.1 Static/Module-Level Variables

**Rust:**
```rust
// Anti-pattern
static mut COUNTER: i32 = 0;

fn increment() {
    unsafe {
        COUNTER += 1; // Unsafe, race conditions
    }
}
```

**TypeScript:**
```typescript
// Anti-pattern
let currentUser: User | null = null;

export function setUser(user: User) {
    currentUser = user; // Global mutable state
}
```

**Go:**
```go
// Anti-pattern
package config

var Database *sql.DB // Package-level global

func Init() {
    Database = sql.Open(...) // Order-dependent initialization
}
```

### 1.2 Singletons (Lazy Initialized)

**Rust (lazy_static):**
```rust
// Anti-pattern
lazy_static! {
    static ref CONFIG: Mutex<Config> = Mutex::new(Config::default());
}

fn use_config() {
    let config = CONFIG.lock().unwrap(); // Hidden dependency
}
```

**TypeScript:**
```typescript
// Anti-pattern
class Logger {
    private static instance: Logger;
    
    static getInstance(): Logger {
        if (!this.instance) {
            this.instance = new Logger();
        }
        return this.instance;
    }
}
```

**Python:**
```python
# Anti-pattern
class DatabaseConnection:
    _instance = None
    
    def __new__(cls):
        if cls._instance is None:
            cls._instance = super().__new__(cls)
        return cls._instance
```

### 1.3 Ambient Contexts

**Rust (thread_local):**
```rust
// Anti-pattern
thread_local! {
    static REQUEST_ID: RefCell<Option<String>> = RefCell::new(None);
}

fn log_message(msg: &str) {
    REQUEST_ID.with(|id| {
        // Relies on ambient context being set
    });
}
```

**Python:**
```python
# Anti-pattern
import contextvars

request_context = contextvars.ContextVar('request')

def get_current_user():
    ctx = request_context.get() # Ambient dependency
    return ctx.user
```

### 1.4 Global Containers (Service Locator)

**TypeScript:**
```typescript
// Anti-pattern
class ServiceLocator {
    private static services = new Map<string, any>();
    
    static register(name: string, service: any) {
        this.services.set(name, service);
    }
    
    static resolve<T>(name: string): T {
        return this.services.get(name); // Hidden dependency
    }
}
```

---

## 2. Problems with Global State

### 2.1 Hidden Dependencies

**Problem:** Function signatures don't reveal true dependencies.

```rust
// What does this function depend on?
fn process_order(order: Order) -> Result<(), Error> {
    // Hidden: depends on global DATABASE, CONFIG, LOGGER
    let config = CONFIG.lock().unwrap();
    let db = DATABASE.lock().unwrap();
    // ...
}
```

**Impact:**
- Cannot understand requirements from signature alone
- Difficult to reuse in different contexts
- Breaking changes invisible to callers

### 2.2 Testing Difficulty

**Problem:** Cannot isolate units under test.

```typescript
// Anti-pattern: untestable
export let cache: Map<string, any> = new Map();

export function getUser(id: string): User {
    if (cache.has(id)) {
        return cache.get(id);
    }
    // Fetch and cache...
}

// Test isolation impossible:
test('getUser fetches from API', () => {
    // Previous test may have polluted cache
    const user = getUser('123'); // May return cached value
});
```

### 2.3 Concurrency Issues

**Problem:** Shared mutable state requires synchronization.

```rust
// Anti-pattern: race condition
static mut METRICS: Vec<Metric> = Vec::new();

fn record_metric(metric: Metric) {
    unsafe {
        METRICS.push(metric); // Data race!
    }
}
```

**Impact:**
- Race conditions and data corruption
- Performance bottlenecks from locking
- Deadlock potential with multiple locks

### 2.4 Order-Dependent Initialization

**Problem:** Initialization order matters but isn't enforced.

```go
// Anti-pattern
package app

var Logger *log.Logger
var Database *sql.DB

func InitLogger() {
    Logger = log.New(...) // Must be called first
}

func InitDatabase() {
    Database = sql.Open(...)
    Logger.Info("Database initialized") // Panic if Logger not initialized!
}
```

### 2.5 Memory Leaks

**Problem:** Global state never freed, persists for application lifetime.

```typescript
// Anti-pattern
const eventListeners: Array<() => void> = [];

export function registerListener(fn: () => void) {
    eventListeners.push(fn); // Never cleaned up
}
```

---

## 3. Common Global State Patterns by Language

### Rust

| Pattern | Example | Risk Level |
|---------|---------|------------|
| `static mut` | `static mut COUNT: i32` | **High** (unsafe) |
| `OnceLock` | `static CONFIG: OnceLock<Config>` | **Medium** (initialization ordering) |
| `lazy_static!` | `lazy_static! { static ref DB: Mutex<...> }` | **Medium** (hidden deps) |
| `thread_local!` | `thread_local! { static CTX: ... }` | **Medium** (ambient context) |

### TypeScript/JavaScript

| Pattern | Example | Risk Level |
|---------|---------|------------|
| Module exports | `export const config = {...}` | **Low** (if immutable) |
| Singleton class | `class DB { static instance }` | **High** (mutable state) |
| Module-level let | `let currentUser: User` | **High** (mutable) |
| Global variables | `window.appConfig` | **High** (pollution) |

### Go

| Pattern | Example | Risk Level |
|---------|---------|------------|
| Package var | `var DB *sql.DB` | **High** (mutable) |
| `init()` functions | `func init() { ... }` | **Medium** (order dependent) |
| `sync.Once` | `var once sync.Once` | **Medium** (lazy init) |

### Python

| Pattern | Example | Risk Level |
|---------|---------|------------|
| Module globals | `db_connection = None` | **High** (mutable) |
| Singleton decorator | `@singleton class Config` | **High** (hidden deps) |
| `contextvars` | `request_var = ContextVar(...)` | **Medium** (ambient) |

---

## 4. Elimination Strategies

### 4.1 Constructor Injection

**Before (Global):**
```rust
// Anti-pattern
static DB: OnceLock<Database> = OnceLock::new();

struct UserService;

impl UserService {
    fn get_user(&self, id: i64) -> Result<User, Error> {
        let db = DB.get().unwrap(); // Hidden dependency
        db.query_user(id)
    }
}
```

**After (Injection):**
```rust
// Better: explicit dependency
struct UserService {
    db: Database, // Dependency visible in struct
}

impl UserService {
    fn new(db: Database) -> Self {
        Self { db }
    }
    
    fn get_user(&self, id: i64) -> Result<User, Error> {
        self.db.query_user(id) // No global access
    }
}
```

### 4.2 Context/Scope Passing

**Before (Ambient):**
```typescript
// Anti-pattern
let currentRequestId: string | null = null;

export function setRequestId(id: string) {
    currentRequestId = id;
}

export function logError(message: string) {
    console.error(`[${currentRequestId}] ${message}`);
}
```

**After (Context Object):**
```typescript
// Better: pass context explicitly
interface RequestContext {
    requestId: string;
    logger: Logger;
}

export function logError(ctx: RequestContext, message: string) {
    ctx.logger.error(`[${ctx.requestId}] ${message}`);
}

// Or use middleware pattern
app.use((req, res, next) => {
    req.context = { requestId: uuid(), logger: new Logger() };
    next();
});
```

### 4.3 Dependency Injection Containers

**TypeScript Example:**
```typescript
// Better: centralized lifetime management
class Container {
    private services = new Map<symbol, any>();
    
    register<T>(token: symbol, factory: () => T): void {
        this.services.set(token, factory);
    }
    
    resolve<T>(token: symbol): T {
        const factory = this.services.get(token);
        return factory();
    }
}

// Usage
const DB_TOKEN = Symbol('Database');
const container = new Container();
container.register(DB_TOKEN, () => new Database(config));

class UserService {
    constructor(private db: Database) {} // Explicit in constructor
}

// Wire dependencies at composition root
const db = container.resolve<Database>(DB_TOKEN);
const userService = new UserService(db);
```

**Rust Example (Manual):**
```rust
// Application composition root
struct AppContext {
    db: Database,
    logger: Logger,
    cache: Cache,
}

impl AppContext {
    fn new(config: &Config) -> Result<Self, Error> {
        Ok(Self {
            db: Database::connect(&config.db_url)?,
            logger: Logger::new(&config.log_level),
            cache: Cache::new(config.cache_size),
        })
    }
}

// Services receive dependencies
struct UserService {
    db: Database,
    cache: Cache,
}

impl UserService {
    fn new(db: Database, cache: Cache) -> Self {
        Self { db, cache }
    }
}

// Wire at startup
fn main() -> Result<(), Error> {
    let config = Config::load()?;
    let ctx = AppContext::new(&config)?;
    
    let user_service = UserService::new(ctx.db.clone(), ctx.cache.clone());
    // ...
}
```

### 4.4 Parameter Object Pattern

**Before (Too Many Parameters):**
```go
// Anti-pattern: parameter explosion
func ProcessOrder(
    order Order,
    db *sql.DB,
    logger *log.Logger,
    cache *Cache,
    metrics *Metrics,
    config *Config,
) error {
    // ...
}
```

**After (Parameter Object):**
```go
// Better: group related dependencies
type OrderDependencies struct {
    DB      *sql.DB
    Logger  *log.Logger
    Cache   *Cache
    Metrics *Metrics
    Config  *Config
}

func ProcessOrder(order Order, deps OrderDependencies) error {
    deps.Logger.Info("Processing order")
    // ...
}
```

---

## 5. Migration Path

### Step-by-Step Elimination

**Step 1: Wrap Global in Accessor**
```rust
// Current global
static mut CONFIG: Option<Config> = None;

// Step 1: Create accessor
fn get_config() -> &'static Config {
    unsafe { CONFIG.as_ref().unwrap() }
}
```

**Step 2: Add Parameter to Direct Consumers**
```rust
// Before
fn validate_request(req: &Request) -> bool {
    let config = get_config(); // Global access
    req.size < config.max_size
}

// After
fn validate_request(req: &Request, config: &Config) -> bool {
    req.size < config.max_size // Parameter
}
```

**Step 3: Push Parameter Up Call Stack**
```rust
// Before
fn handle_request(req: Request) {
    if validate_request(&req) { // Implicit global dependency
        process_request(req);
    }
}

// After
fn handle_request(req: Request, config: &Config) {
    if validate_request(&req, config) { // Explicit parameter
        process_request(req, config);
    }
}
```

**Step 4: Remove Global When No Longer Accessed**
```rust
// Check: no more calls to get_config()
// Remove:
// static mut CONFIG: Option<Config> = None;

// All dependencies now explicit
fn main() {
    let config = Config::load();
    let app = App::new(config); // Injected at root
    app.run();
}
```

---

## 6. Acceptable Global State

### 6.1 Logging (Usually OK)

**Rationale:** Cross-cutting concern, rarely needs mocking.

```rust
// Acceptable: global logger
use tracing::{info, error};

fn process_data(data: &Data) {
    info!("Processing data"); // Global logger OK
    // ...
}
```

**When to avoid:**
- Need to capture logs in tests
- Need different log levels per module
- Testing log output itself

### 6.2 Feature Flags (With Care)

**Acceptable if:**
- Read-only after initialization
- Loaded at application startup
- Not changed during runtime

```typescript
// Acceptable: immutable feature flags
export const FEATURES = Object.freeze({
    newUI: process.env.FEATURE_NEW_UI === 'true',
    betaAPI: process.env.FEATURE_BETA_API === 'true',
});

// Usage
if (FEATURES.newUI) {
    renderNewUI();
}
```

### 6.3 Application-Wide Configuration

**Acceptable if:**
- Immutable after initialization
- Loaded once at startup
- Truly global (not module-specific)

```go
// Acceptable: read-only config
type Config struct {
    Port     int
    LogLevel string
}

var appConfig Config // Set once in main(), never modified

func init() {
    appConfig = loadConfig()
}
```

---

## 7. Testing Benefits After Elimination

### 7.1 Parallel Test Execution

**Before (Sequential Required):**
```typescript
// Anti-pattern: tests must run serially
let globalDB: Database;

test('create user', () => {
    globalDB = new Database(':memory:');
    // Test pollutes global state
});

test('fetch user', () => {
    // Depends on previous test's state!
});
```

**After (Parallel Safe):**
```typescript
// Better: each test isolated
test('create user', () => {
    const db = new Database(':memory:'); // Fresh instance
    const service = new UserService(db);
    // Test fully isolated
});

test('fetch user', async () => {
    const db = new Database(':memory:'); // Independent
    const service = new UserService(db);
    // Can run in parallel
});
```

### 7.2 No Test Isolation Issues

**Before (Shared State):**
```python
# Anti-pattern: test pollution
cache = {}

def get_user(id):
    if id in cache:
        return cache[id]
    user = fetch_user(id)
    cache[id] = user
    return user

# Test 1
def test_cache_miss():
    assert cache == {} # May fail if test 2 ran first
    get_user(1)

# Test 2
def test_cache_hit():
    cache[1] = User(id=1)
    assert get_user(1) == User(id=1)
```

**After (Injected State):**
```python
# Better: isolated state
class UserService:
    def __init__(self, cache):
        self.cache = cache
    
    def get_user(self, id):
        if id in self.cache:
            return self.cache[id]
        user = fetch_user(id)
        self.cache[id] = user
        return user

# Test 1
def test_cache_miss():
    service = UserService(cache={}) # Fresh state
    service.get_user(1)

# Test 2
def test_cache_hit():
    cache = {1: User(id=1)} # Independent state
    service = UserService(cache)
    assert service.get_user(1) == User(id=1)
```

### 7.3 Easy Mocking/Stubbing

**Before (Global Dependency):**
```rust
// Anti-pattern: hard to mock
static DB: OnceLock<Database> = OnceLock::new();

fn get_user(id: i64) -> Result<User, Error> {
    let db = DB.get().unwrap(); // Can't mock
    db.query_user(id)
}

// Testing requires real database or unsafe hacks
```

**After (Injected Dependency):**
```rust
// Better: easy mocking
trait UserRepository {
    fn query_user(&self, id: i64) -> Result<User, Error>;
}

struct UserService<R: UserRepository> {
    repo: R,
}

impl<R: UserRepository> UserService<R> {
    fn get_user(&self, id: i64) -> Result<User, Error> {
        self.repo.query_user(id)
    }
}

// Test with mock
struct MockRepo;
impl UserRepository for MockRepo {
    fn query_user(&self, id: i64) -> Result<User, Error> {
        Ok(User { id, name: "Test".into() })
    }
}

#[test]
fn test_get_user() {
    let service = UserService { repo: MockRepo };
    let user = service.get_user(1).unwrap();
    assert_eq!(user.name, "Test");
}
```

---

## Summary

### Quick Decision Matrix

| Scenario | Recommendation |
|----------|---------------|
| Database connection | **Inject** via constructor |
| Configuration values | **Inject** or pass context (immutable OK) |
| Logger | **Global acceptable** (use framework) |
| Feature flags | **Global acceptable** (if immutable) |
| Request context | **Pass explicitly** or use middleware |
| Caches | **Inject** (testability critical) |
| Metrics | **Inject** or global (if write-only) |

### Key Principles

1. **Make dependencies explicit** - Function signatures reveal requirements
2. **Compose at the root** - Wire dependencies in `main()` or composition root
3. **Prefer immutability** - Read-only global state less harmful
4. **Test early** - If hard to test, probably has hidden globals
5. **Migrate incrementally** - Wrap, parameterize, push up, remove

### Related Patterns

- [Dependency Injection](./dependency-injection.md)
- [Hexagonal Architecture](./hexagonal-architecture.md)
- [Testing Strategies](../code-quality/testing-strategies.md)
- [Concurrency Patterns](./concurrency-patterns.md)
