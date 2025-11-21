# Standard: Modular Monolith

## Description

A Modular Monolith is a single deployable unit organized into logical modules with clear boundaries and minimal coupling. It provides the benefits of modularity while maintaining the simplicity of a monolithic deployment.

## Applicability

This standard applies to:

- Projects with clear module boundaries
- Teams smaller than 20 developers
- Applications with simpler deployment requirements
- Systems that may evolve into microservices
- Projects prioritizing simplicity over scale

## Requirements

1. **Define Module Boundaries**
   - Identify logical modules
   - Define module responsibilities
   - Establish clear interfaces
   - Minimize inter-module dependencies

2. **Enforce Module Isolation**
   - Use package/namespace boundaries
   - Restrict direct access to internals
   - Support module-level testing
   - Enable independent module evolution

3. **Support Independent Testing**
   - Test modules in isolation
   - Mock external dependencies
   - Support integration testing
   - Verify module contracts

4. **Enable Future Microservices Migration**
   - Design modules as potential services
   - Use async communication where possible
   - Avoid shared databases
   - Document module boundaries

## Implementation

### Step 1: Organize Code by Module

```
src/
├── users/
│   ├── domain/
│   ├── application/
│   ├── infrastructure/
│   └── index.ts (public API)
├── orders/
│   ├── domain/
│   ├── application/
│   ├── infrastructure/
│   └── index.ts (public API)
└── shared/
    ├── domain/
    └── infrastructure/
```

### Step 2: Define Module Interfaces

Each module should export only its public API.

### Step 3: Implement Module Communication

- Use event-driven communication
- Support async messaging
- Avoid direct database access
- Document module contracts

### Step 4: Support Module Versioning

- Version module APIs
- Support backward compatibility
- Document breaking changes
- Enable gradual migration

## Examples

### TypeScript/NestJS Modules

```typescript
// User Module
@Module({
  controllers: [UserController],
  providers: [UserService, UserRepository],
  exports: [UserService],
})
export class UserModule {}

// Order Module
@Module({
  imports: [UserModule],
  controllers: [OrderController],
  providers: [OrderService, OrderRepository],
})
export class OrderModule {}

// App Module
@Module({
  imports: [UserModule, OrderModule],
})
export class AppModule {}
```

## Related Standards

- [Layered Architecture](./layered-architecture.md)
- [Dependency Injection](./dependency-injection.md)
- [Event-Driven Architecture](./event-driven-architecture.md)

## Sources

- **Pattern**: Modular Monolith
- **Extracted from**: 3 workspace documents
- **Industry Standard**: Recommended starting point for new projects
- **References**:
  - Building Microservices by Sam Newman
  - Monolith to Microservices by Sam Newman

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
