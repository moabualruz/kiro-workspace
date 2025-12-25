# Registry Pattern Steering

**Category:** Architecture  
**Pattern:** Registry (Extensibility Infrastructure)  
**Principle:** Open/Closed Principle (OCP)  
**Applies To:** All languages with dependency injection or reflection capabilities

---

## 1. Purpose

Use Registry Pattern when:

- **Plugin systems** need dynamic provider discovery
- **Extension points** must be added without modifying core code
- **Tool/command discovery** requires runtime enumeration
- **Factory selection** depends on runtime conditions
- **Feature toggles** control which implementations are active

**Core Value:** Achieve extensibility without modifying central dispatch logic.

---

## 2. Problem Statement

### Anti-Pattern: Hardcoded Dispatch

```
// Every new tool requires modifying this central function
function getTool(name: string): Tool {
  switch(name) {
    case "bash": return new BashTool();
    case "read": return new ReadTool();
    case "edit": return new EditTool();
    // Adding new tool = modifying this file (OCP violation)
  }
}
```

**Issues:**
- Violates Open/Closed Principle (modification required for extension)
- Tight coupling between core and all implementations
- No compile-time discovery of new plugins
- Testing requires mocking entire switch statement
- Merge conflicts in central dispatch file

### Solution: Registry Pattern

```
// Core never changes - plugins register themselves
registry.register("bash", BashTool);
registry.register("read", ReadTool);

// Usage unchanged
const tool = registry.get(name);
```

**Benefits:**
- Core code never modified for new plugins
- Plugins self-register (declarative)
- Type-safe lookup (when properly designed)
- Easy to mock/isolate in tests
- Feature flags integrate naturally

---

## 3. Use Cases

| Use Case | Example | Discovery Method |
|----------|---------|------------------|
| **Tool Systems** | LSP tools, CLI commands | Auto-discovery via attributes/decorators |
| **Provider Plugins** | Storage backends, auth providers | Configuration file + dynamic loading |
| **Format Handlers** | File parsers, serializers | File extension → handler mapping |
| **Validator Sets** | Rule engines, compliance checks | Package scanning at startup |
| **Feature Modules** | Conditional features behind flags | Registry + feature flag integration |

---

## 4. Implementation Pattern

### Core Components

**A. Registry Interface**
```
interface Registry<T> {
  register(key: string, value: T): void
  get(key: string): T | undefined
  getAll(): Map<string, T>
  has(key: string): boolean
}
```

**B. Registration Phase**
- **Link-time:** Compile-time discovery (Rust `inventory`, C++ static init)
- **Runtime startup:** Scan packages/modules (Python entry points, Go `init()`)
- **Configuration-driven:** Load from config file (TOML, JSON, YAML)

**C. Lookup Phase**
```
// Direct lookup
const handler = registry.get("json");

// Fallback chain
const handler = registry.get(format) ?? registry.get("default");

// Iteration (for help/discovery)
for (const [name, tool] of registry.getAll()) {
  console.log(`Available: ${name}`);
}
```

**D. Lifecycle**
1. **Registration:** Plugins declare themselves (early in startup)
2. **Validation:** Registry validates all registrations (fail-fast)
3. **Lookup:** Core retrieves by key (runtime)
4. **Execution:** Invoke retrieved implementation

---

## 5. Auto-Discovery Variations

### Link-Time Discovery
**Best for:** Compiled languages with static analysis

- **Rust:** `inventory` crate (compile-time registration)
- **C++:** Static constructor pattern
- **Benefit:** Zero runtime cost, all plugins known at compile-time

```rust
// Rust example (conceptual)
inventory::submit! {
    Tool::new("bash", BashTool::execute)
}
```

### Runtime Scanning
**Best for:** Dynamic languages, plugin directories

- **Python:** `entry_points` in setup.py
- **Go:** `init()` functions in imported packages
- **Node.js:** Directory scan + `require()`

```python
# Python example (conceptual)
# setup.py
entry_points={
    'myapp.tools': [
        'bash = myapp.tools.bash:BashTool',
    ]
}
```

### Configuration-Based
**Best for:** User-extensible systems

```toml
# .config/tools.toml
[[tool]]
name = "bash"
handler = "builtin::bash"
enabled = true

[[tool]]
name = "custom"
handler = "plugin::custom"
enabled = false
```

---

## 6. Type Safety Considerations

### Challenge: Dynamic Lookup vs Static Types

**Problem:**
```typescript
// Loses type information
const tool = registry.get("bash"); // type: Tool | undefined
```

**Solutions:**

