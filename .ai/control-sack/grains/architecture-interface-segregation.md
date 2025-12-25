# Interface Segregation Principle (ISP) - Generic Steering

**Category:** Architecture | Quality  
**Scope:** Language-agnostic interface design  
**Authority:** Core SOLID principle - applies universally  
**Last Updated:** 2025-12-25

---

## 1. Purpose

**When to apply Interface Segregation Principle:**

- Interface/trait has grown beyond single responsibility (>7 methods)
- Clients forced to implement methods they don't use
- Multiple distinct client types depend on same interface
- Interface mixes concerns (e.g., persistence + validation + rendering)
- Refactoring reveals cohesive method clusters
- Adding new capabilities breaks existing implementors

**Core ISP Statement:**  
*"No client should be forced to depend on methods it does not use."*

**Goal:** Create focused, cohesive interfaces that serve specific client needs.

---

## 2. Problem Statement

### Signs of ISP Violation

| Symptom | Example | Impact |
|---------|---------|--------|
| **Fat Interface** | 15+ methods in single interface | High cognitive load, unclear purpose |
| **Empty Implementations** | `fn optional_feature() {}` or `NotImplementedError` | LSP violation, runtime failures |
| **Grouped Comments** | `// Persistence methods`, `// Validation methods` | Interface mixing concerns |
| **Selective Usage** | Client A uses methods 1-5, Client B uses 6-10 | Hidden coupling, unclear dependencies |
| **Frequent Breaking Changes** | Adding method breaks 8 out of 10 implementors | Fragile, high maintenance cost |
| **Adapter Proliferation** | Multiple adapters just to satisfy unused methods | Boilerplate explosion |

### Common Anti-Patterns

```
❌ God Interface (All Concerns)
   ├─ create(), read(), update(), delete()    [Persistence]
   ├─ validate(), sanitize()                  [Validation]
   ├─ toJSON(), toXML(), toHTML()            [Serialization]
   └─ render(), format()                      [Presentation]

✅ Segregated Interfaces (Single Concern Each)
   ├─ Repository        → create(), read(), update(), delete()
   ├─ Validator         → validate(), sanitize()
   ├─ Serializer        → serialize(format)
   └─ Presenter         → render(), format()
```

---

## 3. Assessment Checklist

### Phase 1: Detection

- [ ] Count methods in interface (>7 = investigate)
- [ ] List all implementors
- [ ] Map which methods each implementor actually uses
- [ ] Identify empty/stub implementations
- [ ] Check for comment-based groupings in interface definition
- [ ] Review git history: how often does adding a method break implementors?

### Phase 2: Cohesion Analysis

For each method in the interface:

1. **What data does it operate on?**  
   Methods using the same data are cohesive.

2. **What client role needs it?**  
   Methods for different roles should be separate interfaces.

3. **What rate of change?**  
   Frequently-changed methods should be isolated from stable ones.

4. **What dependencies does it introduce?**  
   Methods with heavy dependencies should be optional interfaces.

### Phase 3: Client Mapping

| Implementor | Methods Used | Methods Ignored | Utilization % |
|-------------|--------------|-----------------|---------------|
| UserService | 1, 2, 3, 4   | 5, 6, 7, 8, 9   | 44% |
| AdminService| 1, 2, 5, 6   | 3, 4, 7, 8, 9   | 44% |
| GuestService| 1, 2         | 3-9             | 22% |

**Threshold:** <60% utilization per implementor = strong ISP candidate

---

## 4. Splitting Strategy

### Strategy 1: Role Interfaces (Recommended)

**Pattern:** Define interfaces based on client roles, not data structures.

```
Instead of:                     Use:

UserInterface                   UserReader
├─ read()                       └─ read()
├─ create()                     
├─ update()                     UserWriter
├─ delete()                     ├─ create()
├─ validate()                   ├─ update()
└─ export()                     └─ delete()

                                UserValidator
                                └─ validate()

                                UserExporter
                                └─ export()
```

**Benefits:**
- Clients depend only on needed operations
- Each role interface averages 2-4 methods
- Clear separation of concerns
- Easy to add new roles without breaking existing code

