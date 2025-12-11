# TypeScript Standards

**Purpose**: TypeScript-specific development standards, tooling, and best practices for workspace projects.

---

## Core Principles

1. **Strict Type Safety**: Enable strict TypeScript configuration with no `any` types in production code
2. **Modern JavaScript**: Use latest ECMAScript features supported by target environments
3. **Explicit Error Handling**: Use Result types or explicit error classes, avoid throwing generic errors
4. **Async/Await First**: Prefer async/await over Promises and callbacks for better readability
5. **Immutable Patterns**: Use readonly types and immutable data structures where possible

---

## Development Commands

### Project Commands
```bash
# Build and check
npm run build                  # Production build
npm run dev                    # Development build with watch
npm run type-check            # TypeScript type checking

# Testing
npm test                      # Run all tests
npm run test:watch           # Run tests in watch mode
npm run test:coverage        # Run tests with coverage

# Code quality
npm run format               # Format code with Prettier
npm run lint                 # Lint with ESLint
npm run lint:fix            # Auto-fix linting issues
```

### TypeScript Configuration
```json
// tsconfig.json
{
  "compilerOptions": {
    "strict": true,
    "noImplicitAny": true,
    "noImplicitReturns": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "exactOptionalPropertyTypes": true
  }
}
```

## Code Quality Standards

### Naming Conventions
- **Variables/Functions**: `camelCase`
- **Types/Interfaces**: `PascalCase`
- **Constants**: `SCREAMING_SNAKE_CASE`
- **Files**: `kebab-case.ts` or `PascalCase.ts` for components

### Error Handling
```typescript
// Use Result types for operations that can fail
type Result<T, E = Error> = 
  | { success: true; data: T }
  | { success: false; error: E };

// Or use explicit error classes
class ValidationError extends Error {
  constructor(message: string, public field: string) {
    super(message);
    this.name = 'ValidationError';
  }
}
```

### Type Definitions
```typescript
// Use readonly for immutable data
interface User {
  readonly id: string;
  readonly name: string;
  readonly email: string;
}

// Use branded types for type safety
type UserId = string & { readonly brand: unique symbol };
type Email = string & { readonly brand: unique symbol };
```

## Testing Standards

### Testing Framework
- **Jest/Vitest**: Primary testing framework
- **Testing Library**: For component testing
- **MSW**: For API mocking

### Test Structure
```typescript
describe('UserService', () => {
  describe('createUser', () => {
    it('should create user with valid data', async () => {
      // Arrange
      const userData = { name: 'John', email: 'john@example.com' };
      
      // Act
      const result = await userService.createUser(userData);
      
      // Assert
      expect(result.success).toBe(true);
    });
  });
});
```

## See Also

- **[Language Steering](./language-steering.md)** - General language guidance
- **[Quality Standards](./quality-standards.md)** - General quality standards
- **[Security and Compliance](./security-compliance.md)** - Security practices

---

*For general technology standards, see [Technology Standards](../steering/tech.md)*