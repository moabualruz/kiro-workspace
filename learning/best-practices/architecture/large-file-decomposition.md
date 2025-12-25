# Large File Decomposition: Best Practices

## Overview

This document provides detailed guidance on identifying, analyzing, and decomposing large files (often called "god objects" or "god modules") into smaller, more maintainable components.

---

## Why Large Files Are Problematic

### 1. Cognitive Load
- **Mental Model Overload**: Developers must hold too many concepts simultaneously
- **Context Switching**: Navigating between unrelated functions in a single file breaks flow
- **Onboarding Friction**: New team members struggle to understand sprawling files
- **Hidden Dependencies**: Implicit relationships between distant functions are easy to miss

### 2. Merge Conflicts
- **High Collision Rate**: Multiple developers frequently edit the same file
- **Complex Conflict Resolution**: Resolving conflicts requires understanding entire file context
- **Integration Delays**: Teams avoid working on shared files, creating bottlenecks
- **Risk of Breakage**: Merge mistakes have wider blast radius

### 3. Test Isolation
- **Difficult Unit Testing**: Hard to test one responsibility without involving others
- **Slow Test Execution**: Tests must load and initialize unnecessary code
- **Poor Test Coverage**: Developers avoid testing complex files
- **Flaky Tests**: Unrelated changes break tests due to hidden couplings

### 4. Code Quality Erosion
- **Responsibility Dilution**: "Just one more function" mindset leads to bloat
- **Tight Coupling**: Internal functions become interdependent in non-obvious ways
- **Reduced Reusability**: Useful logic buried in large files cannot be easily extracted
- **Compilation Performance**: Large files slow down incremental builds

### 5. Maintenance Burden
- **Debugging Difficulty**: Finding root causes requires searching through hundreds of lines
- **Refactoring Risk**: Changes have unpredictable ripple effects
- **Dead Code Accumulation**: Unused functions hide in the noise
- **Documentation Decay**: Large files resist accurate documentation

---

## Metrics and Thresholds

### Lines of Code (LOC)

| Threshold | Status | Action Required |
|-----------|--------|-----------------|
| **< 300 lines** | ✅ Healthy | Continue monitoring |
| **300-500 lines** | ⚠️ Review | Evaluate for splitting opportunities |
| **500-1000 lines** | 🔶 Should Split | Plan decomposition |
| **1000+ lines** | 🔴 Critical | Immediate decomposition priority |

### Complementary Metrics

**Cyclomatic Complexity**
- File-level complexity > 50: Consider splitting
- Individual function complexity > 10: Extract to separate module

**Responsibility Count**
- 3+ distinct responsibilities: Strong candidate for splitting
- Use heuristic: "Can I describe this file in one sentence?"

**Change Frequency**
- Files changed in 50%+ of commits: High contention → split
- Multiple developers touching same file weekly: Decompose by team ownership

**Dependency Fan-out**
- File imports > 15 other modules: Likely doing too much
- Consider splitting by dependency clusters

**Test-to-Code Ratio**
- Test file > 2x source file: May indicate tangled responsibilities
- Hard to test? Usually means poor separation of concerns

---

## Decomposition Approaches

### 1. By Domain/Responsibility (Recommended)

**Single Responsibility Principle**: Each module does ONE thing well.

**Example Structure:**
```
Before: user_service.py (2000 lines)

After:
├── user_authentication.py    # Login, logout, session management
├── user_profile.py           # Profile CRUD operations
├── user_permissions.py       # Role and permission logic
├── user_notifications.py     # Email, SMS, push notifications
└── user_validation.py        # Input validation, business rules
```

**When to Use:**
- Clear business domain boundaries exist
- Different responsibilities have distinct lifecycles
- Teams own different functional areas

### 2. By Layer (Vertical Slice)

**Layered Architecture**: Separate by architectural responsibility.

**Example Structure:**
```
Before: product_handler.rs (1500 lines)

After:
├── product_api.rs            # HTTP handlers, request/response
├── product_service.rs        # Business logic
├── product_repository.rs     # Database access
├── product_dto.rs            # Data transfer objects
└── product_validator.rs      # Input validation
```

**When to Use:**
- Application follows strict layered architecture
- Clear separation between presentation, logic, and data
- Need to swap out infrastructure (e.g., database)

### 3. By Visibility (API Surface)

**Public vs Internal**: Separate public API from internal implementation.

**Example Structure:**
```
Before: lib.ts (1200 lines)

After:
├── index.ts                  # Public API exports only
├── core/
│   ├── engine.ts            # Internal core logic
│   ├── utils.ts             # Internal utilities
│   └── types.ts             # Internal type definitions
└── public/
    ├── client.ts            # Public client interface
    └── types.ts             # Public type exports
```

