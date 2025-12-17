# Single Responsibility Principle (SRP) - Universal Guide

## Overview

The Single Responsibility Principle (SRP) states that **every module, class, or function should have responsibility over a single part of the functionality** and that responsibility should be **entirely encapsulated** by that module/class/function.

**Core Rule**: A component should have **one, and only one, reason to change**.

## Universal SRP Enforcement

### Variable Level SRP
**MANDATORY**: Variables must hold exactly one piece of data with one purpose.

**ENFORCEMENT RULES**:
- One data type per variable
- One logical purpose per variable
- Descriptive naming indicating single responsibility
- No multi-use or overloaded variables

**VIOLATION PATTERNS**:
- Variables holding concatenated data (e.g., "name|age|role")
- Variables used for multiple unrelated purposes
- Variables with generic names hiding multiple responsibilities

### Function/Method Level SRP
**MANDATORY**: Functions must perform exactly one operation with one side effect.

**ENFORCEMENT RULES**:
- One operation per function
- At most one observable side effect
- All statements at same abstraction level
- No boolean flags changing function behavior
- Maximum 20 lines (extract if longer)

**VIOLATION PATTERNS**:
- Functions doing validation + persistence + notification + logging
- Functions with multiple return paths for different behaviors
- Functions mixing business logic with infrastructure concerns

### File Level SRP
**MANDATORY**: Files must contain exactly one concern with related functionality.

**ENFORCEMENT RULES**:
- One business/technical concern per file
- Related functionality only
- Single abstraction level
- Maximum 300 lines (refactor if larger)
- **TEST ISOLATION**: Tests NEVER in source files - always in separate `tests/` directory
- **Source Purity**: Source files contain ONLY production code

**VIOLATION PATTERNS**:
- Files containing validation, persistence, business logic, and API handling
- Files mixing domain logic with infrastructure code
- Files with unclear or multiple purposes
- **Files containing both production code and tests**

### Module/Package Level SRP
**MANDATORY**: Modules/packages must provide exactly one cohesive abstraction.

**ENFORCEMENT RULES**:
- One cohesive interface per module
- Stable dependencies (depend on fewer, more stable modules)
- Clear boundaries and responsibilities
- Interface segregation (clients use only needed methods)
- High-level modules don't depend on low-level modules

**VIOLATION PATTERNS**:
- Modules exposing multiple unrelated interfaces
- Tight coupling between modules with different responsibilities
- Modules depending on implementation details of other modules

### Application/Service Level SRP
**MANDATORY**: Applications/services must have exactly one primary business purpose.

**ENFORCEMENT RULES**:
- One core business problem solved
- Minimal features supporting the core purpose
- Clear system boundaries and responsibilities
- Service decomposition for large applications
- Configuration management for environment-specific settings

**VIOLATION PATTERNS**:
- Monolithic applications handling user management, payments, analytics, and admin functions
- Services with multiple business domains mixed together
- Applications accumulating features without clear boundaries

## Test Isolation SRP
**MANDATORY**: Tests are completely isolated from production code.

**ENFORCEMENT RULES**:
- Tests reside in separate `tests/` directory, never in `src/`
- Source files contain ONLY production code
- Test files mirror source structure in `tests/` directory
- Tests excluded from production builds
- Test dependencies separate from production dependencies
- Test code follows same SRP principles as production code

**VIOLATION PATTERNS**:
- Tests written in the same files as production code
- Test code mixed with implementation code
- Tests in `src/` directory instead of `tests/`
- Production builds including test code

## Language-Specific Implementations

For detailed code examples, tooling, and language-specific SRP patterns:

### JavaScript/TypeScript
**File**: `learning/best-practices/javascript/srp-implementation.md`
**Focus**: Module exports, React components, service separation, testing isolation

### Python
**File**: `learning/best-practices/python/srp-implementation.md`
**Focus**: Class design, Django/Flask patterns, import boundaries, testing frameworks

### Java
**File**: `learning/best-practices/java/srp-implementation.md`
**Focus**: Interface segregation, Spring patterns, package organization, dependency injection

### C#
**File**: `learning/best-practices/csharp/srp-implementation.md`
**Focus**: Interface design, .NET patterns, namespace organization, DI containers

