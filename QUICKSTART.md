# Quick-Start Guide: Create Your First Project

Get up and running with AutoHelper in 5-10 minutes. This guide walks you through creating your first project and generating code.

---

## Prerequisites

Before you start, make sure you have:

- **Rust toolchain** installed (for building AutoHelper)
- **Git** installed (for version control)
- **A text editor** (VS Code recommended with Kiro extension)
- **Basic command-line knowledge** (running commands in terminal)

---

## Step 1: Verify AutoHelper Installation

Check that AutoHelper is installed and working:

```bash
# Check AutoHelper version
wst --version

# If not found, build from source
cd automation
cargo build --release
```

Expected output:
```
wst 0.1.0
```

---

## Step 2: Create Your First Project

Create a new project with AutoHelper:

```bash
# Create a new project
wst project create

# Follow the interactive prompts:
# ? Project name: my-api
# ? Architecture type: microservices
# ? Technology stack: rust
# ? Framework: axum
# ? Database: postgresql
# ? Workspace type: personal
# ? Compliance requirements: none
# ? Business documents: (skip for now)
```

Expected output:
```
✓ Project created: my-api
✓ Metadata initialized
✓ Specifications generated
✓ Ready for review

Next steps:
1. Review specifications: wst spec review my-api
2. Add entities: wst entity add my-api
3. Generate code: wst generate my-api
```

---

## Step 3: Review Project Specifications

Review the automatically generated specifications:

```bash
# Review project specifications
wst spec review my-api
```

This opens the specification files:
- `requirements.md` - Feature requirements
- `design.md` - Technical design
- `tasks.md` - Implementation tasks

**What to do**: Read through the specifications and make sure they match your intent. You can edit them if needed.

---

## Step 4: Add Your First Entity

Add a domain object (entity) to your project:

```bash
# Add an entity
wst entity add my-api

# Follow the interactive prompts:
# ? Entity name: User
# ? Fields: (interactive builder)
#   - name: string (required)
#   - email: string (required, unique)
#   - created_at: timestamp (auto)
# ? Relationships: (skip for now)
# ? Validation rules: (skip for now)
```

Expected output:
```
✓ Entity defined: User
✓ CRUD endpoints generated
✓ GraphQL operations generated
✓ Database migration generated
✓ Tests generated

Review changes:
$ wst diff my-api
```

---

## Step 5: Review Generated Code

See what was generated:

```bash
# View the differences
wst diff my-api

# This shows:
# - New CRUD endpoints (GET, POST, PUT, DELETE)
# - GraphQL queries and mutations
# - Database migration
# - Unit tests
# - Type definitions
```

---

## Step 6: Generate Code

Generate the code and apply it to your project:

```bash
# Generate code
wst generate my-api

# Follow the prompts:
# ⚠ Approval required for:
#   - New entity: User
#   - New API endpoints: 5
#   - Database migration: create_users_table
#
# Approve? (yes/no/review) yes
```

Expected output:
```
✓ Generation approved
✓ Code generated
✓ Metadata updated
✓ Audit trail created

Your project is ready!
Next steps:
1. Review generated code: cd projects/my-api
2. Run tests: wst test my-api
3. Start development: wst dev my-api
```

---

## Step 7: Verify Your Project

Check that everything was generated correctly:

```bash
# List project files
ls -la projects/my-api/

# Run tests
wst test my-api

# Expected output:
# ✓ All tests passed
# ✓ 15 tests, 0 failures
```

---

## What's Next?

Congratulations! You've created your first project with AutoHelper. Here's what you can do next:

### Add More Entities
```bash
wst entity add my-api
# Add Order, Product, or other domain objects
```

### Add Integrations
```bash
wst integration add my-api
# Connect to external services (payment, email, etc.)
```

### Generate CI/CD Configuration
```bash
wst generate-ci my-api
# Automatically generate GitHub Actions, GitLab CI, etc.
```

### Learn More Workflows
See **WORKFLOWS.md** for detailed instructions on:
- Creating multiple projects
- Migrating legacy projects
- Enforcing consistency across projects
- Evolving your workspace

### Explore the Full Documentation
- **Onboarding**: `ONBOARDING.md` - Overview and key concepts
- **Workflows**: `WORKFLOWS.md` - Detailed workflow instructions
- **Glossary**: `GLOSSARY.md` - Key concept definitions
- **Full Specs**: `.kiro/specs/workspace-automation-workflows/` - Complete specifications

---

## Common Issues

### Issue: `wst: command not found`
**Solution**: Build AutoHelper from source:
```bash
cd automation
cargo build --release
export PATH="$PATH:$(pwd)/target/release"
```

### Issue: Project creation fails with "Metadata error"
**Solution**: Ensure the workspace is properly initialized:
```bash
wst workspace init
```

### Issue: Code generation produces errors
**Solution**: Review the validation errors:
```bash
wst validate my-api
# Fix any issues and try again
```

---

## Tips for Success

1. **Start simple**: Create a basic project first, then add complexity
2. **Review specifications**: Always review generated specs before proceeding
3. **Approve changes**: Always review and approve generated code
4. **Test early**: Run tests after each generation step
5. **Use examples**: Reference existing projects for patterns
6. **Ask for help**: Check WORKFLOWS.md and GLOSSARY.md for more information

---

**Ready to dive deeper?** → [Workflow Documentation](WORKFLOWS.md)
