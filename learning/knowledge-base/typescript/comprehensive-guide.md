# TypeScript Comprehensive Guide

**Purpose**: Unified reference for all TypeScript development in the workspace, consolidating guidance from steering files, best practices, style guides, checklists, and knowledge base.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Language Conventions](#language-conventions)
- [Type Safety](#type-safety)
- [Error Handling](#error-handling)
- [Async/Await](#asyncawait)
- [Testing](#testing)
- [Frameworks](#frameworks)
- [Code Quality](#code-quality)
- [Resources](#resources)

---

## Language Conventions

### Naming Conventions

**Variables and Functions**: `camelCase`
```typescript
let userName = "John";
function createUser(email: string): User { }
```

**Classes and Interfaces**: `PascalCase`
```typescript
class User { }
interface UserRepository { }
type UserStatus = 'active' | 'inactive';
```

**Constants**: `SCREAMING_SNAKE_CASE`
```typescript
const MAX_RETRIES = 3;
const DEFAULT_TIMEOUT_MS = 5000;
```

**Files**: `kebab-case`
```
src/
├── user-service.ts
├── api-client.ts
└── main.ts
```

**Directories**: `kebab-case`
```
src/
├── domain/
├── application/
└── infrastructure/
```

---

## Type Safety

### Strict Mode Configuration

**tsconfig.json**:
```json
{
  "compilerOptions": {
    "strict": true,
    "noImplicitAny": true,
    "strictNullChecks": true,
    "strictFunctionTypes": true,
    "strictBindCallApply": true,
    "strictPropertyInitialization": true,
    "noImplicitThis": true,
    "alwaysStrict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noImplicitReturns": true,
    "noFallthroughCasesInSwitch": true
  }
}
```

### Type Annotations

**Always Annotate Public APIs**:
```typescript
// ❌ Weak: No type annotations
export function createUser(email, name) {
    return { email, name };
}

// ✅ Strong: Full type annotations
export function createUser(email: string, name: string): User {
    return new User(email, name);
}
```

### Discriminated Unions

```typescript
// ❌ Weak: Multiple optional fields
interface Result {
    success?: boolean;
    error?: string;
    data?: User;
}

// ✅ Strong: Discriminated union
type Result<T> = 
    | { success: true; data: T }
    | { success: false; error: string };
```

---

## Error Handling

### Custom Error Classes

```typescript
export class UserError extends Error {
    constructor(
        public code: string,
        message: string,
        public statusCode: number = 400
    ) {
        super(message);
        this.name = 'UserError';
    }
}

export class UserNotFoundError extends UserError {
    constructor(userId: string) {
        super('USER_NOT_FOUND', `User ${userId} not found`, 404);
    }
}
```

### Error Handling Pattern

```typescript
// ❌ Weak: Throwing strings
throw 'User not found';

// ✅ Strong: Throwing typed errors
throw new UserNotFoundError(userId);

// ✅ Strong: Using Result type
type Result<T, E = Error> = 
    | { ok: true; value: T }
    | { ok: false; error: E };

async function getUser(id: string): Promise<Result<User, UserError>> {
    try {
        const user = await db.query('SELECT * FROM users WHERE id = ?', [id]);
        if (!user) {
            return { ok: false, error: new UserNotFoundError(id) };
        }
        return { ok: true, value: user };
    } catch (error) {
        return { ok: false, error: new UserError('DB_ERROR', 'Database error') };
    }
}
```

---

## Async/Await

### Promise Handling

```typescript
// ❌ Weak: Callback hell
function getUser(id: string, callback: (user: User) => void) {
    db.query('SELECT * FROM users WHERE id = ?', [id], (err, user) => {
        if (err) throw err;
        callback(user);
    });
}

// ✅ Strong: Async/await
async function getUser(id: string): Promise<User> {
    const user = await db.query('SELECT * FROM users WHERE id = ?', [id]);
    return user;
}
```

### Concurrent Operations

```typescript
// Run multiple operations concurrently
const [user, orders] = await Promise.all([
    getUser(userId),
    getOrders(userId)
]);

// Or with async/await
const userPromise = getUser(userId);
const ordersPromise = getOrders(userId);

const user = await userPromise;
const orders = await ordersPromise;
```

---

## Testing

### Unit Tests with Jest

```typescript
describe('UserService', () => {
    let service: UserService;
    let repository: jest.Mocked<UserRepository>;

    beforeEach(() => {
        repository = {
            save: jest.fn(),
            findById: jest.fn()
        };
        service = new UserService(repository);
    });

    it('should create user', async () => {
        const user = await service.createUser('user@example.com', 'John');
        expect(repository.save).toHaveBeenCalledWith(user);
    });
});
```

### Integration Tests

```typescript
describe('User API', () => {
    let app: INestApplication;

    beforeAll(async () => {
        const moduleFixture = await Test.createTestingModule({
            imports: [AppModule]
        }).compile();

        app = moduleFixture.createNestApplication();
        await app.init();
    });

    it('should create user', () => {
        return request(app.getHttpServer())
            .post('/users')
            .send({ email: 'user@example.com', name: 'John' })
            .expect(201);
    });
});
```

---

## Frameworks

### Backend Frameworks

**NestJS** (Recommended for enterprise):
```typescript
@Controller('users')
export class UserController {
    constructor(private userService: UserService) {}

    @Get(':id')
    async getUser(@Param('id') id: string): Promise<User> {
        return this.userService.getUser(id);
    }

    @Post()
    async createUser(@Body() createUserDto: CreateUserDto): Promise<User> {
        return this.userService.createUser(createUserDto);
    }
}
```

**Express** (Lightweight):
```typescript
const app = express();

app.get('/users/:id', async (req, res) => {
    const user = await userService.getUser(req.params.id);
    res.json(user);
});

app.post('/users', async (req, res) => {
    const user = await userService.createUser(req.body);
    res.status(201).json(user);
});
```

### Frontend Frameworks

**React**:
```typescript
interface UserProps {
    userId: string;
}

export const UserComponent: React.FC<UserProps> = ({ userId }) => {
    const [user, setUser] = React.useState<User | null>(null);

    React.useEffect(() => {
        getUser(userId).then(setUser);
    }, [userId]);

    return <div>{user?.name}</div>;
};
```

---

## Code Quality

### ESLint Configuration

```json
{
    "extends": [
        "eslint:recommended",
        "plugin:@typescript-eslint/recommended",
        "plugin:@typescript-eslint/recommended-requiring-type-checking"
    ],
    "rules": {
        "@typescript-eslint/explicit-function-return-types": "error",
        "@typescript-eslint/no-explicit-any": "error",
        "@typescript-eslint/no-unused-vars": "error",
        "no-console": "warn"
    }
}
```

### Prettier Configuration

```json
{
    "semi": true,
    "trailingComma": "es5",
    "singleQuote": true,
    "printWidth": 100,
    "tabWidth": 2
}
```

---

## Resources

### Steering Guidance
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - TypeScript conventions

### Style Guide
- [TypeScript Style Guide](../../style-guides/typescript.md)

### Boilerplates
- [NestJS Boilerplate](../../boilerplates/typescript-nestjs/)

### Templates
- [TypeScript Templates](../../templates/)

---

## Anti-Patterns to Avoid

### ❌ Using `any` Type
```typescript
// Bad
function process(data: any) {
    return data.name;
}

// Good
function process(data: User) {
    return data.name;
}
```

### ❌ Ignoring Errors
```typescript
// Bad
try {
    await saveUser(user);
} catch (error) {
    // Silently ignore
}

// Good
try {
    await saveUser(user);
} catch (error) {
    logger.error('Failed to save user', error);
    throw error;
}
```

### ❌ Mutable Global State
```typescript
// Bad
let globalUser: User;

function setUser(user: User) {
    globalUser = user;
}

// Good
function setUser(user: User): User {
    return user;
}
```

---

## Quick Reference

| Topic | Pattern | Example |
|-------|---------|---------|
| Variables | camelCase | `userName` |
| Functions | camelCase | `createUser()` |
| Classes | PascalCase | `User`, `UserService` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_RETRIES` |
| Files | kebab-case | `user-service.ts` |
| Type Annotations | Explicit | `: User` |
| Error Handling | throw Error | `throw new UserError()` |
| Testing | jest | `describe()`, `it()` |

---

## Getting Help

- **Internal**: Check TypeScript knowledge base
- **Community**: [TypeScript Handbook](https://www.typescriptlang.org/docs/)
- **Discord**: [TypeScript Community](https://discord.gg/typescript)