**A. Typed Keys (Phantom Types)**
```typescript
type ToolKey<T> = string & { __tool: T };
const BASH_KEY: ToolKey<BashTool> = "bash" as any;

registry.get(BASH_KEY); // returns BashTool | undefined
```

**B. Builder Pattern**
```rust
let tool = ToolRegistry::builder()
    .with_bash()
    .with_read()
    .build();
// Each method is type-checked
```

**C. Trait Bounds/Interfaces**
```typescript
interface Tool {
  execute(args: string[]): Promise<Result>;
}

// Registry enforces interface
registry.register("bash", bashTool); // Must implement Tool
```

**D. Validation at Registration**
```
registry.register("bash", candidate, {
  validate: (t) => typeof t.execute === 'function'
});
```

---

## 7. Testing Registries

### A. Mock Registry Pattern
```typescript
// Production
const prodRegistry = new ToolRegistry();
prodRegistry.register("bash", realBashTool);

// Test
const testRegistry = new ToolRegistry();
testRegistry.register("bash", mockBashTool);

// Inject registry (dependency injection)
const executor = new Executor(testRegistry);
```

### B. Isolation Strategies
```
✓ DO: Create fresh registry per test
✓ DO: Use registry interface (swap implementations)
✗ AVOID: Global singleton registry (test pollution)
✗ AVOID: Clearing registry between tests (fragile)
```

### C. Test Fixture Pattern
```typescript
class TestRegistryBuilder {
  static create(): Registry {
    const reg = new Registry();
    reg.register("bash", new MockBashTool());
    reg.register("read", new MockReadTool());
    return reg;
  }
}
```

---

## 8. Feature Flag Integration

Registries naturally support feature flags:

```typescript
if (featureFlags.isEnabled("experimental-tools")) {
  registry.register("ai-tool", new AITool());
}

// Or declarative
registry.register("ai-tool", new AITool(), {
  featureFlag: "experimental-tools"
});

// Lookup respects flags
const tool = registry.get("ai-tool"); // undefined if flag disabled
```

**Benefits:**
- No conditional logic in core
- Flag state isolated to registration
- Easy A/B testing (register different implementations)

---

## 9. Open/Closed Principle Connection

### How Registry Achieves OCP

| OCP Requirement | Registry Solution |
|-----------------|-------------------|
| **Open for extension** | New plugins register without core changes |
| **Closed for modification** | Core lookup logic never modified |
| **Abstraction layer** | Registry interface hides implementation details |
| **Dependency inversion** | Core depends on registry interface, not concrete plugins |

**Example Evolution:**
```
v1.0: Core + 5 tools (all in registry)
v2.0: Core unchanged, 10 tools (5 new registrations)
v3.0: Core unchanged, 15 tools (5 more registrations)

Core dispatch code: NEVER MODIFIED
```

---

## 10. Language-Specific Investigation

**When implementing in a specific language:**

1. **Search for existing patterns:**
   - Rust: `inventory`, `linkme`, `ctor` crates
   - TypeScript: Decorators, dependency injection frameworks
   - Go: `init()` functions, plugin packages
   - Python: `entry_points`, `importlib.metadata`

2. **Create language-specific steering:**
   - File: `.ai/control-sack/grains/architecture-registry-[language].md`
   - Include: Idiomatic patterns, library recommendations, type safety approach

3. **Link to this document:**
   - Reference this generic steering for principles
   - Specialize for language-specific tooling

---

## References

- **Related Steering:**
  - `.ai/control-sack/grains/architecture-open-closed-principle.md` (if exists)
  - `.ai/control-sack/grains/architecture-dependency-injection.md` (if exists)
  - `.ai/control-sack/grains/testing-isolation-strategies.md` (if exists)

- **Learning Resources:**
  - `learning/best-practices/architecture/SOLID-principles.md`
  - `learning/best-practices/architecture/plugin-architecture.md`
  - `learning/knowledge-base/architecture/extensibility-patterns.md`

---

## Decision Matrix

| Scenario | Use Registry? | Alternative |
|----------|---------------|-------------|
| 5+ implementations of same interface | ✓ Yes | - |
| Need runtime plugin discovery | ✓ Yes | - |
| Only 2-3 fixed implementations | ✗ No | Simple factory |
| Compile-time only dispatch | ✗ No | Trait/interface + static dispatch |
| User-provided extensions | ✓ Yes | - |
| Performance-critical path | ⚠ Maybe | Consider static dispatch + registry for discovery |

---

**Last Updated:** 2025-12-25  
**Status:** Active  
**Scope:** Language-agnostic architecture pattern