### Go
**File**: `learning/best-practices/go/srp-implementation.md`
**Focus**: Package design, interface segregation, dependency patterns, testing

### Rust
**File**: `learning/best-practices/rust/srp-implementation.md`
**Focus**: Trait design, module organization, type safety, async patterns

### PHP
**File**: `learning/best-practices/php/srp-implementation.md`
**Focus**: Class design, namespace organization, framework patterns, autoloading

### Ruby
**File**: `learning/best-practices/ruby/srp-implementation.md`
**Focus**: Module design, Rails patterns, class organization, testing frameworks

**NOTE**: All language implementations follow the universal SRP principles. Language-specific files provide syntax examples, tooling integration, and framework-specific patterns.

## Detection & Correction

### Automated Detection
- **Code Analysis**: Static analysis tools for large functions/classes
- **Dependency Analysis**: Tools detecting circular dependencies
- **Test Coverage**: Ensuring single responsibilities have dedicated tests
- **Metrics Monitoring**: Tracking complexity and coupling metrics

### Manual Review Checklist
- [ ] Each variable has one clear purpose
- [ ] Each function performs one operation
- [ ] Each file contains one concern
- [ ] Each module provides one abstraction
- [ ] Each application solves one business problem
- [ ] No circular dependencies exist
- [ ] Interfaces are segregated by client needs

### Correction Workflow
1. **Identify Violation**: Find component with multiple responsibilities
2. **Analyze Dependencies**: Understand coupling and client usage
3. **Design Separation**: Plan how to split responsibilities
4. **Create Interfaces**: Define clear boundaries between responsibilities
5. **Implement Separation**: Create separate components for each responsibility
6. **Update Clients**: Modify dependent code to use new separated interfaces
7. **Verify Separation**: Ensure each component now has single responsibility

## Benefits

### Maintainability
- Changes affect only one responsibility
- Easier to understand and modify
- Reduced risk of breaking unrelated functionality

### Testability
- Single responsibilities are easier to unit test
- Clear boundaries enable better mocking
- Focused tests are more reliable

### Reusability
- Components with single responsibilities can be reused independently
- Clear interfaces enable composition
- Reduced coupling enables flexible combinations

### Reliability
- Changes to one responsibility don't affect others
- Clear boundaries prevent cascading failures
- Easier to isolate and fix issues

## Common Anti-Patterns

### God Objects/Classes
Large classes handling multiple concerns (validation, persistence, business logic, UI)

### Utility Classes
Classes named "Utils" or "Helpers" that accumulate unrelated functionality

### Mixed Concerns
Files mixing domain logic with infrastructure, presentation with business rules

### Feature Envy
Classes accessing data from other classes excessively, indicating misplaced responsibilities

### Data Clumps
Groups of data that always appear together, indicating missing abstractions

## Related Principles

- **Open/Closed Principle**: Components should be open for extension, closed for modification
- **Liskov Substitution**: Subtypes should be substitutable for their base types
- **Interface Segregation**: Clients should not depend on interfaces they don't use
- **Dependency Inversion**: High-level modules should not depend on low-level modules

## Implementation Priority

1. **Variable Level**: Start with clean data structures
2. **Function Level**: Ensure atomic operations
3. **File Level**: Organize code physically
4. **Module Level**: Create clear architectural boundaries
5. **Application Level**: Define clear service boundaries

## Metrics & Monitoring

### Quantitative Metrics
- **Cyclomatic Complexity**: < 10 per function
- **Lines of Code**: < 300 per file, < 20 per function
- **Afferent Coupling**: < 10 dependencies per module
- **Efferent Coupling**: < 20 outgoing dependencies per module

### Qualitative Assessment
- **Reason to Change**: Can identify exactly one reason for each change
- **Client Impact**: Changes affect minimal number of clients
- **Test Impact**: Changes require minimal test modifications

## Tools & Automation

### Static Analysis
- SonarQube for complexity metrics
- ESLint/TSLint for code quality rules
- Dependabot for dependency analysis
- CodeClimate for maintainability metrics

### IDE Support
- Refactoring tools for extracting methods/classes
- Dependency visualization
- Code metrics dashboards
- Automated code review rules

### CI/CD Integration
- Automated SRP violation detection
- Code quality gates
- Architecture compliance checks
- Dependency analysis in pipelines