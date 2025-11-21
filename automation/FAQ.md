# AutoHelper Frequently Asked Questions (FAQ)

This document contains frequently asked questions about the Workspace Automation Workflows system (AutoHelper).

## Table of Contents

1. [Getting Started](#getting-started)
2. [Project Management](#project-management)
3. [Code Generation](#code-generation)
4. [Governance and Compliance](#governance-and-compliance)
5. [Workflow and Approvals](#workflow-and-approvals)
6. [Troubleshooting](#troubleshooting)
7. [Advanced Topics](#advanced-topics)
8. [Performance and Scalability](#performance-and-scalability)

---

## Getting Started

### Q: What is AutoHelper?

**A:** AutoHelper is a workspace automation tool that transforms multi-project workspaces into systematic, consistent, and continuously improving development environments. It provides:

- Metadata-driven code generation
- Deterministic project scaffolding
- Governance and compliance enforcement
- Multi-stage development workflows
- Workspace learning and evolution

### Q: How do I install AutoHelper?

**A:** Build from source:

```bash
cd automation
cargo build --release
```

The binary will be at `target/release/wst` (or `wst.exe` on Windows).

Install globally:

```bash
cargo install --path .
```

### Q: How do I initialize a workspace?

**A:** Run the initialization command:

```bash
wst workspace init
```

This creates:

- `.kiro/` directory for configuration
- `.kiro/specs/` for feature specifications
- `.kiro/steering/` for AI guidance
- Workspace metadata file

### Q: What are the system requirements?

**A:**

- **Rust**: 1.70+ (for building from source)
- **Memory**: 2GB minimum
- **Disk**: 1GB minimum
- **OS**: Windows, Linux, or macOS
- **Tools**: Git, technology-specific tools (npm, cargo, etc.)

### Q: How do I get help?

**A:**

1. Check this FAQ
2. Review `TROUBLESHOOTING.md` for common issues
3. Check `ARCHITECTURE.md` for system design
4. Review `EXAMPLES.md` for usage examples
5. Contact workspace administrator

---

## Project Management

### Q: How do I create a new project?

**A:** Use the project creation command:

```bash
wst project create
```

You'll be prompted for:

- Project name (kebab-case)
- Architecture type (microservices, monolith, serverless)
- Technology stack (TypeScript, Rust, Python, etc.)
- Framework (NestJS, Axum, FastAPI, etc.)
- Database (PostgreSQL, MongoDB, etc.)
- Compliance requirements

### Q: How do I add entities to a project?

**A:** Use the entity addition command:

```bash
wst entity add --project my-project --name User
```

This automatically generates:

- CRUD endpoints
- GraphQL operations
- Database migrations
- Tests

### Q: How do I list all projects?

**A:** Use the project listing command:

```bash
wst project list
```

This shows all projects with their status and metadata.

### Q: How do I view project metadata?

**A:** Use the metadata viewing command:

```bash
wst project show --name my-project
```

This displays:

- Project configuration
- Entities and relationships
- APIs and integrations
- Compliance requirements

### Q: How do I archive a project?

**A:** Use the project archival command:

```bash
wst project archive --name my-project
```

Archived projects:

- Are frozen (no modifications allowed)
- Remain in workspace for reference
- Don't participate in workspace learning
- Can be restored if needed

### Q: Can I group related projects?

**A:** Yes, group projects in subfolders:

```
projects/
├── product-1/
│   ├── mobile-app/
│   ├── web-app/
│   └── backend-service/
```

Grouped projects can share:

- Schemas and data models
- APIs and integrations
- Compliance requirements
- Governance rules

---

## Code Generation

### Q: How do I generate code?

**A:** Use the generation command:

```bash
wst generate --template domain/entity --language TypeScript --name User
```

Options:

- `--template`: Template category/name
- `--language`: Target language
- `--name`: Name for generated code
- `--output`: Output file path
- `--print`: Print to console instead of file

### Q: What templates are available?

**A:** Available templates include:

- **Domain**: Entity, Value Object, Aggregate
- **API**: REST Controller, GraphQL Resolver
- **Database**: Migration, Repository, Query
- **Testing**: Unit Test, Integration Test, E2E Test
- **Configuration**: CI/CD, Docker, Kubernetes

List available templates:

```bash
wst template list
```

### Q: Can I create custom templates?

**A:** Yes, create templates in `templates/` directory:

```
templates/
├── domain/
│   └── entity.template.ts
└── api/
    └── controller.template.ts
```

Use placeholders:

- `{{Name}}`: Original name (e.g., "User")
- `{{name}}`: Lowercase (e.g., "user")
- `{{NAME}}`: Uppercase (e.g., "USER")
- `{{name-kebab}}`: Kebab case (e.g., "user-entity")
- `{{name_snake}}`: Snake case (e.g., "user_entity")

### Q: How do I validate generated code?

**A:** Use the validation command:

```bash
wst validate-schemas
```

This checks:

- Syntax errors
- Schema compliance
- Type correctness
- Governance rules

### Q: What if generation fails?

**A:** Check the error message:

```bash
wst generate --verbose
```

Common causes:

- Template not found (verify template path)
- Validation failed (check validation errors)
- Permission denied (check file permissions)
- Metadata invalid (run `wst workspace health`)

See `TROUBLESHOOTING.md` for detailed solutions.

### Q: Can I regenerate code?

**A:** Yes, regenerate code:

```bash
wst generate --force
```

This:

- Overwrites existing files
- Updates metadata
- Creates snapshot before regeneration
- Allows rollback if needed

---

## Governance and Compliance

### Q: How do I define workspace rules?

**A:** Define rules in `.kiro/steering/` directory:

```
.kiro/steering/
├── architecture.md
├── security.md
├── compliance.md
└── standards.md
```

Rules are automatically loaded and applied to all projects.

### Q: How do I enforce compliance?

**A:** Define compliance requirements in project metadata:

```yaml
project:
  compliance:
    - hipaa
    - pci-dss
    - sox
```

Then validate compliance:

```bash
wst validate-schemas --check-compliance
```

### Q: How do I manage access control?

**A:** Define roles and permissions:

```yaml
workspace:
  roles:
    - administrator
    - architect
    - developer
    - reviewer
  
  permissions:
    administrator: [all]
    architect: [design, approve]
    developer: [create, modify]
    reviewer: [review, approve]
```

### Q: How do I prevent cross-project contamination?

**A:** AutoHelper enforces isolation by default:

- Projects are independent unless explicitly grouped
- Shared resources require explicit instruction
- Learning excludes proprietary projects
- IP boundaries are enforced

### Q: How do I handle sensitive projects?

**A:** Mark projects as private:

```bash
wst project configure --name my-project --private
```

Private projects:

- Are excluded from workspace learning
- Have restricted access
- Are encrypted in metadata
- Don't participate in pattern analysis

---

## Workflow and Approvals

### Q: What is the multi-stage workflow?

**A:** The workflow has 7 phases:

1. **Request**: Developer describes intent
2. **Analysis**: AI analyzes intent
3. **Clarification**: Automation asks questions
4. **Refinement**: AI refines understanding
5. **Generation**: Automation generates code
6. **Validation**: AI validates output
7. **Business Logic**: AI assists with implementation

### Q: How do I request approval?

**A:** Use the approval request command:

```bash
wst workflow request-approval --role architect
```

This:

- Notifies appropriate approver
- Tracks approval status
- Creates audit trail
- Blocks execution until approved

### Q: How long does approval take?

**A:** Approval time depends on:

- Complexity of changes
- Approver availability
- Approval requirements
- Escalation needs

Typical approval time: 1-24 hours

### Q: Can I bypass approval?

**A:** No, approval is mandatory for:

- Workspace rule changes
- Compliance violations
- Security changes
- Architecture changes

Developers can request exceptions, but they require additional approval.

### Q: How do I check approval status?

**A:** Use the status command:

```bash
wst workflow status
```

This shows:

- Current phase
- Pending approvals
- Approval history
- Next steps

---

## Troubleshooting

### Q: Why did my project creation fail?

**A:** Common causes:

1. **Invalid project name**: Use kebab-case (lowercase, hyphens only)
2. **Insufficient permissions**: Check write permissions on workspace
3. **Workspace not initialized**: Run `wst workspace init`
4. **Disk space exhausted**: Free up disk space

See `TROUBLESHOOTING.md` for detailed solutions.

### Q: Why did code generation fail?

**A:** Common causes:

1. **Template not found**: Verify template path
2. **Validation failed**: Check validation errors
3. **Permission denied**: Check file permissions
4. **Metadata invalid**: Run `wst workspace health`

Use verbose output for more details:

```bash
wst generate --verbose
```

### Q: How do I rollback changes?

**A:** Use the rollback command:

```bash
# List available snapshots
wst snapshot list

# Rollback to specific snapshot
wst rollback --snapshot <snapshot-id>
```

Snapshots are created:

- Before generation
- Before approval
- Before major operations
- On demand

### Q: How do I recover from errors?

**A:** Follow these steps:

1. **Identify error**: Check error code and message
2. **Review logs**: Check `logs/` directory
3. **Follow resolution**: See `TROUBLESHOOTING.md`
4. **Verify fix**: Run validation
5. **Document issue**: For future reference

### Q: How do I check workspace health?

**A:** Use the health check command:

```bash
wst workspace health
```

This checks:

- Metadata consistency
- File structure integrity
- Governance compliance
- Resource availability

### Q: How do I clean up old files?

**A:** Clean up logs and temporary files:

```bash
# Remove old logs
rm -rf logs/*.log

# Clean build artifacts
cargo clean

# Remove temporary files
find . -name "*.tmp" -delete
```

---

## Advanced Topics

### Q: How do I create custom generators?

**A:** Implement the generator interface:

```rust
pub trait Generator {
    fn generate(&self, input: &GeneratorInput) -> Result<GeneratorOutput>;
}
```

Then register with the system:

```bash
wst generator register --name my-generator --path ./my-generator
```

### Q: How do I extend the system?

**A:** Create extensions for:

- **Generators**: Custom code generation
- **Validators**: Custom validation rules
- **Transformers**: Custom code transformations
- **Analyzers**: Custom code analysis

See `ARCHITECTURE.md` for extension points.

### Q: How do I integrate with external tools?

**A:** Use the MCP (Model Context Protocol) interface:

```bash
wst mcp --port 3000
```

Then connect external tools to the MCP server.

### Q: How do I create a custom boilerplate?

**A:** Create boilerplate in `boilerplates/` directory:

```
boilerplates/
└── my-framework/
    ├── src/
    ├── tests/
    ├── package.json
    └── README.md
```

Register boilerplate:

```bash
wst boilerplate register --name my-framework --path ./boilerplates/my-framework
```

### Q: How do I migrate legacy projects?

**A:** Use the migration command:

```bash
wst project migrate --source /path/to/legacy --target my-project
```

This:

- Analyzes legacy codebase
- Extracts domain models
- Generates new project
- Maps old code to new structure

### Q: How do I enable workspace learning?

**A:** Enable learning in workspace configuration:

```yaml
workspace:
  learning:
    enabled: true
    includes_proprietary: false
    includes_private: false
```

Learning:

- Analyzes all projects
- Extracts patterns
- Proposes improvements
- Requires approval before applying

---

## Performance and Scalability

### Q: How many projects can I have?

**A:** AutoHelper supports:

- Up to 100 projects simultaneously
- Up to 50 templates and boilerplates
- Up to 10,000 entities across all projects
- Up to 20 related projects in a product suite

### Q: How long does generation take?

**A:** Generation time depends on:

- Project complexity (number of entities)
- Template complexity
- Validation requirements
- System performance

Typical times:

- Simple entity: < 1 second
- Complex entity: 1-5 seconds
- Full project: 10-30 seconds

### Q: How much disk space do I need?

**A:** Disk space requirements:

- Workspace root: 1GB minimum
- Per project: 100MB - 1GB
- Metadata: 10MB - 100MB
- Logs: 100MB - 1GB
- Backups: 1GB - 10GB

### Q: How do I optimize performance?

**A:** Performance optimization tips:

1. **Clean up logs**: Remove old log files
2. **Archive projects**: Archive completed projects
3. **Update Rust**: Keep Rust updated
4. **Use SSD**: Use solid-state drive for workspace
5. **Monitor resources**: Check disk space and memory

### Q: Can I run multiple operations concurrently?

**A:** Yes, AutoHelper supports:

- Up to 5 concurrent generation operations
- Parallel project discovery
- Concurrent validation
- Parallel test execution

Use:

```bash
wst generate --parallel
wst test --parallel
wst lint --parallel
```

---

## Additional Resources

- **Documentation**: See `automation/` directory
- **Examples**: Check `automation/EXAMPLES.md`
- **Architecture**: Review `automation/ARCHITECTURE.md`
- **Build Guide**: See `automation/BUILD.md`
- **Troubleshooting**: Check `automation/TROUBLESHOOTING.md`

---

## Feedback

Have a question not answered here?

1. Check the troubleshooting guide
2. Review the architecture documentation
3. Check the examples
4. Contact workspace administrator

Last updated: 2024-11-17