**When to Use:**
- Building a library or SDK
- Need strict API compatibility guarantees
- Want to hide implementation details

### 4. By Feature (Vertical Slice + Domain)

**Feature-Complete Modules**: Each module is a complete vertical slice of one feature.

**Example Structure:**
```
Before: dashboard.js (1800 lines)

After:
├── analytics/
│   ├── analytics-widget.js
│   ├── analytics-service.js
│   └── analytics-chart.js
├── reports/
│   ├── report-generator.js
│   ├── report-export.js
│   └── report-schedule.js
└── settings/
    ├── settings-panel.js
    └── settings-persistence.js
```

**When to Use:**
- Feature-based development workflow
- Features evolve independently
- Want to enable/disable features via feature flags

---

## Step-by-Step Decomposition Process

### Phase 1: Analyze and Identify Responsibilities

**Step 1.1: Read and Annotate**
- Read entire file with fresh eyes
- Mark logical sections with comments
- Identify recurring patterns or themes

**Step 1.2: List Responsibilities**
- Write down what the file DOES (not how)
- Group related functions together
- Example: "Handles user authentication, manages profiles, sends notifications"

**Step 1.3: Create Responsibility Map**
```
UserService (2000 lines)
├─ Authentication (functions: login, logout, validateToken, refreshSession)
├─ Profile Management (functions: getProfile, updateProfile, deleteAccount)
├─ Permissions (functions: checkPermission, assignRole, revokeAccess)
├─ Notifications (functions: sendEmail, sendSMS, queueNotification)
└─ Validation (functions: validateEmail, validatePassword, checkUsername)
```

### Phase 2: Map Dependencies

**Step 2.1: Create Call Graph**
- Identify which functions call which
- Tools: IDE "Find Usages", AST-grep, grep
- Document internal vs external calls

**Example:**
```
login()
  ├─ calls: validateEmail() [internal]
  ├─ calls: validatePassword() [internal]
  ├─ calls: database.query() [external]
  └─ calls: sendEmail() [internal]

validateEmail()
  └─ calls: regex library [external]
```

**Step 2.2: Identify Dependency Clusters**
- Functions that call each other = natural module boundary
- Shared state = must stay together (or refactor state management)
- Zero coupling = safe to extract first

**Step 2.3: Draw Module Boundaries**
```
Module: Authentication
├─ login() ──> validateEmail(), validatePassword(), sendEmail()
├─ logout() ──> [no internal deps]
└─ validateToken() ──> [external: JWT library]

Module: Validation
├─ validateEmail() ──> [external: regex]
└─ validatePassword() ──> [external: crypto]
```

### Phase 3: Order Extraction (Critical Step)

**Dependency-First Extraction Rule:**
Extract modules with ZERO internal dependencies first, then work up the dependency chain.

**Extraction Order Example:**
1. **First**: `user_validation.py` (no internal deps, only external libraries)
2. **Second**: `user_notifications.py` (no internal deps, self-contained)
3. **Third**: `user_permissions.py` (may depend on validation)
4. **Fourth**: `user_authentication.py` (depends on validation, notifications)
5. **Last**: `user_profile.py` (may depend on authentication)

**Anti-pattern:**
❌ Extract `authentication` first → breaks because it calls `validation` still in original file

### Phase 4: Extract One Module at a Time

**Step 4.1: Create New File**
```python
# user_validation.py (NEW FILE)

def validate_email(email: str) -> bool:
    """Validate email format using RFC 5322 regex."""
    import re
    pattern = r'^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$'
    return bool(re.match(pattern, email))

def validate_password(password: str) -> tuple[bool, str]:
    """Validate password strength. Returns (is_valid, error_message)."""
    if len(password) < 8:
        return False, "Password must be at least 8 characters"
    if not any(c.isupper() for c in password):
        return False, "Password must contain uppercase letter"
    # ... more rules
    return True, ""
```

**Step 4.2: Update Original File**
```python
# user_service.py (ORIGINAL FILE - UPDATED)

from .user_validation import validate_email, validate_password  # NEW IMPORT

class UserService:
    def login(self, email: str, password: str):
        # OLD CODE (removed):
        # if not self._validate_email(email):
        #     raise ValueError("Invalid email")
        
        # NEW CODE (using imported function):
        if not validate_email(email):
            raise ValueError("Invalid email")
        
        # ... rest of login logic
```

