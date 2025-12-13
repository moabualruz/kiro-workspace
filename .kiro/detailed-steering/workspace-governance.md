# Workspace Governance (Legacy)

**Note**: This document has been refactored. See the new structure:

- **Parent Document**: [Workspace Governance Steering](./workspace-governance-steering.md) - Generic governance guidance with conditional links
- **Specialized Documents**: Workspace isolation, spec, sharing, naming, and quality steering documents

---

# Workspace Governance (Original Content)

**Command**: Project isolation by default. Spec-driven execution. Explicit sharing only. No implicit dependencies.

## Rules

| Scenario | Action | Requirement |
|----------|--------|-------------|
| **Starting project work** | Check `.kiro/specs/<project>/`; read discovery → requirements → design → tasks; always load [specification-process](./specification-process.md) | Before any implementation |
| **Sharing code** | Document in `/shared/README.md`; explicit request only | Multiple projects need identical code |
| **Cross-project dependency** | Document in both READMEs; get approval; verify no cycles | Only when absolutely necessary |
| **New project** | Place in `/projects/<name>/`; create specs if needed; assume independence | Starting new project |
| **Modifying project** | Check project-specific specs first; verify patterns don't conflict | Before any changes |

## Naming Conventions

**Project-Specific Resources**: Use project name as prefix to maintain isolation and clarity

| Resource Type | Project-Specific | Generic/Workspace |
|---------------|------------------|-------------------|
| **Specs** | `.kiro/specs/ricecoder-*`, `.kiro/specs/opencode-*` | `.kiro/specs/workspace-*`, `.kiro/specs/steering-*` |
| **Detailed-Steering** | `ricecoder-*.md`, `opencode-*.md` | `architecture-standards.md`, `quality-standards.md` |
| **Documentation** | `projects/<name>/docs/` | Root docs (README.md, CONTRIBUTING.md) |
| **Configuration** | `projects/<name>/.kiro/` | `.kiro/config/`, `.kiro/steering/` |

## Sharing Criteria

**Create Shared For**: Multiple projects need identical code, explicit request, documented rationale
**Never Share**: Single-project code, language-specific implementations, experimental code

## Pattern Application

**Apply Workspace Patterns When**: Documented in steering, no conflicts, improves consistency
**Don't Apply When**: Project has alternative standard, conflicts with language idioms, reduces autonomy

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "new project", "project isolation", "workspace", "governance", "sharing", "cross-project", "project structure", "organization"

**Governance Enforcement**:

- Enforce project isolation by default
- Validate sharing decisions against criteria
- Ensure proper naming conventions
- Verify spec-driven development process

## Conditional Loading

**Always Load**: When starting projects, organizing workspace, setting up isolation

**Load When Needed** (trigger keywords in parentheses):

- **Specs** (plan, design, spec, requirements): [specification-process.md](./specification-process.md)
- **Architecture** (architecture, project structure): Always follow [architecture-standards.md](./architecture-standards.md). When setting up project structure, load the appropriate guide from these concrete files based on the target language: learning/best-practices/project-structures/go-gin.md, learning/best-practices/project-structures/kotlin-spring-boot.md, learning/best-practices/project-structures/python-fastapi.md, learning/best-practices/project-structures/typescript-nestjs.md, learning/best-practices/project-structures/rust/rust-axum.md, learning/best-practices/project-structures/rust/cli-project-layout.md, learning/best-practices/project-structures/rust/feature-flags.md, learning/best-practices/project-structures/rust/internal-vs-external.md, learning/best-practices/project-structures/rust/large-project-layout.md, learning/best-practices/project-structures/rust/monorepo-layout.md, learning/best-practices/project-structures/rust/small-project-layout.md, learning/best-practices/project-structures/rust/test-organization.md
- **Quality** (quality, testing, setup): Always follow [quality-standards.md](./quality-standards.md). When setting up new projects, also follow learning/checklists/new-project-setup.md
- **Onboarding** (onboarding, getting started, setup): Always follow ONBOARDING.md and CONTRIBUTING.md. When setting up documentation, use templates from these concrete files: learning/templates/documentation/api-documentation-example.md, learning/templates/documentation/api-documentation-template.md, learning/templates/documentation/faq-example.md, learning/templates/documentation/faq-template.md, learning/templates/documentation/feature-guide-example.md, learning/templates/documentation/feature-guide-template.md, learning/templates/documentation/troubleshooting-guide-example.md, learning/templates/documentation/troubleshooting-guide-template.md

