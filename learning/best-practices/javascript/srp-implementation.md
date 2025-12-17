# SRP Implementation - JavaScript/TypeScript

## Variable Level SRP

### ❌ Violations
```javascript
// Multiple responsibilities in one variable
const userData = "John|25|Engineer|New York";

// Mixed data types
const config = ["debug", 8080, true, {theme: "dark"}];
```

### ✅ Compliant
```javascript
// Single responsibility per variable
const userName = "John";
const userAge = 25;
const userRole = "Engineer";
const userCity = "New York";

// Clear typing
interface User {
  name: string;
  age: number;
  role: string;
  city: string;
}
```

## Function Level SRP

### ❌ Violations
```javascript
// Multiple operations
function processUser(user) {
    validateUser(user);        // Validation
    saveToDatabase(user);      // Persistence
    sendEmail(user);           // Notification
    logActivity(user);         // Logging
}

// Flag parameters
function saveData(data, shouldValidate = true, shouldLog = true) {
    if (shouldValidate) validate(data);
    saveToDB(data);
    if (shouldLog) logOperation(data);
}
```

### ✅ Compliant
```javascript
// Single responsibility per function
function validateUser(user) {
    if (!user.name) throw new Error("Name required");
    if (user.age < 18) throw new Error("Must be 18+");
}

function saveUserToDatabase(user) {
    return database.save("users", user);
}

function sendWelcomeEmail(user) {
    return emailService.send(user.email, "Welcome!", welcomeTemplate);
}

function logUserCreation(user) {
    logger.info(`User created: ${user.name}`, { userId: user.id });
}
```

## File Level SRP

### ❌ Violations
```javascript
// user.js - Multiple concerns mixed
export function validateUser(user) { /* validation */ }
export function saveUser(user) { /* persistence */ }
export function sendEmail(user) { /* email */ }
export function logActivity(user) { /* logging */ }
export function handleApiRequest(req) { /* API */ }
```

### ✅ Compliant
```javascript
// userValidation.js
export function validateUser(user) { /* validation only */ }

// userRepository.js
export function saveUser(user) { /* persistence only */ }

// userService.js
export function registerUser(userData) { /* business logic only */ }

// userController.js
export function handleUserRegistration(req, res) { /* HTTP handling only */ }
```

## Module Level SRP

### ❌ Violations
```javascript
// UserModule.js - Multiple abstractions
export class UserManager {
    validate(user) { /* validation */ }
    save(user) { /* persistence */ }
    sendEmail(user) { /* email */ }
    log(user) { /* logging */ }
    api(user) { /* HTTP */ }
}
```

### ✅ Compliant
```javascript
// UserDomain.js - Business rules only
export class User {
    constructor(data) { /* domain logic */ }
    isValid() { /* validation */ }
    canRegister() { /* business rules */ }
}

// UserRepository.js - Data access only
export class UserRepository {
    save(user) { /* persistence */ }
    findById(id) { /* queries */ }
}

// UserService.js - Orchestration only
export class UserService {
    constructor(repo, emailSvc, logger) {
        this.repo = repo;
        this.emailSvc = emailSvc;
        this.logger = logger;
    }

    async register(userData) {
        const user = new User(userData);
        await this.repo.save(user);
        await this.emailSvc.sendWelcome(user);
        this.logger.info("User registered", { userId: user.id });
    }
}
```

## Class Level SRP

### ❌ Violations
```javascript
class UserService {
    // Too many responsibilities
    validateUser(user) { /* validation */ }
    saveUser(user) { /* persistence */ }
    sendEmail(user) { /* email */ }
    logActivity(user) { /* logging */ }
    handleRequest(req) { /* HTTP */ }
    generateReport() { /* reporting */ }
}
```

### ✅ Compliant
```javascript
class UserValidator {
    validate(user) { /* validation only */ }
}

class UserRepository {
    save(user) { /* persistence only */ }
    find(id) { /* queries only */ }
}

class EmailService {
    sendWelcome(user) { /* email only */ }
}

class UserService {
    constructor(validator, repo, emailSvc) {
        this.validator = validator;
        this.repo = repo;
        this.emailSvc = emailSvc;
    }

    async register(userData) {
        const user = this.validator.validate(userData);
        await this.repo.save(user);
        await this.emailSvc.sendWelcome(user);
    }
}
```

## React Component SRP

### ❌ Violations
```javascript
function UserProfile({ user, onUpdate }) {
    // Multiple responsibilities: data fetching, UI, business logic
    const [loading, setLoading] = useState(false);

    const handleSubmit = async (formData) => {
        setLoading(true);
        try {
            // Business logic mixed with UI
            if (formData.age < 18) {
                alert("Must be 18+");
                return;
            }

            // Data fetching mixed with UI
            await api.updateUser(user.id, formData);
            onUpdate(formData);

            // Side effects mixed with UI
            analytics.track("user_updated");
        } catch (error) {
            alert("Update failed");
        } finally {
            setLoading(false);
        }
    };

    return (
        <form onSubmit={handleSubmit}>
            {/* UI mixed with business logic */}
        </form>
    );
}
```