### Strategy 2: Capability Interfaces

**Pattern:** Split by optional capabilities.

```
Core (required):               Extensions (optional):

Persistable                    Cacheable
├─ save()                      └─ getCacheKey()
└─ load()                      
                               Auditable
                               ├─ getAuditLog()
                               └─ recordChange()

                               Exportable
                               └─ export(format)
```

**When to use:**
- Some features are optional for certain implementors
- Clear core vs. extended functionality distinction
- Feature toggles or plugin architecture

### Strategy 3: Hierarchical Interfaces

**Pattern:** Compose small interfaces into larger ones when ALL methods needed.

```
Base interfaces:               Composed interface:

Readable                       FullAccess extends Readable, 
└─ read()                                         Writable, 
                                                  Deletable
Writable
├─ create()
└─ update()

Deletable
└─ delete()
```

**When to use:**
- Some clients genuinely need all operations
- Reduces duplication when full access is common
- Maintains granular interfaces for partial clients

### Ideal Interface Size

| Methods | Status | Action |
|---------|--------|--------|
| 1-3     | ✅ Ideal | Well-focused, single purpose |
| 4-7     | ⚠️ Acceptable | Monitor for future growth |
| 8-12    | 🔶 Review Required | Check for cohesion issues |
| 13+     | ❌ Refactor Now | Almost certainly violates ISP |

---

## 5. Client Impact Analysis

### Backward Compatibility Strategies

#### Strategy A: Adapter Pattern (Zero Breaking Changes)

```
Old interface still exists → delegates to new segregated interfaces
Clients migrate at their own pace
Deprecate old interface after migration period
```

**Pros:** No immediate breaking changes  
**Cons:** Technical debt until migration complete

#### Strategy B: Facade Composition

```
Create new small interfaces
Old "fat" interface becomes a facade implementing all new interfaces
Existing clients unchanged
New clients use focused interfaces
```

**Pros:** Both old and new approaches supported  
**Cons:** Fat interface still exists in codebase

#### Strategy C: Breaking Change with Deprecation

```
Phase 1: Announce deprecation, provide migration guide
Phase 2: Create new interfaces, update primary clients
Phase 3: Remove old interface after grace period (1-2 releases)
```

**Pros:** Clean break, removes technical debt  
**Cons:** Requires coordination, impacts all clients

### Migration Checklist

- [ ] **Inventory:** List all implementors and their usage patterns
- [ ] **Design:** Create new segregated interfaces
- [ ] **Communicate:** Announce change, provide migration guide
- [ ] **Migrate Core:** Update first-party implementors
- [ ] **Support:** Assist external clients with migration
- [ ] **Deprecate:** Mark old interface as deprecated
- [ ] **Remove:** Delete old interface after grace period

---

## 6. Verification Gates

### Pre-Split Verification

- [ ] All existing tests still pass
- [ ] Documented usage patterns for each implementor
- [ ] Stakeholder approval for breaking changes (if any)

### Post-Split Verification

- [ ] Each new interface has ≤7 methods
- [ ] No implementor has empty/stub methods
- [ ] Each interface serves a clear, single purpose
- [ ] Interface names clearly convey role/capability
- [ ] All existing clients still compile (or migration path provided)
- [ ] New interfaces documented with usage examples
- [ ] Test coverage maintained or improved

### Quality Metrics

```
Interface Cohesion Score = (Methods Used by Client) / (Total Methods)

Target: >80% per implementor
```

```
Interface Stability Score = 1 - (Breaking Changes Last Year) / (Total Changes)

Target: >0.75 (75% of changes are non-breaking)
```

---

## 7. Language-Specific Investigation

**This document is generic.** For implementation details:

1. **Search:** `.ai/control-sack/grains/architecture-interface-segregation-[language].md`
2. **If Not Found:** Trigger research workflow:
   - Create `learning/knowledge-base/architecture/interface-segregation-[language].md`
   - Create `learning/best-practices/[language]/interface-design-patterns.md`
   - Create language-specific steering document