## Resources

**Process**: [specification-process](./specification-process.md) | [architecture-standards](./architecture-standards.md) | [templates-boilerplates](./templates-boilerplates.md)

**Workspace**: QUICKSTART.md | ONBOARDING.md | CONTRIBUTING.md | GOVERNANCE.md

**Templates**: Use boilerplates from these concrete README.md files for code scaffolding: learning/boilerplates/python-fastapi-enterprise/README.md, learning/boilerplates/typescript-nestjs-enterprise/README.md, learning/boilerplates/java-spring-boot-enterprise/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/MIGRATION.md, learning/boilerplates/kotlin-spring-boot-enterprise/CUSTOMIZATION.md, learning/boilerplates/kotlin-spring-boot-enterprise/modules/real-time/REAL-TIME-COMMUNICATION.md, learning/boilerplates/kotlin-spring-boot-enterprise/WEB3-EXAMPLES.md, learning/boilerplates/kotlin-spring-boot-enterprise/FEATURE-FLAGS.md, learning/boilerplates/flutter-melos-monorepo/WEB3-INTEGRATION.md, learning/boilerplates/flutter-melos-monorepo/REAL-TIME-INTEGRATION.md, learning/boilerplates/flutter-melos-monorepo/README.md, learning/boilerplates/sveltekit-typescript/README.md, learning/boilerplates/typescript-nestjs/README.md, learning/boilerplates/rust-workspace/README.md, learning/boilerplates/rust-simple-cli/README.md, learning/boilerplates/rust-plugin-system/README.md, learning/boilerplates/rust-library/README.md, learning/boilerplates/rust-gpui/README.md, learning/boilerplates/rust-gpui/ARCHITECTURE.md, learning/boilerplates/rust-ecs-application/README.md, learning/boilerplates/rust-event-driven/README.md, learning/boilerplates/rust-complex-cli/README.md, learning/boilerplates/rust-cli-with-config/README.md, learning/boilerplates/rust-axum/README.md, learning/boilerplates/rust-async-cli/README.md, learning/boilerplates/rust-actix/README.md, learning/boilerplates/python-django/README.md, learning/boilerplates/python-flask/README.md, learning/boilerplates/python-fastapi/README.md, learning/boilerplates/kotlin-spring-boot/README.md, learning/boilerplates/php-symfony/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/modules/tenant-management/EXAMPLES.md, learning/boilerplates/kotlin-spring-boot-enterprise/modules/tenant-management/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/modules/real-time/EXAMPLES.md, learning/boilerplates/kotlin-spring-boot-enterprise/modules/real-time/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/WEB3-INTEGRATION.md, learning/boilerplates/kotlin-spring-boot-enterprise/WEB3-AUTH.md, learning/boilerplates/kotlin-spring-boot-enterprise/FRAMEWORK.md, learning/boilerplates/kotlin-ktor/README.md, learning/boilerplates/java-quarkus/README.md, learning/boilerplates/java-spring-boot/README.md, learning/boilerplates/java-micronaut/README.md, learning/boilerplates/go-gin/README.md, learning/boilerplates/go-fiber/README.md, learning/boilerplates/go-echo/README.md, learning/boilerplates/flutter-melos-monorepo/packages/core/web3/README.md, learning/boilerplates/flutter-melos-monorepo/packages/core/web3/IMPLEMENTATION_SUMMARY.md, learning/boilerplates/flutter-melos-monorepo/packages/core/real_time/README.md, learning/boilerplates/flutter-melos-monorepo/QUICKSTART.md, learning/boilerplates/flutter-melos-monorepo/ARCHITECTURE.md, learning/boilerplates/flutter-melos-monorepo/CONTRIBUTING.md, learning/boilerplates/flutter-dart/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/WEB3-SECURITY.md, learning/boilerplates/flutter-melos-monorepo/CHANGELOG.md. Use documentation templates from these concrete files: learning/templates/documentation/api-documentation-example.md, learning/templates/documentation/api-documentation-template.md, learning/templates/documentation/faq-example.md, learning/templates/documentation/faq-template.md, learning/templates/documentation/feature-guide-example.md, learning/templates/documentation/feature-guide-template.md, learning/templates/documentation/troubleshooting-guide-example.md, learning/templates/documentation/troubleshooting-guide-template.md. Always follow learning/checklists/new-project-setup.md for new project setup.
