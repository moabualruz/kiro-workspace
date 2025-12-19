## Single Responsibility Principle Enforcement
Enforce SRP at all levels. Each component: one reason to change. Violations: immediate correction.

**Reference:** learning/best-practices/srp-universal-guide.md

**Levels:**
- Variable: One type/purpose, descriptive name
- Function: One operation/side effect, max 20 lines
- Test Isolation: Tests in tests/ directory, never in source
- File: One concern, max 300 lines, tests isolated
- Module: One abstraction, clear boundaries
- Package: Common theme, stable interfaces
- Application: One purpose, minimal features

**Function Rules:**
- One operation, one side effect
- Single abstraction
- No flag parameters
- Max 20 lines

**Prohibited:**
- Multiple operations/side effects
- Flag parameters
- Mixed concerns

**Examples:**
- ❌ processUser() validates/saves/emails/logs
- ✅ validateUser(), saveUser(), sendEmail(), logActivity()

**Detection/Correction:**
- Reviews, analysis, dependency checks
- Immediate refactor
- Move test code from source to tests/

**Penalties:** Immediate refactor, rejection, debt tracking, review.

**Test Isolation:**
- Zero test code in source
- Dedicated tests/ directory
- Mirror structure (src/foo.rs → tests/foo_tests.rs)
- Exclude from production builds
- Separate dependencies/CI

**Violation Actions:** Extract to tests/, restructure, cleanup.

**Language-Specific:** See learning/best-practices/{lang}/srp-implementation.md