### Language-Specific Considerations to Address

| Language | Key Concerns |
|----------|--------------|
| **Rust** | Trait bounds, blanket implementations, trait objects vs. generics |
| **TypeScript** | Structural typing, interface merging, intersection types |
| **Go** | Implicit interface satisfaction, empty interface, embedding |
| **Java/Kotlin** | Default methods, marker interfaces, sealed hierarchies |
| **Python** | Protocols, abstract base classes, duck typing |
| **C#** | Explicit implementation, interface inheritance, default interface methods |

---

## 8. Decision Tree

```
┌─ Interface has >7 methods?
│  ├─ NO → Continue monitoring
│  └─ YES → ↓
│
├─ Multiple client types with different needs?
│  ├─ NO → May be acceptable (verify with cohesion analysis)
│  └─ YES → ↓
│
├─ Clients use <60% of methods?
│  ├─ NO → Single cohesive interface (acceptable)
│  └─ YES → ↓
│
├─ Apply ISP
   ├─ Role Interfaces (client-focused needs)
   ├─ Capability Interfaces (optional features)
   └─ Hierarchical Interfaces (compose when needed)
```

---

## 9. Examples (Pseudocode)

### Before: Fat Interface

```
interface DataService {
    // Read operations
    read(id)
    readAll()
    query(filter)
    
    // Write operations
    create(data)
    update(id, data)
    delete(id)
    
    // Validation
    validate(data)
    sanitize(data)
    
    // Export
    exportCSV()
    exportJSON()
    exportXML()
    
    // Caching
    invalidateCache()
    getCacheKey()
}

// Problem: Read-only client forced to implement write/export/cache methods
class ReadOnlyService implements DataService {
    read(id) { /* implementation */ }
    readAll() { /* implementation */ }
    query(filter) { /* implementation */ }
    
    create(data) { throw new Error("Not supported") }  // ❌ ISP violation
    update(id, data) { throw new Error("Not supported") }  // ❌
    delete(id) { throw new Error("Not supported") }  // ❌
    validate(data) { throw new Error("Not supported") }  // ❌
    // ... 6 more unsupported methods
}
```

### After: Segregated Interfaces

```
// Role-based interfaces
interface DataReader {
    read(id)
    readAll()
    query(filter)
}

interface DataWriter {
    create(data)
    update(id, data)
    delete(id)
}

interface DataValidator {
    validate(data)
    sanitize(data)
}

interface DataExporter {
    export(format)  // Single method, format as parameter
}

interface Cacheable {
    invalidateCache()
    getCacheKey()
}

// Read-only client now clean
class ReadOnlyService implements DataReader {
    read(id) { /* implementation */ }
    readAll() { /* implementation */ }
    query(filter) { /* implementation */ }
}

// Full-featured client composes
class FullDataService implements DataReader, DataWriter, DataValidator, Cacheable {
    // Implements only what it needs
}
```

---

## 10. Related Principles

- **Single Responsibility Principle (SRP):** Interfaces should have one reason to change
- **Liskov Substitution Principle (LSP):** Proper ISP prevents empty implementations that violate LSP
- **Dependency Inversion Principle (DIP):** Client-specific interfaces enable better dependency injection

**File References:**
- SRP: `.ai/control-sack/grains/architecture-single-responsibility.md` (create if needed)
- LSP: `.ai/control-sack/grains/architecture-liskov-substitution.md` (create if needed)

---

## 11. Summary Checklist

When reviewing or creating interfaces:

- [ ] Interface has ≤7 methods (ideal: 1-4)
- [ ] Single, clear purpose captured in name
- [ ] No clients forced to implement unused methods
- [ ] No empty/stub implementations
- [ ] High cohesion (methods operate on related data)
- [ ] Clients use >60% of methods (preferably >80%)
- [ ] Consider role interfaces over data-structure interfaces
- [ ] Document which client types should use this interface

**Remember:** Many small, focused interfaces > Few large, bloated interfaces

---

**Authority Chain:**  
This document → Language-specific ISP steering → Project-specific interface patterns
