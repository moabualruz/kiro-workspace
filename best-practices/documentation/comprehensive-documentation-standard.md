# Comprehensive Documentation Standard

**Last Updated**: November 2025  
**Research Sources**: 2025 technical writing best practices, API documentation standards, architecture documentation patterns

---

## Overview

Documentation is essential for code maintainability, onboarding, and knowledge transfer. This standard provides comprehensive guidance for all documentation types across all projects.

**Core Principle**: Documentation should be treated as code—versioned, reviewed, and maintained alongside implementation.

---

## Documentation Types

### 1. Module Documentation

**Purpose**: Explain what a module does and how to use it

**Location**: Module-level comments in source code

**Kotlin/Spring Boot Example**:
```kotlin
/**
 * User management service providing CRUD operations and business logic.
 *
 * This service handles:
 * - User creation with validation
 * - User profile updates
 * - Password management
 * - Tenant isolation
 *
 * @see UserRepository for data access
 * @see UserValidator for validation rules
 */
@Service
class UserService(
    private val userRepository: UserRepository,
    private val validator: UserValidator
) {
    // Implementation
}
```

**TypeScript Example**:
```typescript
/**
 * User management service providing CRUD operations and business logic.
 *
 * This service handles:
 * - User creation with validation
 * - User profile updates
 * - Password management
 * - Tenant isolation
 *
 * @example
 * const service = new UserService(repository);
 * const user = await service.createUser({ email: 'user@example.com' });
 */
export class UserService {
    // Implementation
}
```

### 2. Architecture Documentation

**Purpose**: Explain system design and component relationships

**Location**: `ARCHITECTURE.md` in project root

**Content**:
- System overview
- Component diagram
- Data flow
- Technology choices and rationale
- Deployment architecture
- Scaling strategy

**Template**:
```markdown
# Architecture

## Overview
[High-level system description]

## Components
[Component descriptions and responsibilities]

## Data Flow
[How data moves through the system]

## Technology Stack
[Technologies and why they were chosen]

## Deployment
[How the system is deployed]

## Scaling
[How the system scales]
```

### 3. API Documentation

**Purpose**: Document API endpoints and usage

**Tools**: OpenAPI/Swagger, GraphQL schema

**Kotlin/Spring Boot with Springdoc**:
```kotlin
@RestController
@RequestMapping("/api/users")
@Tag(name = "Users", description = "User management endpoints")
class UserController {
    @GetMapping("/{id}")
    @Operation(summary = "Get user by ID")
    @ApiResponse(responseCode = "200", description = "User found")
    @ApiResponse(responseCode = "404", description = "User not found")
    fun getUser(@PathVariable id: String): UserResponse {
        // Implementation
    }
}
```

### 4. README and Getting Started

**Purpose**: Onboard new developers quickly

**Content**:
- Project overview
- Quick start instructions
- Development setup
- Running tests
- Building and deploying
- Contributing guidelines
- Troubleshooting

**Template**:
```markdown
# Project Name

## Overview
[What this project does]

## Quick Start
[Get running in 5 minutes]

## Development Setup
[Detailed setup instructions]

## Running Tests
[How to run tests]

## Building
[How to build for production]

## Deployment
[How to deploy]

## Contributing
[How to contribute]

## Troubleshooting
[Common issues and solutions]
```

### 5. Code Examples

**Purpose**: Show how to use the code

**Location**: In documentation, README, or dedicated examples directory

**Best Practices**:
- Keep examples simple and focused
- Include error handling
- Show common use cases
- Update with code changes

### 6. Changelog

**Purpose**: Track changes between versions

**Format**: Keep a CHANGELOG.md file

**Template**:
```markdown
# Changelog

## [1.1.0] - 2025-11-24

### Added
- New feature X
- New endpoint /api/users/search

### Changed
- Updated dependency Y to v2.0
- Improved performance of query Z

### Deprecated
- Endpoint /api/users/list (use /api/users instead)

### Removed
- Legacy authentication method

### Fixed
- Bug in user creation
- Race condition in cache

### Security
- Fixed SQL injection vulnerability
```

---

## Documentation Maintenance

### Update Triggers

Update documentation when:
- ✅ Adding new features
- ✅ Changing APIs
- ✅ Updating dependencies
- ✅ Fixing bugs
- ✅ Improving performance
- ✅ Changing deployment process

### Validation

**Checklist**:
- [ ] All public APIs documented
- [ ] Examples compile and run
- [ ] Links are not broken
- [ ] Code examples match implementation
- [ ] Architecture diagram is current
- [ ] README is accurate

### Testing Documentation

**Doc Tests**:
```kotlin
/**
 * Create a new user.
 *
 * @example
 * val service = UserService(repository)
 * val user = service.createUser("john@example.com", "John")
 * assert(user.email == "john@example.com")
 */
fun createUser(email: String, name: String): User {
    // Implementation
}
```

Run doc tests:
```bash
# Kotlin
./gradlew dokkaTest

# TypeScript
npm run test:docs

# Python
pytest --doctest-modules

# Rust
cargo test --doc
```

---

## Language-Specific Guidance

### Kotlin/Spring Boot
- Use Springdoc for API docs
- Use KDoc for code documentation
- Generate docs with `./gradlew dokka`

### TypeScript/Node.js
- Use JSDoc for code documentation
- Use TypeDoc for API docs
- Generate docs with `typedoc`

### Python
- Use docstrings (Google style)
- Use Sphinx for documentation
- Generate docs with `sphinx-build`

### Rust
- Use doc comments (`///`)
- Use `cargo doc` for generation
- Include examples in doc comments

---

## Related Resources

### Workspace Steering Rules
- [specification-process.md](.kiro/steering/specification-process.md)
- [quality-standards.md](.kiro/steering/quality-standards.md)

### Workspace Specs
- [automation-refactor/F4](.kiro/specs/automation-refactor/milestones/m1-restructuring/features/f4-documentation-updates/tasks.md)
- [rust-cli-guide](.kiro/specs/rust-cli-guide/requirements.md)

---

## Summary

Maintain comprehensive documentation:
1. Module documentation in code
2. Architecture documentation in ARCHITECTURE.md
3. API documentation with OpenAPI/GraphQL
4. README for quick start
5. Code examples that work
6. Changelog for version tracking
7. Regular validation and updates