**Step 4.3: Move Tests**
```python
# tests/test_user_validation.py (NEW FILE)

from user_validation import validate_email, validate_password

def test_validate_email_valid():
    assert validate_email("user@example.com") == True

def test_validate_email_invalid():
    assert validate_email("invalid-email") == False

# Move all validation tests here from test_user_service.py
```

### Phase 5: Verify After Each Extraction

**Step 5.1: Build/Compile**
```bash
# Ensure no syntax errors or missing imports
cargo build
# or
npm run build
# or
python -m py_compile user_service.py user_validation.py
```

**Step 5.2: Run Tests**
```bash
# Run full test suite
pytest tests/
# or
cargo test
# or
npm test

# Expected outcome: ALL tests pass (green)
```

**Step 5.3: Check Type Safety (if applicable)**
```bash
# TypeScript
npx tsc --noEmit

# Python
mypy user_service.py user_validation.py

# Rust (already covered by cargo build)
```

**Step 5.4: Verify API Compatibility**
- If extracting from public API, ensure exports remain unchanged
- Check that external consumers still work

**Step 5.5: Commit**
```bash
git add user_validation.py user_service.py tests/
git commit -m "refactor: extract validation logic into separate module

- Move validate_email and validate_password to user_validation.py
- Update imports in user_service.py
- Move validation tests to test_user_validation.py
- All tests passing, no API changes"
```

**CRITICAL**: Commit after EACH successful extraction. Do not extract multiple modules before committing.

### Phase 6: Refactor Extracted Modules

**Step 6.1: Improve Extracted Code**
Now that code is isolated, apply targeted improvements:

```python
# user_validation.py - BEFORE REFACTOR
def validate_password(password: str) -> tuple[bool, str]:
    if len(password) < 8:
        return False, "Password must be at least 8 characters"
    if not any(c.isupper() for c in password):
        return False, "Password must contain uppercase letter"
    if not any(c.islower() for c in password):
        return False, "Password must contain lowercase letter"
    if not any(c.isdigit() for c in password):
        return False, "Password must contain digit"
    return True, ""

# user_validation.py - AFTER REFACTOR
from dataclasses import dataclass
from typing import List, Callable

@dataclass
class PasswordRule:
    check: Callable[[str], bool]
    error_message: str

PASSWORD_RULES = [
    PasswordRule(lambda p: len(p) >= 8, "Password must be at least 8 characters"),
    PasswordRule(lambda p: any(c.isupper() for c in p), "Must contain uppercase letter"),
    PasswordRule(lambda p: any(c.islower() for c in p), "Must contain lowercase letter"),
    PasswordRule(lambda p: any(c.isdigit() for c in p), "Must contain digit"),
]

def validate_password(password: str) -> tuple[bool, List[str]]:
    """Validate password against all rules. Returns (is_valid, list_of_errors)."""
    errors = [rule.error_message for rule in PASSWORD_RULES if not rule.check(password)]
    return len(errors) == 0, errors
```

**Step 6.2: Add Documentation**
```python
"""User validation module.

This module provides validation functions for user input:
- Email format validation (RFC 5322 compliant)
- Password strength validation (configurable rules)
- Username format validation

All validators return descriptive error messages for better UX.
"""
```

**Step 6.3: Optimize Imports**
- Remove unused imports from extracted module
- Group imports logically (stdlib, third-party, local)

### Phase 7: Repeat Until Complete

Repeat phases 4-6 for each remaining module in extraction order until original file is fully decomposed.

**Final State Check:**
- Original file deleted OR reduced to thin coordinator/facade
- All functionality preserved
- All tests passing
- No decrease in test coverage
- Documentation updated

---

## Common Mistakes and How to Avoid Them

### Mistake 1: Extracting Too Much at Once

❌ **Wrong:**
```
Commit: "Refactor user_service into 5 modules"
Changed files: 12
Lines changed: +2000, -2000
```

✅ **Right:**
```
Commit 1: "Extract user_validation module"
Changed files: 3 (user_validation.py, user_service.py, tests)
Lines changed: +150, -120

Commit 2: "Extract user_notifications module"
Changed files: 3
Lines changed: +200, -180

... (continue one module at a time)
```

**Why:** Small commits are easier to review, revert, and debug if something breaks.

### Mistake 2: Breaking API Compatibility

❌ **Wrong:**
```typescript
// BEFORE (public API)
export class UserService {
  login(email: string, password: string): Promise<User>
}

// AFTER (breaking change!)
export { login } from './auth/login'  // Now a function, not a method
```

✅ **Right:**
```typescript
// AFTER (backward compatible)
export class UserService {
  login(email: string, password: string): Promise<User> {
    return login(email, password)  // Delegate to extracted function
  }
}

// Internal use only
export { login } from './auth/login'  // Also available for direct import
```

