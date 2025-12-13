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

- **Project Setup** (new project, scaffold, setup): learning/boilerplates/typescript-*+ learning/best-practices/project-structures/typescript-*
- **Quality** (testing, coverage, quality): [quality-standards.md](./quality-standards.md) + learning/best-practices/testing/
- **Security** (security, validation): [security-compliance.md](./security-compliance.md) + learning/best-practices/security/
- **Architecture** (architecture, patterns): [architecture-standards.md](./architecture-standards.md) + learning/best-practices/architecture/

## Resources

**Language**: [language-steering](./language-steering.md) | [quality-standards](./quality-standards.md) | [security-compliance](./security-compliance.md)

**TypeScript-Specific**: learning/style-guides/typescript.md | learning/knowledge-base/typescript/ | learning/boilerplates/typescript-*

**Structure**: learning/best-practices/project-structures/{typescript-nestjs,sveltekit}.md