### ✅ Compliant
```javascript
// UserProfileForm.jsx - UI only
function UserProfileForm({ user, onSubmit, loading, error }) {
    return (
        <form onSubmit={onSubmit}>
            <input name="name" defaultValue={user.name} />
            <input name="age" type="number" defaultValue={user.age} />
            {error && <div className="error">{error}</div>}
            <button disabled={loading}>Update</button>
        </form>
    );
}

// useUserProfile.js - Business logic only
function useUserProfile(userId) {
    const [user, setUser] = useState(null);
    const [loading, setLoading] = useState(false);
    const [error, setError] = useState(null);

    const updateUser = useCallback(async (formData) => {
        if (formData.age < 18) {
            setError("Must be 18+");
            return;
        }

        setLoading(true);
        setError(null);

        try {
            const updatedUser = await api.updateUser(userId, formData);
            setUser(updatedUser);
            analytics.track("user_updated");
        } catch (err) {
            setError("Update failed");
        } finally {
            setLoading(false);
        }
    }, [userId]);

    return { user, loading, error, updateUser };
}

// UserProfilePage.jsx - Composition only
function UserProfilePage({ userId }) {
    const { user, loading, error, updateUser } = useUserProfile(userId);

    if (!user) return <div>Loading...</div>;

    return (
        <UserProfileForm
            user={user}
            onSubmit={updateUser}
            loading={loading}
            error={error}
        />
    );
}
```

## Testing SRP

### ❌ Violations
```javascript
// ❌ VIOLATION: Tests mixed with source code
// userService.js contains both implementation and tests
export function validateUser(user) { /* validation logic */ }
export function saveUser(user) { /* persistence logic */ }

// Tests in the same file as production code
describe("user service", () => {
    it("should validate user", () => {
        // Tests validation, persistence, email, and logging
        const user = createTestUser();
        expect(validateUser(user)).toBe(true);      // Validation
        expect(saveUser(user)).toBe(true);          // Persistence
        expect(emailService.sentEmails).toBe(1);    // Email
        expect(logger.logs.length).toBe(2);         // Logging
    });
});
```

### ✅ Compliant
```javascript
// ✅ COMPLIANT: Production code only in src/
// src/userService.js
export function validateUser(user) { /* validation logic */ }
export function saveUser(user) { /* persistence logic */ }

// ✅ COMPLIANT: Tests isolated in tests/
// tests/userService.test.js
import { validateUser, saveUser } from '../src/userService.js';

describe("user validation", () => {
    it("should validate user name", () => { /* validation only */ });
});

describe("user persistence", () => {
    it("should save user to database", () => { /* persistence only */ });
});

describe("user notifications", () => {
    it("should send registration email", () => { /* email only */ });
});

describe("user logging", () => {
    it("should log registration activity", () => { /* logging only */ });
});
```

### ✅ Compliant
```javascript
describe("UserValidator", () => {
    it("should validate user name", () => {
        const validator = new UserValidator();
        expect(validator.validateName("John")).toBe(true);
        expect(validator.validateName("")).toBe(false);
    });

    it("should validate user age", () => {
        const validator = new UserValidator();
        expect(validator.validateAge(25)).toBe(true);
        expect(validator.validateAge(15)).toBe(false);
    });
});

describe("UserRepository", () => {
    it("should save user to database", async () => {
        const repo = new UserRepository();
        const user = createTestUser();
        const saved = await repo.save(user);
        expect(saved.id).toBeDefined();
    });
});

describe("EmailService", () => {
    it("should send welcome email", async () => {
        const emailSvc = new EmailService();
        await emailSvc.sendWelcome(testUser);
        expect(emailSvc.sentEmails).toContain(testUser.email);
    });
});
```

## Common JavaScript SRP Patterns

### 1. Pure Functions for Business Logic
```javascript
// ✅ Pure function - single responsibility
function calculateTotal(items) {
    return items.reduce((total, item) => total + item.price * item.quantity, 0);
}

// ❌ Impure function - multiple responsibilities
function processOrder(order) {
    const total = calculateTotal(order.items);  // Business logic
    database.save(order);                       // Side effect
    emailService.sendReceipt(order);            // Side effect
    logger.info(`Order processed: ${order.id}`); // Side effect
    return total;
}
```

### 2. Single Responsibility Modules
```javascript
// ✅ Focused modules
// mathUtils.js - Math utilities only
export function add(a, b) { return a + b; }
export function multiply(a, b) { return a * b; }

// dateUtils.js - Date utilities only
export function formatDate(date) { /* ... */ }
export function parseDate(str) { /* ... */ }

// apiClient.js - API calls only
export function getUsers() { /* ... */ }
export function createUser(user) { /* ... */ }
```

### 3. Custom Hooks (React)
```javascript
// ✅ Single responsibility hooks
function useUserData(userId) {
    // Data fetching only
    const [user, setUser] = useState(null);
    useEffect(() => {
        api.getUser(userId).then(setUser);
    }, [userId]);
    return user;
}

function useUserValidation(user) {
    // Validation only
    const [errors, setErrors] = useState({});
    const validate = useCallback(() => {
        const newErrors = {};
        if (!user.name) newErrors.name = "Required";
        if (user.age < 18) newErrors.age = "Must be 18+";
        setErrors(newErrors);
        return Object.keys(newErrors).length === 0;
    }, [user]);
    return { errors, validate };
}
```

## Tools for SRP Enforcement

### ESLint Rules
```javascript
// .eslintrc.js
module.exports = {
    rules: {
        "max-lines": ["error", 300],           // File size limit
        "max-lines-per-function": ["error", 20], // Function size limit
        "max-params": ["error", 3],            // Parameter limit
        "max-depth": ["error", 3],             // Nesting limit
    }
};
```

### Code Analysis
- **ESLint**: Custom rules for SRP violations
- **SonarJS**: Complexity and maintainability metrics
- **Import Cost**: Bundle size analysis
- **Dependency Cruiser**: Dependency analysis

### IDE Support
- **Refactorings**: Extract function, extract module
- **Code Metrics**: Complexity visualization
- **Dependency Graphs**: Coupling analysis
- **Quick Fixes**: Automated SRP corrections