**Solution:** Maintain facade/adapter in original file if API contract must be preserved.

### Mistake 3: Creating Circular Dependencies

❌ **Wrong:**
```
user_authentication.py imports user_profile.py
user_profile.py imports user_authentication.py
→ ImportError: circular dependency
```

✅ **Right:**
```
user_authentication.py imports user_validation.py
user_profile.py imports user_authentication.py
user_validation.py imports [external libraries only]
→ Clear dependency hierarchy
```

**Detection:**
```bash
# Python
pydeps user_service --show-cycles

# JavaScript
madge --circular src/

# Rust (compiler catches this)
cargo build  # Will error on circular deps
```

**Solution:** Extract shared code into a third module that both can import.

### Mistake 4: Splitting at Wrong Boundaries

❌ **Wrong (splits mid-responsibility):**
```
user_module_1.py  # login, getProfile
user_module_2.py  # logout, updateProfile
→ Related functions scattered
```

✅ **Right (splits by responsibility):**
```
user_authentication.py  # login, logout, validateToken
user_profile.py         # getProfile, updateProfile, deleteAccount
→ Cohesive modules
```

**Principle:** High cohesion within modules, low coupling between modules.

### Mistake 5: Ignoring Shared State

❌ **Wrong:**
```python
# user_service.py
class UserService:
    def __init__(self):
        self.cache = {}  # Shared state!
    
    def login(self):
        self.cache[user_id] = session  # Writes to cache
    
    def get_profile(self):
        return self.cache.get(user_id)  # Reads from cache

# Extract without handling shared state:
# user_authentication.py - login() can't access cache
# user_profile.py - get_profile() can't access cache
→ Broken functionality
```

✅ **Right:**
```python
# user_cache.py (extracted shared state)
class UserCache:
    def __init__(self):
        self._cache = {}
    
    def set(self, user_id, session):
        self._cache[user_id] = session
    
    def get(self, user_id):
        return self._cache.get(user_id)

# user_authentication.py
from user_cache import UserCache

def login(email, password, cache: UserCache):
    # ...
    cache.set(user_id, session)

# user_profile.py
from user_cache import UserCache

def get_profile(user_id, cache: UserCache):
    return cache.get(user_id)
```

**Solution:** Extract shared state into its own module, inject as dependency.

### Mistake 6: Forgetting to Update Documentation

❌ **Wrong:**
```
README.md still says: "All user logic is in user_service.py"
→ Developers waste time looking in wrong place
```

✅ **Right:**
```markdown
# User Module Structure

- `user_authentication.py` - Login, logout, session management
- `user_profile.py` - Profile CRUD operations
- `user_permissions.py` - Role-based access control
- `user_notifications.py` - Email and push notifications
- `user_validation.py` - Input validation logic

See `user_service.py` for backward-compatible facade.
```

**Update Locations:**
- README files
- Architecture documentation
- Code comments referencing old structure
- Import examples in docs

---

## Real-World Examples

### Example 1: 2000-Line UserService

#### Before: Monolithic UserService

