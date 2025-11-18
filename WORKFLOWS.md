# Common Workflows

This document describes the most common workflows you'll perform with AutoHelper. Each workflow includes step-by-step instructions, examples, and expected outcomes.

---

## Workflow 1: Create a Project

**Purpose**: Set up a new project with architecture and technology stack selection.

**Time**: 5-10 minutes

**Prerequisites**: AutoHelper installed, workspace initialized

### Steps

#### 1. Start Project Creation
```bash
wst project create
```

#### 2. Provide Project Details
Answer the interactive prompts:

```
? Project name: my-api
  → Use lowercase with hyphens (e.g., user-service, order-api)

? Architecture type: (microservices / monolith / serverless)
  → microservices
  → Choose based on your scalability needs

? Technology stack: (rust / typescript / python / go / kotlin)
  → rust
  → Choose your primary language

? Framework: (axum / nestjs / fastapi / gin / spring-boot)
  → axum
  → Choose the web framework for your language

? Database: (postgresql / mongodb / dynamodb / none)
  → postgresql
  → Choose your primary data store

? Workspace type: (personal / commercial / open-source)
  → personal
  → Affects learning and governance rules

? Compliance requirements: (hipaa / pci-dss / sox / none)
  → none
  → Select applicable compliance standards

? Business documents: (path to documents)
  → (skip for now)
  → Provide ERDs, requirements, or samples later
```

#### 3. Review Generated Specifications
```bash
wst spec review my-api
```

Review:
- `requirements.md` - Feature requirements
- `design.md` - Technical design
- `tasks.md` - Implementation tasks

#### 4. Confirm Project Creation
```bash
wst project confirm my-api
```

### Expected Outcome

```
✓ Project created: my-api
✓ Metadata initialized
✓ Specifications generated
✓ Project structure created
✓ Ready for entity addition

Project location: projects/my-api/
Metadata location: .kiro/specs/my-api/
```

### Next Steps

- Add entities: `wst entity add my-api`
- Add integrations: `wst integration add my-api`
- Generate code: `wst generate my-api`

---

## Workflow 2: Add an Entity

**Purpose**: Add a domain object with automatic CRUD, GraphQL, and database migration generation.

**Time**: 3-5 minutes per entity

**Prerequisites**: Project created

### Steps

#### 1. Start Entity Addition
```bash
wst entity add my-api
```

#### 2. Define Entity Details
Answer the interactive prompts:

```
? Entity name: User
  → Use PascalCase (e.g., User, Order, Product)

? Fields: (interactive builder)
  → name: string (required)
  → email: string (required, unique)
  → age: integer (optional)
  → created_at: timestamp (auto)
  → updated_at: timestamp (auto)

? Relationships: (interactive builder)
  → User has many Orders
  → User has many Addresses

? Validation rules: (interactive builder)
  → email must be valid email format
  → age must be between 0 and 150
```

#### 3. Review Generated Code
```bash
wst diff my-api
```

Review:
- CRUD endpoints (GET, POST, PUT, DELETE)
- GraphQL queries and mutations
- Database migration
- Unit tests
- Type definitions

#### 4. Approve Entity Addition
```bash
wst entity confirm my-api User
```

### Expected Outcome

```
✓ Entity defined: User
✓ CRUD endpoints generated (5 endpoints)
✓ GraphQL operations generated (4 operations)
✓ Database migration generated
✓ Unit tests generated (8 tests)
✓ Type definitions generated

Generated files:
- src/entities/user.entity.ts
- src/controllers/user.controller.ts
- src/services/user.service.ts
- src/repositories/user.repository.ts
- src/graphql/user.resolver.ts
- migrations/001_create_users_table.sql
- tests/user.test.ts
```

### Example: Complete Entity Definition

```
Entity: Order
Fields:
  - id: UUID (auto)
  - user_id: UUID (required, foreign key)
  - total_amount: decimal (required)
  - status: enum (pending, processing, completed, cancelled)
  - created_at: timestamp (auto)
  - updated_at: timestamp (auto)

Relationships:
  - Order belongs to User
  - Order has many OrderItems

Validation:
  - total_amount must be > 0
  - status must be valid enum value
```

### Next Steps

- Add more entities: `wst entity add my-api`
- Add integrations: `wst integration add my-api`
- Generate code: `wst generate my-api`

---

## Workflow 3: Generate Code

**Purpose**: Generate code from templates and boilerplates, with validation and approval.

**Time**: 5-10 minutes

**Prerequisites**: Project created, entities defined

### Steps

#### 1. Review Changes
```bash
wst diff my-api
```

Shows:
- New files to be created
- Modified files
- Deleted files
- Summary of changes

#### 2. Start Generation
```bash
wst generate my-api
```

#### 3. Review Approval Requirements
```
⚠ Approval required for:
  - New entity: User
  - New API endpoints: 5
  - Database migration: create_users_table
  - GraphQL operations: 4
  - Unit tests: 8

Review changes? (yes/no/review) review
```

#### 4. Review Detailed Changes
```bash
# View specific file changes
wst diff my-api --file src/entities/user.entity.ts

# View migration SQL
wst diff my-api --file migrations/001_create_users_table.sql
```

#### 5. Approve Generation
```bash
# Approve all changes
wst generate my-api --approve

# Or approve interactively
wst generate my-api
# Answer: yes
```

#### 6. Verify Generation
```bash
# Check generation status
wst status my-api

# Run tests
wst test my-api

# Check for linting errors
wst lint my-api
```

