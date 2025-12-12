# Comprehensive Coding Standards

This document consolidates coding standards across all supported languages and frameworks. These standards ensure code quality, consistency, and maintainability across the entire workspace.

## Universal Principles

All code, regardless of language, should follow these principles:

### 1. Code Quality

- **Readability**: Code should be easy to understand at first glance
- **Simplicity**: Prefer simple solutions over complex ones
- **DRY (Don't Repeat Yourself)**: Avoid code duplication
- **SOLID Principles**: Follow SOLID design principles
- **Clean Code**: Write code that is self-documenting

### 2. Error Handling

- **Explicit Errors**: Always handle errors explicitly
- **Meaningful Messages**: Provide clear error messages
- **Fail Fast**: Detect and report errors early
- **Recovery**: Implement recovery strategies where appropriate
- **Logging**: Log errors with sufficient context

### 3. Testing

- **Unit Tests**: Test individual functions and classes
- **Integration Tests**: Test component interactions
- **Coverage**: Aim for >80% code coverage
- **Meaningful Tests**: Test behavior, not implementation
- **Isolation**: Tests should be independent

### 4. Documentation

- **Code Comments**: Explain "why", not "what"
- **Function Documentation**: Document parameters and return values
- **Type Documentation**: Document complex types and interfaces
- **Examples**: Provide usage examples for public APIs
- **README**: Maintain up-to-date project documentation

### 5. Performance

- **Efficiency**: Write efficient code
- **Profiling**: Profile before optimizing
- **Caching**: Use caching appropriately
- **Lazy Loading**: Load resources on demand
- **Monitoring**: Monitor performance in production

## Language-Specific Standards

### TypeScript/JavaScript

#### Code Quality Rules

```typescript
// ✅ Use strict mode
'use strict';

// ✅ Use const by default, let when needed, avoid var
const immutableValue = 42;
let mutableValue = 0;

// ✅ Use arrow functions for callbacks
const items = [1, 2, 3];
const doubled = items.map(x => x * 2);

// ✅ Use template literals
const name = 'World';
const greeting = `Hello, ${name}!`;

// ✅ Use destructuring
const { name, email } = user;
const [first, second] = array;

// ✅ Use async/await instead of .then()
async function fetchUser(id: string): Promise<User> {
  const response = await fetch(`/api/users/${id}`);
  return response.json();
}

// ❌ Avoid var
var oldStyle = 'avoid';

// ❌ Avoid callback hell
function fetchData(callback) {
  fetch('/api/data').then(response => {
    response.json().then(data => {
      callback(data);
    });
  });
}

// ❌ Avoid string concatenation
const message = 'Hello ' + name + '!';

// ❌ Avoid any type
function process(data: any) {
  // type safety lost
}
```

#### Formatting Rules

- **Indentation**: 2 spaces
- **Line Length**: Max 100 characters
- **Semicolons**: Always use semicolons
- **Quotes**: Use single quotes for strings
- **Trailing Commas**: Use trailing commas in multi-line objects/arrays
- **Spaces**: Use spaces around operators

```typescript
// ✅ Good formatting
const config = {
  host: 'localhost',
  port: 3000,
  debug: true,
};

function calculateSum(a: number, b: number): number {
  return a + b;
}

// ❌ Bad formatting
const config={host:'localhost',port:3000,debug:true}
function calculateSum(a:number,b:number):number{return a+b}
```

#### Linting Rules

- **ESLint**: Use ESLint for code quality
- **Prettier**: Use Prettier for code formatting
- **No Unused Variables**: Remove unused imports and variables
- **No Console Logs**: Remove console.log in production code
- **No Magic Numbers**: Extract magic numbers to named constants

```typescript
// ✅ ESLint compliant
import { UserService } from './services/user.service';

const MAX_RETRIES = 3;

export class UserController {
  constructor(private userService: UserService) {}

  async getUser(id: string): Promise<User> {
    return this.userService.findById(id);
  }
}

// ❌ ESLint violations
import { UserService } from './services/user.service';
import { unused } from './unused';

export class UserController {
  constructor(private userService: UserService) {}

  async getUser(id: string): Promise<User> {
    console.log('Getting user:', id);
    return this.userService.findById(id);
  }
}
```

### Python

#### Code Quality Rules

```python
# ✅ Use type hints
def calculate_sum(a: int, b: int) -> int:
    return a + b

# ✅ Use f-strings
name = 'World'
greeting = f'Hello, {name}!'

# ✅ Use context managers
with open('file.txt') as f:
    content = f.read()

# ✅ Use list comprehensions
numbers = [1, 2, 3, 4, 5]
squared = [x ** 2 for x in numbers]

# ✅ Use meaningful variable names
user_count = 42
is_active = True

# ❌ Avoid bare except
try:
    process_data()
except:
    pass

# ❌ Avoid mutable default arguments
def add_item(item, items=[]):
    items.append(item)
    return items

# ❌ Avoid string formatting with %
message = 'Hello %s' % name

# ❌ Avoid magic numbers
if age > 18:
    grant_access()
```

#### Formatting Rules

- **Indentation**: 4 spaces
- **Line Length**: Max 100 characters (PEP 8)
- **Blank Lines**: 2 blank lines between top-level definitions
- **Imports**: Group imports (stdlib, third-party, local)
- **Naming**: Use snake_case for functions and variables

```python
# ✅ Good formatting
import os
import sys
from typing import List

from fastapi import FastAPI
from sqlalchemy import create_engine

from app.config import settings
from app.models import User

MAX_USERS = 100

def get_user(user_id: int) -> User:
    """Get user by ID."""
    return db.query(User).filter(User.id == user_id).first()

# ❌ Bad formatting
import os,sys
from typing import List
from fastapi import FastAPI
from sqlalchemy import create_engine
from app.config import settings
from app.models import User
max_users=100
def getUser(userId:int)->User:
    return db.query(User).filter(User.id==userId).first()
```

#### Linting Rules

- **Flake8**: Use Flake8 for code quality
- **Black**: Use Black for code formatting
- **MyPy**: Use MyPy for type checking
- **No Unused Imports**: Remove unused imports
- **No Bare Except**: Always specify exception types

```python
# ✅ Flake8 compliant
from typing import Optional

def process_user(user_id: int) -> Optional[dict]:
    """Process user data."""
    try:
        user = get_user(user_id)
        return user.to_dict()
    except UserNotFound:
        logger.warning(f'User {user_id} not found')
        return None

# ❌ Flake8 violations
import os
import sys
from typing import Optional

def process_user(user_id: int) -> Optional[dict]:
    try:
        user = get_user(user_id)
        return user.to_dict()
    except:
        return None
```

### Rust

#### Code Quality Rules

```rust
// ✅ Use Result for error handling
fn read_file(path: &str) -> Result<String, std::io::Error> {
    std::fs::read_to_string(path)
}

// ✅ Use pattern matching
match result {
    Ok(value) => println!("Success: {}", value),
    Err(e) => eprintln!("Error: {}", e),
}

// ✅ Use iterators
let numbers = vec![1, 2, 3, 4, 5];
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();

// ✅ Use meaningful variable names
let user_count = 42;
let is_active = true;

// ❌ Avoid unwrap in production code
let value = result.unwrap(); // panics on error

// ❌ Avoid clone when not necessary
let cloned = original.clone();

// ❌ Avoid mutable global state
static mut COUNTER: i32 = 0;

// ❌ Avoid unsafe code unless necessary
unsafe {
    // dangerous code
}
```

#### Formatting Rules

- **Indentation**: 4 spaces
- **Line Length**: Max 100 characters
- **Naming**: Use snake_case for functions and variables
- **Constants**: Use SCREAMING_SNAKE_CASE
- **Modules**: Use snake_case

```rust
// ✅ Good formatting
const MAX_USERS: usize = 100;

pub struct User {
    id: String,
    email: String,
    name: String,
}

impl User {
    pub fn new(id: String, email: String, name: String) -> Self {
        User { id, email, name }
    }

    pub fn get_email(&self) -> &str {
        &self.email
    }
}

// ❌ Bad formatting
const maxUsers:usize=100;
pub struct User{id:String,email:String,name:String}
impl User{pub fn new(id:String,email:String,name:String)->Self{User{id,email,name}}
pub fn getEmail(&self)->&str{&self.email}}
```

#### Linting Rules

- **Clippy**: Use Clippy for code quality
- **Rustfmt**: Use Rustfmt for code formatting
- **No Unwrap**: Avoid unwrap in production code
- **No Panic**: Avoid panic in libraries
- **No Unsafe**: Minimize unsafe code

```rust
// ✅ Clippy compliant
pub fn process_user(user_id: &str) -> Result<User, UserError> {
    let user = get_user(user_id)?;
    Ok(user)
}

// ❌ Clippy violations
pub fn process_user(user_id: &str) -> Result<User, UserError> {
    match get_user(user_id) {
        Ok(user) => Ok(user),
        Err(e) => Err(e),
    }
}
```

### Kotlin

#### Code Quality Rules

```kotlin
// ✅ Use data classes
data class User(
    val id: String,
    val email: String,
    val name: String,
)

// ✅ Use extension functions
fun String.isValidEmail(): Boolean {
    return this.contains("@")
}

// ✅ Use scope functions
val user = User("1", "user@example.com", "John").apply {
    println("Created user: $name")
}

// ✅ Use sealed classes for type-safe results
sealed class Result<out T> {
    data class Success<T>(val data: T) : Result<T>()
    data class Error(val exception: Exception) : Result<Nothing>()
}

// ❌ Avoid mutable properties
var mutableValue = 42

// ❌ Avoid null checks
val value: String? = null
if (value != null) {
    println(value)
}

// ❌ Avoid raw types
val list: List = mutableListOf()

// ❌ Avoid nested if statements
if (condition1) {
    if (condition2) {
        if (condition3) {
            doSomething()
        }
    }
}
```

#### Formatting Rules

- **Indentation**: 4 spaces
- **Line Length**: Max 100 characters
- **Naming**: Use camelCase for functions and variables
- **Constants**: Use SCREAMING_SNAKE_CASE
- **Classes**: Use PascalCase

```kotlin
// ✅ Good formatting
const val MAX_USERS = 100

class UserService(private val userRepository: UserRepository) {
    fun getUser(userId: String): User? {
        return userRepository.findById(userId)
    }

    fun createUser(email: String, name: String): User {
        return userRepository.save(User(email = email, name = name))
    }
}

// ❌ Bad formatting
const val maxUsers=100
class UserService(private val userRepository:UserRepository){
fun getUser(userId:String):User?{return userRepository.findById(userId)}
fun createUser(email:String,name:String):User{return userRepository.save(User(email=email,name=name))}}
```

#### Linting Rules

- **Detekt**: Use Detekt for code quality
- **Ktlint**: Use Ktlint for code formatting
- **No Null Checks**: Use safe calls and Elvis operator
- **No Nested Conditions**: Use early returns
- **No Mutable Properties**: Prefer immutability

```kotlin
// ✅ Detekt compliant
fun processUser(userId: String): User? {
    return userRepository.findById(userId)?.apply {
        logger.info("Processing user: $name")
    }
}

// ❌ Detekt violations
fun processUser(userId: String): User? {
    val user = userRepository.findById(userId)
    if (user != null) {
        logger.info("Processing user: ${user.name}")
        return user
    }
    return null
}
```

### Go

#### Code Quality Rules

```go
// ✅ Use error handling
func readFile(path string) (string, error) {
    data, err := ioutil.ReadFile(path)
    if err != nil {
        return "", err
    }
    return string(data), nil
}

// ✅ Use interfaces
type Reader interface {
    Read(p []byte) (n int, err error)
}

// ✅ Use defer for cleanup
func processFile(path string) error {
    file, err := os.Open(path)
    if err != nil {
        return err
    }
    defer file.Close()
    // process file
    return nil
}

// ✅ Use meaningful variable names
userCount := 42
isActive := true

// ❌ Avoid ignoring errors
_ = os.Remove("file.txt")

// ❌ Avoid bare if statements
if err != nil {
    // handle error
}

// ❌ Avoid global variables
var globalCounter int

// ❌ Avoid panic in production code
panic("something went wrong")
```

#### Formatting Rules

- **Indentation**: Tabs (Go standard)
- **Line Length**: Max 100 characters
- **Naming**: Use camelCase for functions and variables
- **Constants**: Use camelCase
- **Packages**: Use lowercase

```go
// ✅ Good formatting
package user

import (
    "fmt"
    "log"
)

const maxUsers = 100

func GetUser(userID string) (*User, error) {
    user, err := repository.FindByID(userID)
    if err != nil {
        log.Printf("Error finding user: %v", err)
        return nil, err
    }
    return user, nil
}

// ❌ Bad formatting
package user
import("fmt";"log")
const MaxUsers=100
func getUser(userID string)(*User,error){user,err:=repository.FindByID(userID);if err!=nil{log.Printf("Error finding user: %v",err);return nil,err};return user,nil}
```

#### Linting Rules

- **Golangci-lint**: Use Golangci-lint for code quality
- **Gofmt**: Use Gofmt for code formatting
- **No Unused Variables**: Remove unused variables
- **No Bare Returns**: Avoid bare returns in functions
- **Error Handling**: Always handle errors

```go
// ✅ Golangci-lint compliant
func processUser(userID string) (*User, error) {
    user, err := getUser(userID)
    if err != nil {
        return nil, fmt.Errorf("failed to get user: %w", err)
    }
    return user, nil
}

// ❌ Golangci-lint violations
func processUser(userID string) (*User, error) {
    user, _ := getUser(userID)
    return user, nil
}
```

## Code Quality Metrics

### Coverage

- **Target**: >80% code coverage
- **Critical Paths**: 100% coverage for critical paths
- **Exclusions**: Exclude generated code and test utilities

### Complexity

- **Cyclomatic Complexity**: Keep functions < 10
- **Cognitive Complexity**: Keep functions < 15
- **Function Length**: Keep functions < 50 lines

### Duplication

- **Code Duplication**: < 5% duplication
- **Extract Methods**: Extract duplicated code into methods
- **Reuse**: Reuse existing utilities and libraries

## Linting Configuration

### ESLint (.eslintrc.json)

```json
{
  "extends": ["eslint:recommended", "prettier"],
  "rules": {
    "no-console": "warn",
    "no-unused-vars": "error",
    "no-var": "error",
    "prefer-const": "error"
  }
}
```

### Flake8 (.flake8)

```ini
[flake8]
max-line-length = 100
exclude = .git,__pycache__,venv
ignore = E203,W503
```

### Clippy (Rust)

```bash
cargo clippy -- -D warnings
```

### Detekt (Kotlin)

```yaml
detekt:
  config: detekt.yml
  baseline: detekt-baseline.xml
```

### Golangci-lint (.golangci.yml)

```yaml
linters:
  enable:
    - gofmt
    - govet
    - golint
    - errcheck
```

## Continuous Integration

All code must pass:

1. **Linting**: No linting errors
2. **Type Checking**: No type errors
3. **Tests**: All tests pass
4. **Coverage**: Coverage > 80%
5. **Security**: No security vulnerabilities

## Code Review Checklist

Before submitting code for review:

- [ ] Code follows language-specific standards
- [ ] Code passes all linters
- [ ] Code has >80% test coverage
- [ ] Code has meaningful comments
- [ ] Code has no console.log/print statements
- [ ] Code handles errors appropriately
- [ ] Code is performant
- [ ] Code is documented
- [ ] Code follows DRY principle
- [ ] Code follows SOLID principles

## References

- [Google Style Guides](https://google.github.io/styleguide/)
- [Airbnb JavaScript Style Guide](https://github.com/airbnb/javascript)
- [PEP 8 - Python Style Guide](https://www.python.org/dev/peps/pep-0008/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Kotlin Coding Conventions](https://kotlinlang.org/docs/coding-conventions.html)
- [Go Code Review Comments](https://github.com/golang/go/wiki/CodeReviewComments)