```python
# user_service.py (2000 lines)

import re
import bcrypt
import jwt
from datetime import datetime, timedelta
from database import db
from email_client import EmailClient
from sms_client import SMSClient

class UserService:
    def __init__(self):
        self.db = db
        self.email_client = EmailClient()
        self.sms_client = SMSClient()
        self.session_cache = {}
    
    # AUTHENTICATION (400 lines)
    def login(self, email: str, password: str):
        if not self._validate_email(email):
            raise ValueError("Invalid email format")
        
        user = self.db.query("SELECT * FROM users WHERE email = ?", email)
        if not user:
            raise ValueError("User not found")
        
        if not bcrypt.checkpw(password.encode(), user.password_hash):
            raise ValueError("Invalid password")
        
        session = self._create_session(user.id)
        self.session_cache[session.id] = session
        
        self._send_login_notification(user)
        return session
    
    def logout(self, session_id: str):
        if session_id in self.session_cache:
            del self.session_cache[session_id]
        self.db.execute("DELETE FROM sessions WHERE id = ?", session_id)
    
    def validate_token(self, token: str):
        try:
            payload = jwt.decode(token, secret_key, algorithms=['HS256'])
            return payload['user_id']
        except jwt.ExpiredSignatureError:
            raise ValueError("Token expired")
    
    def _create_session(self, user_id: int):
        token = jwt.encode({
            'user_id': user_id,
            'exp': datetime.utcnow() + timedelta(hours=24)
        }, secret_key)
        session_id = self.db.execute(
            "INSERT INTO sessions (user_id, token) VALUES (?, ?)",
            user_id, token
        )
        return Session(id=session_id, token=token)
    
    # PROFILE MANAGEMENT (500 lines)
    def get_profile(self, user_id: int):
        return self.db.query("SELECT * FROM users WHERE id = ?", user_id)
    
    def update_profile(self, user_id: int, data: dict):
        if 'email' in data and not self._validate_email(data['email']):
            raise ValueError("Invalid email format")
        
        self.db.execute("UPDATE users SET ... WHERE id = ?", user_id)
        self._send_profile_update_notification(user_id)
    
    def delete_account(self, user_id: int):
        self.db.execute("DELETE FROM users WHERE id = ?", user_id)
        self.db.execute("DELETE FROM sessions WHERE user_id = ?", user_id)
        self._send_account_deletion_notification(user_id)
    
    # PERMISSIONS (400 lines)
    def check_permission(self, user_id: int, resource: str, action: str):
        roles = self.db.query("SELECT role FROM user_roles WHERE user_id = ?", user_id)
        permissions = self.db.query(
            "SELECT * FROM permissions WHERE role IN (?) AND resource = ?",
            roles, resource
        )
        return any(p.action == action for p in permissions)
    
    def assign_role(self, user_id: int, role: str):
        self.db.execute("INSERT INTO user_roles (user_id, role) VALUES (?, ?)", user_id, role)
    
    def revoke_access(self, user_id: int, resource: str):
        self.db.execute(
            "DELETE FROM user_permissions WHERE user_id = ? AND resource = ?",
            user_id, resource
        )
    
    # NOTIFICATIONS (400 lines)
    def _send_login_notification(self, user):
        if user.notify_on_login:
            self.email_client.send(
                to=user.email,
                subject="New login detected",
                body=f"Login from {request.ip_address}"
            )
    
    def _send_profile_update_notification(self, user_id):
        user = self.get_profile(user_id)
        self.email_client.send(
            to=user.email,
            subject="Profile updated",
            body="Your profile has been updated"
        )
    
    def send_password_reset(self, email: str):
        user = self.db.query("SELECT * FROM users WHERE email = ?", email)
        token = self._generate_reset_token(user.id)
        self.email_client.send(
            to=email,
            subject="Password reset",
            body=f"Reset link: https://example.com/reset?token={token}"
        )
    
    # VALIDATION (300 lines)
    def _validate_email(self, email: str):
        pattern = r'^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$'
        return bool(re.match(pattern, email))
    
    def _validate_password(self, password: str):
        if len(password) < 8:
            return False
        if not any(c.isupper() for c in password):
            return False
        # ... more validation
        return True
    
    # ... 1000 more lines of mixed concerns
```

**Problems:**
- 2000 lines, impossible to understand holistically
- 5 distinct responsibilities mixed together
- Difficult to test (must mock database, email, SMS for every test)
- High merge conflict rate (every feature touches this file)
- Can't reuse validation logic elsewhere

#### After: Decomposed into Focused Modules

**Module 1: user_validation.py (150 lines)**
```python
"""User input validation logic."""

import re
from typing import List
from dataclasses import dataclass

@dataclass
class ValidationResult:
    is_valid: bool
    errors: List[str]

def validate_email(email: str) -> bool:
    """Validate email format per RFC 5322."""
    pattern = r'^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$'
    return bool(re.match(pattern, email))

def validate_password(password: str) -> ValidationResult:
    """Validate password strength."""
    errors = []
    
    if len(password) < 8:
        errors.append("Password must be at least 8 characters")
    if not any(c.isupper() for c in password):
        errors.append("Must contain uppercase letter")
    if not any(c.islower() for c in password):
        errors.append("Must contain lowercase letter")
    if not any(c.isdigit() for c in password):
        errors.append("Must contain digit")
    
    return ValidationResult(is_valid=len(errors) == 0, errors=errors)

def validate_username(username: str) -> bool:
    """Validate username format."""
    return len(username) >= 3 and username.isalnum()
```