### Expected Outcome

```
✓ Generation approved
✓ Code generated (42 files)
✓ Metadata updated
✓ Audit trail created
✓ All tests passed (15 tests)
✓ No linting errors

Generation summary:
- Files created: 42
- Files modified: 3
- Files deleted: 0
- Total lines added: 1,247
- Total lines removed: 0
```

### Next Steps

- Start development: `wst dev my-api`
- Run tests: `wst test my-api`
- Deploy: `wst deploy my-api`

---

## Workflow 4: Migrate a Project

**Purpose**: Migrate legacy projects into the workspace with automatic domain extraction.

**Time**: 15-30 minutes

**Prerequisites**: Legacy project source code available

### Steps

#### 1. Start Migration
```bash
wst project migrate
```

#### 2. Provide Legacy Project Details
```
? Legacy project path: /path/to/legacy-project
? Target project name: legacy-api
? Target architecture: microservices
? Target technology stack: typescript
? Target framework: nestjs
```

#### 3. Analyze Legacy Project
```bash
# AutoHelper analyzes:
# - Existing entities and models
# - API endpoints and operations
# - Database schema
# - Business logic patterns
# - Dependencies and integrations
```

#### 4. Review Extracted Domain Model
```bash
wst migration review legacy-api
```

Review:
- Extracted entities
- Extracted APIs
- Extracted events
- Extracted integrations

#### 5. Confirm Migration
```bash
wst migration confirm legacy-api
```

#### 6. Generate New Project
```bash
wst generate legacy-api
```

### Expected Outcome

```
✓ Legacy project analyzed
✓ Domain model extracted
✓ New project created: legacy-api
✓ Code generated from extracted model
✓ Metadata initialized
✓ Ready for development

Migration summary:
- Entities extracted: 12
- APIs extracted: 45
- Events extracted: 8
- Integrations extracted: 3
```

### Next Steps

- Review generated code: `wst diff legacy-api`
- Run tests: `wst test legacy-api`
- Compare with original: `wst migration compare legacy-api`

---

## Workflow 5: Evolve Workspace

**Purpose**: Analyze projects to extract patterns and improve templates and rules.

**Time**: 30-60 minutes (runs in background)

**Prerequisites**: Multiple projects in workspace

### Steps

#### 1. Start Evolution Cycle
```bash
wst workspace evolve
```

#### 2. Analyze Projects
```bash
# AutoHelper analyzes:
# - Naming patterns across projects
# - Architectural patterns
# - Domain patterns
# - Code patterns
# - Common issues and fixes
```

#### 3. Review Proposals
```bash
wst evolution review
```

Review proposed improvements:
- Template improvements
- Boilerplate enhancements
- Rule updates
- Naming convention suggestions

#### 4. Approve Improvements
```bash
# Review specific proposal
wst evolution review --proposal naming-conventions

# Approve proposal
wst evolution approve --proposal naming-conventions

# Or approve all
wst evolution approve --all
```

#### 5. Apply Improvements
```bash
wst evolution apply
```

#### 6. Validate Improvements
```bash
# Test with new project
wst project create --test

# Run tests
wst test --all

# Check for regressions
wst validate --all
```

### Expected Outcome

```
✓ Evolution cycle completed
✓ Patterns analyzed (12 projects)
✓ Improvements proposed (8 proposals)
✓ Improvements approved (8 proposals)
✓ Improvements applied
✓ All tests passed

Evolution summary:
- Naming patterns discovered: 3
- Architectural patterns discovered: 5
- Template improvements: 4
- Boilerplate enhancements: 2
- Rule updates: 2
```

### Next Steps

- Create new projects with improved templates
- Monitor for additional patterns
- Run evolution cycle periodically (monthly/quarterly)

---

## Workflow Decision Tree

```
What do you want to do?

├─ Create a new project?
│  └─ → Workflow 1: Create a Project
│
├─ Add a domain object to existing project?
│  └─ → Workflow 2: Add an Entity
│
├─ Generate code from templates?
│  └─ → Workflow 3: Generate Code
│
├─ Migrate legacy project?
│  └─ → Workflow 4: Migrate a Project
│
└─ Improve workspace templates?
   └─ → Workflow 5: Evolve Workspace
```

---

## Tips for Success

1. **Start with Workflow 1**: Create a project first
2. **Add entities incrementally**: Add one entity at a time
3. **Review before approving**: Always review generated code
4. **Run tests frequently**: Test after each generation
5. **Use consistent naming**: Follow naming conventions
6. **Document decisions**: Add comments to specifications
7. **Evolve regularly**: Run evolution cycle monthly

---

## Common Patterns

### Pattern 1: Multi-Entity Project
```
1. Create project
2. Add User entity
3. Add Order entity
4. Add Product entity
5. Add relationships between entities
6. Generate code
7. Add integrations (payment, email)
8. Generate code again
```

### Pattern 2: Microservices Architecture
```
1. Create user-service project
2. Create order-service project
3. Create product-service project
4. Add entities to each service
5. Generate code for each service
6. Add cross-service integrations
7. Generate API gateway configuration
```

### Pattern 3: Workspace Evolution
```
1. Create 3-5 projects
2. Add entities to each project
3. Generate code for each project
4. Run evolution cycle
5. Review and approve improvements
6. Apply improvements
7. Create new projects with improved templates
```

---

**Need more help?** → [Glossary](GLOSSARY.md) | [Onboarding](ONBOARDING.md)
