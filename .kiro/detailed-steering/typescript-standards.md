# TypeScript Standards

**Command**: Strict type safety. No `any` types. Modern ES features. Async/await first. Readonly types.

## Tools & Commands

| Task | Command | Configuration |
|------|---------|---------------|
| **Build** | `npm run build` | Production build |
| **Dev** | `npm run dev` | Watch mode |
| **Type Check** | `npm run type-check` | Strict mode, no implicit any |
| **Test** | `npm test --coverage` | Jest/Vitest with coverage |
| **Format** | `npm run format` | Prettier |
| **Lint** | `npm run lint --fix` | ESLint auto-fix |

## Standards

| Aspect | Requirement | Example |
|--------|-------------|---------|
| **Naming** | `camelCase` functions, `PascalCase` types, `SCREAMING_SNAKE_CASE` constants | `getUserById()`, `interface User`, `MAX_RETRIES = 3` |
| **Error Handling** | Result types or explicit error classes | `type Result<T, E> = {success: true; data: T} | {success: false; error: E}` |
| **Type Safety** | Readonly interfaces, branded types | `interface User { readonly id: string }` |
| **Testing** | Jest/Vitest, arrange-act-assert | `expect(result.success).toBe(true)` |

## Code Examples

```typescript
// Error handling with Result types
type Result<T, E = Error> = 
  | { success: true; data: T }
  | { success: false; error: E };

// Readonly interfaces
interface User {
  readonly id: string;
  readonly name: string;
  readonly email: string;
}

// Branded types for type safety
type UserId = string & { readonly brand: unique symbol };
```

## TypeScript Config

```json
{
  "compilerOptions": {
    "strict": true,
    "noImplicitAny": true,
    "noImplicitReturns": true,
    "noUnusedLocals": true,
    "exactOptionalPropertyTypes": true
  }
}
```

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "typescript", "javascript", "npm", "node", "jest", "vitest", "eslint", "prettier", "type safety", "async/await"

**TypeScript Enforcement**:

- Enforce strict type safety (no `any` types)
- Recommend modern ES features and async/await
- Use `getDiagnostics` for TypeScript compiler errors
- Validate readonly types and immutability

## Conditional Loading

**Always Load**: When working with TypeScript/JavaScript projects

**Load When Needed** (trigger keywords in parentheses):

- **Project Setup** (new project, scaffold, setup): Use these concrete boilerplate README.md files: learning/boilerplates/typescript-nestjs/README.md, learning/boilerplates/typescript-nestjs-enterprise/README.md, learning/boilerplates/sveltekit-typescript/README.md. Use these concrete project structure guides: learning/best-practices/project-structures/typescript-nestjs.md
- **Quality** (testing, coverage, quality): [quality-standards.md](./quality-standards.md) + these concrete testing guides: learning/best-practices/testing/comprehensive-guide.md, learning/best-practices/testing/comprehensive-testing-framework.md, learning/best-practices/testing/test-frameworks/README.md, learning/best-practices/testing/test-frameworks/go-testing.md, learning/best-practices/testing/test-frameworks/python-pytest.md, learning/best-practices/testing/test-frameworks/typescript-jest.md, learning/best-practices/testing/test-frameworks/dart-flutter.md, learning/best-practices/testing/test-frameworks/kotlin-junit.md, learning/best-practices/testing/test-frameworks/java-junit.md, learning/best-practices/testing/test-frameworks/rust-cargo.md, learning/best-practices/testing/async-testing-standard.md, learning/best-practices/testing/accessibility-testing-standard.md, learning/best-practices/testing/security-testing-standard.md, learning/best-practices/testing/performance-testing-standard.md, learning/best-practices/testing/contract-testing-standard.md, learning/best-practices/testing/snapshot-testing-standard.md, learning/best-practices/testing/e2e-testing-standard.md, learning/best-practices/testing/property-based-testing-standard.md, learning/best-practices/testing/integration-testing-standard.md, learning/best-practices/testing/unit-testing-standard.md, learning/best-practices/testing/rust/unit-testing.md, learning/best-practices/testing/rust/test-organization.md, learning/best-practices/testing/rust/test-fixtures.md, learning/best-practices/testing/rust/snapshot-testing.md, learning/best-practices/testing/rust/property-based-testing.md, learning/best-practices/testing/rust/integration-testing.md, learning/best-practices/testing/rust/dependency-isolation.md, learning/best-practices/testing/rust/cli-testing.md, learning/best-practices/testing/rust/async-testing.md, learning/best-practices/testing/rust/README.md, learning/best-practices/testing/testing-strategy.md, learning/best-practices/testing/offline-first-testing.md
- **Security** (security, validation): [security-compliance.md](./security-compliance.md) + these concrete security guides: learning/best-practices/security/comprehensive-guide.md, learning/best-practices/security/secrets-management-standard.md, learning/best-practices/security/output-encoding-standard.md, learning/best-practices/security/csrf-protection-standard.md, learning/best-practices/security/rate-limiting-standard.md, learning/best-practices/security/input-validation-standard.md, learning/best-practices/security/encryption-standard.md, learning/best-practices/security/authorization-standard.md, learning/best-practices/security/authentication-standard.md, learning/best-practices/security/data-protection.md, learning/best-practices/security/authentication-authorization.md
- **Architecture** (architecture, patterns): [architecture-standards.md](./architecture-standards.md) + these concrete architecture guides: learning/best-practices/architecture/comprehensive-guide.md, learning/best-practices/architecture/cqrs-event-driven.md, learning/best-practices/architecture/cqrs-pattern.md, learning/best-practices/architecture/ddd-tactical-patterns.md, learning/best-practices/architecture/dependency-injection.md, learning/best-practices/architecture/domain-driven-design.md, learning/best-practices/architecture/hexagonal-architecture.md, learning/best-practices/architecture/hexagonal-implementation-guide.md, learning/best-practices/architecture/layered-architecture.md, learning/best-practices/architecture/microservices-architecture.md, learning/best-practices/architecture/modular-monolith.md, learning/best-practices/architecture/multi-tenant-guide.md, learning/best-practices/architecture/offline-first-architecture.md, learning/best-practices/architecture/offline-first-guide.md, learning/best-practices/architecture/offline-first.md, learning/best-practices/architecture/plugin-architecture.md, learning/best-practices/architecture/repository-pattern.md, learning/best-practices/architecture/service-layer.md

## Resources

**Language**: [language-steering](./language-steering.md) | [quality-standards](./quality-standards.md) | [security-compliance](./security-compliance.md)

**TypeScript-Specific**: ../../learning/style-guides/typescript.md | ../../learning/knowledge-base/typescript/comprehensive-guide.md | these concrete boilerplate README.md files: learning/boilerplates/typescript-nestjs/README.md, learning/boilerplates/typescript-nestjs-enterprise/README.md, learning/boilerplates/sveltekit-typescript/README.md

**Structure**: ../../learning/best-practices/project-structures/typescript-nestjs.md