**Module 2: user_notifications.py (200 lines)**
```python
"""User notification services."""

from email_client import EmailClient
from sms_client import SMSClient
from database import db

class UserNotifier:
    def __init__(self, email_client: EmailClient, sms_client: SMSClient):
        self.email_client = email_client
        self.sms_client = sms_client
    
    def send_login_notification(self, user_id: int, ip_address: str):
        """Notify user of new login."""
        user = db.query("SELECT * FROM users WHERE id = ?", user_id)
        if not user.notify_on_login:
            return
        
        self.email_client.send(
            to=user.email,
            subject="New login detected",
            body=f"Login from {ip_address} at {datetime.now()}"
        )
    
    def send_profile_update_notification(self, user_id: int):
        """Notify user of profile changes."""
        user = db.query("SELECT * FROM users WHERE id = ?", user_id)
        self.email_client.send(
            to=user.email,
            subject="Profile updated",
            body="Your profile has been successfully updated"
        )
    
    def send_password_reset(self, email: str, reset_token: str):
        """Send password reset email."""
        self.email_client.send(
            to=email,
            subject="Password reset request",
            body=f"Reset your password: https://example.com/reset?token={reset_token}"
        )
    
    def send_account_deletion_notification(self, user_id: int):
        """Notify user of account deletion."""
        user = db.query("SELECT * FROM users WHERE id = ?", user_id)
        self.email_client.send(
            to=user.email,
            subject="Account deleted",
            body="Your account has been permanently deleted"
        )
```

**Module 3: user_authentication.py (300 lines)**
```python
"""User authentication and session management."""

import bcrypt
import jwt
from datetime import datetime, timedelta
from dataclasses import dataclass
from database import db
from user_validation import validate_email
from user_notifications import UserNotifier

@dataclass
class Session:
    id: str
    user_id: int
    token: str
    expires_at: datetime

class AuthenticationService:
    def __init__(self, secret_key: str, notifier: UserNotifier):
        self.secret_key = secret_key
        self.notifier = notifier
        self.session_cache = {}
    
    def login(self, email: str, password: str, ip_address: str) -> Session:
        """Authenticate user and create session."""
        if not validate_email(email):
            raise ValueError("Invalid email format")
        
        user = db.query("SELECT * FROM users WHERE email = ?", email)
        if not user:
            raise ValueError("Invalid credentials")
        
        if not bcrypt.checkpw(password.encode(), user.password_hash):
            raise ValueError("Invalid credentials")
        
        session = self._create_session(user.id)
        self.session_cache[session.id] = session
        
        self.notifier.send_login_notification(user.id, ip_address)
        
        return session
    
    def logout(self, session_id: str):
        """Invalidate user session."""
        if session_id in self.session_cache:
            del self.session_cache[session_id]
        
        db.execute("DELETE FROM sessions WHERE id = ?", session_id)
    
    def validate_token(self, token: str) -> int:
        """Validate JWT token and return user_id."""
        try:
            payload = jwt.decode(token, self.secret_key, algorithms=['HS256'])
            return payload['user_id']
        except jwt.ExpiredSignatureError:
            raise ValueError("Token expired")
        except jwt.InvalidTokenError:
            raise ValueError("Invalid token")
    
    def _create_session(self, user_id: int) -> Session:
        """Create new session with JWT token."""
        expires_at = datetime.utcnow() + timedelta(hours=24)
        
        token = jwt.encode({
            'user_id': user_id,
            'exp': expires_at
        }, self.secret_key)
        
        session_id = db.execute(
            "INSERT INTO sessions (user_id, token, expires_at) VALUES (?, ?, ?)",
            user_id, token, expires_at
        )
        
        return Session(id=session_id, user_id=user_id, token=token, expires_at=expires_at)
```

**Module 4: user_profile.py (250 lines)**
```python
"""User profile management."""

from database import db
from user_validation import validate_email
from user_notifications import UserNotifier

class ProfileService:
    def __init__(self, notifier: UserNotifier):
        self.notifier = notifier
    
    def get_profile(self, user_id: int) -> dict:
        """Retrieve user profile."""
        user = db.query("SELECT * FROM users WHERE id = ?", user_id)
        if not user:
            raise ValueError("User not found")
        return user
    
    def update_profile(self, user_id: int, data: dict):
        """Update user profile fields."""
        if 'email' in data and not validate_email(data['email']):
            raise ValueError("Invalid email format")
        
        # Build dynamic update query
        fields = ', '.join(f"{k} = ?" for k in data.keys())
        values = list(data.values()) + [user_id]
        
        db.execute(f"UPDATE users SET {fields} WHERE id = ?", *values)
        
        self.notifier.send_profile_update_notification(user_id)
    
    def delete_account(self, user_id: int):
        """Permanently delete user account."""
        # Delete user data
        db.execute("DELETE FROM users WHERE id = ?", user_id)
        db.execute("DELETE FROM sessions WHERE user_id = ?", user_id)
        db.execute("DELETE FROM user_roles WHERE user_id = ?", user_id)
        
        self.notifier.send_account_deletion_notification(user_id)
```

**Module 5: user_permissions.py (200 lines)**
```python
"""User permissions and role management."""

from database import db
from typing import List

class PermissionService:
    def check_permission(self, user_id: int, resource: str, action: str) -> bool:
        """Check if user has permission for action on resource."""
        roles = db.query(
            "SELECT role FROM user_roles WHERE user_id = ?",
            user_id
        )
        
        if not roles:
            return False
        
        permissions = db.query(
            """SELECT * FROM permissions 
               WHERE role IN (?) AND resource = ? AND action = ?""",
            [r.role for r in roles], resource, action
        )
        
        return len(permissions) > 0
    
    def assign_role(self, user_id: int, role: str):
        """Assign role to user."""
        db.execute(
            "INSERT INTO user_roles (user_id, role) VALUES (?, ?)",
            user_id, role
        )
    
    def revoke_role(self, user_id: int, role: str):
        """Remove role from user."""
        db.execute(
            "DELETE FROM user_roles WHERE user_id = ? AND role = ?",
            user_id, role
        )
    
    def get_user_roles(self, user_id: int) -> List[str]:
        """Get all roles for user."""
        roles = db.query("SELECT role FROM user_roles WHERE user_id = ?", user_id)
        return [r.role for r in roles]
```

**Benefits Achieved:**
- **Reduced cognitive load**: Each file < 300 lines, single clear purpose
- **Improved testability**: Can test validation without mocking database
- **Better reusability**: Validation logic used by multiple modules
- **Clearer ownership**: Auth team owns authentication.py, Profile team owns profile.py
- **Reduced merge conflicts**: Changes isolated to relevant modules
- **Easier onboarding**: New developers start with one focused module

---

### Example 2: 1500-Line API Handler (Rust)

#### Before: Monolithic Handler

```rust
// product_handler.rs (1500 lines)

use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use validator::Validate;

// DTOs (200 lines)
#[derive(Deserialize, Serialize, Validate)]
pub struct CreateProductRequest {
    #[validate(length(min = 3, max = 100))]
    pub name: String,
    
    #[validate(range(min = 0.01))]
    pub price: f64,
    
    pub description: Option<String>,
    pub category_id: i32,
}

#[derive(Serialize)]
pub struct ProductResponse {
    pub id: i32,
    pub name: String,
    pub price: f64,
    pub description: Option<String>,
    pub category: CategoryResponse,
    pub created_at: String,
}

// More DTOs...

// HTTP Handlers (500 lines)
pub async fn create_product(
    pool: web::Data<PgPool>,
    req: web::Json<CreateProductRequest>,
) -> impl Responder {
    // Validate input
    if let Err(e) = req.validate() {
        return HttpResponse::BadRequest().json(format!("Validation error: {}", e));
    }
    
    // Check category exists
    let category = sqlx::query!("SELECT * FROM categories WHERE id = $1", req.category_id)
        .fetch_optional(pool.get_ref())
        .await
        .unwrap();
    
    if category.is_none() {
        return HttpResponse::NotFound().json("Category not found");
    }
    
    // Insert product
    let product = sqlx::query!(
        "INSERT INTO products (name, price, description, category_id) VALUES ($1, $2, $3, $4) RETURNING *",
        req.name, req.price, req.description, req.category_id
    )
    .fetch_one(pool.get_ref())
    .await
    .unwrap();
    
    // Send notification
    send_product_created_notification(&product).await;
    
    HttpResponse::Created().json(ProductResponse::from(product))
}

pub async fn get_product(
    pool: web::Data<PgPool>,
    product_id: web::Path<i32>,
) -> impl Responder {
    let product = sqlx::query!("SELECT * FROM products WHERE id = $1", product_id.into_inner())
        .fetch_optional(pool.get_ref())
        .await
        .unwrap();
    
    match product {
        Some(p) => HttpResponse::Ok().json(ProductResponse::from(p)),
        None => HttpResponse::NotFound().json("Product not found"),
    }
}

// More handlers...

// Business Logic (400 lines)
async fn send_product_created_notification(product: &Product) {
    // Email admin
    // Update search index
    // Invalidate cache
}

fn calculate_discount(price: f64, category: &str) -> f64 {
    // Complex discount logic
}

// Database Queries (400 lines)
async fn query_products_with_filters(
    pool: &PgPool,
    filters: ProductFilters,
) -> Result<Vec<Product>, sqlx::Error> {
    // Complex SQL building
}
```

#### After: Decomposed Structure

```rust
// product_dto.rs (150 lines)
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct CreateProductRequest {
    #[validate(length(min = 3, max = 100))]
    pub name: String,
    
    #[validate(range(min = 0.01))]
    pub price: f64,
    
    pub description: Option<String>,
    pub category_id: i32,
}

#[derive(Serialize)]
pub struct ProductResponse {
    pub id: i32,
    pub name: String,
    pub price: f64,
    pub description: Option<String>,
    pub category: CategoryResponse,
    pub created_at: String,
}

impl From<Product> for ProductResponse {
    fn from(product: Product) -> Self {
        // Conversion logic
    }
}
```

```rust
// product_repository.rs (250 lines)
use sqlx::PgPool;
use crate::models::Product;

pub struct ProductRepository {
    pool: PgPool,
}

impl ProductRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    pub async fn create(&self, req: CreateProductRequest) -> Result<Product, sqlx::Error> {
        sqlx::query_as!(
            Product,
            "INSERT INTO products (name, price, description, category_id) VALUES ($1, $2, $3, $4) RETURNING *",
            req.name, req.price, req.description, req.category_id
        )
        .fetch_one(&self.pool)
        .await
    }
    
    pub async fn find_by_id(&self, id: i32) -> Result<Option<Product>, sqlx::Error> {
        sqlx::query_as!(Product, "SELECT * FROM products WHERE id = $1", id)
            .fetch_optional(&self.pool)
            .await
    }
    
    pub async fn find_with_filters(&self, filters: ProductFilters) -> Result<Vec<Product>, sqlx::Error> {
        // Complex query building logic isolated here
    }
}
```

```rust
// product_service.rs (300 lines)
use crate::repository::ProductRepository;
use crate::dto::{CreateProductRequest, ProductResponse};
use crate::notifications::ProductNotifier;

pub struct ProductService {
    repository: ProductRepository,
    notifier: ProductNotifier,
}

impl ProductService {
    pub fn new(repository: ProductRepository, notifier: ProductNotifier) -> Self {
        Self { repository, notifier }
    }
    
    pub async fn create_product(&self, req: CreateProductRequest) -> Result<ProductResponse, ServiceError> {
        // Validate
        req.validate()?;
        
        // Business logic
        let product = self.repository.create(req).await?;
        
        // Side effects
        self.notifier.product_created(&product).await;
        
        Ok(ProductResponse::from(product))
    }
    
    pub async fn get_product(&self, id: i32) -> Result<ProductResponse, ServiceError> {
        let product = self.repository
            .find_by_id(id)
            .await?
            .ok_or(ServiceError::NotFound)?;
        
        Ok(ProductResponse::from(product))
    }
    
    pub fn calculate_discount(&self, price: f64, category: &str) -> f64 {
        // Discount calculation logic
    }
}
```

```rust
// product_api.rs (200 lines)
use actix_web::{web, HttpResponse, Responder};
use crate::service::ProductService;
use crate::dto::CreateProductRequest;

pub async fn create_product(
    service: web::Data<ProductService>,
    req: web::Json<CreateProductRequest>,
) -> impl Responder {
    match service.create_product(req.into_inner()).await {
        Ok(product) => HttpResponse::Created().json(product),
        Err(e) => e.into_http_response(),
    }
}

pub async fn get_product(
    service: web::Data<ProductService>,
    product_id: web::Path<i32>,
) -> impl Responder {
    match service.get_product(product_id.into_inner()).await {
        Ok(product) => HttpResponse::Ok().json(product),
        Err(e) => e.into_http_response(),
    }
}

// Other handlers...
```

**Improvement Summary:**
- Separation of concerns: API → Service → Repository
- Testability: Can unit test service logic without HTTP layer
- Reusability: Repository can be used by background jobs
- Type safety: DTOs clearly separate request/response contracts

---

## Metrics for Success

After decomposition, measure:

✅ **File Size:** All files < 500 lines
✅ **Build Time:** Incremental builds faster (only changed modules recompile)
✅ **Test Coverage:** Maintained or increased (easier to test isolated modules)
✅ **Merge Conflicts:** Reduced by 50%+ (changes isolated to relevant modules)
✅ **Onboarding Time:** New developers productive faster
✅ **Bug Localization:** Issues easier to trace to specific module

---

## Conclusion

Large file decomposition is a **gradual, deliberate process** requiring:

1. **Analysis** before action (understand responsibilities)
2. **Dependency mapping** to determine extraction order
3. **One module at a time** with verification after each
4. **Backward compatibility** preservation when needed
5. **Documentation updates** to reflect new structure

The result is a more maintainable, testable, and scalable codebase where changes are isolated, ownership is clear, and cognitive load is reduced.

**When to decompose:** Don't wait until files hit 2000 lines. Start reviewing at 300 lines, plan decomposition at 500 lines. Prevention is easier than cure.
