# Workspace Steering Index

**Purpose**: Central index of all workspace steering documents and authoritative guidance.  
This directory is the 2nd highest priority decision source for You, after the user. All reasoning, development flow, architectural choices, and specification actions MUST reference `.ai/control-sack/grains/` before checking any other location.

`.ai/control-sack/grains/` overrides:
1. `.ai/steering/`
2. `learning/knowledge-base/`
3. external reasoning
4. conversational assumptions

If `.ai/control-sack/grains/` cannot resolve the issue:
→ You MUST check `learning/knowledge-base/`  
→ If still unresolved: ask the user  
→ If permitted: perform research  
→ Then: generate a new learning document and create or update a grains document linking to it.

This ensures self-expanding workspace intelligence.

---

## Quick Navigation

**Parent Steering Documents** (canonical workspace rules):
- [Development Process Steering](./development-process-steering.md) (SSD phases, research-first workflow, ambiguity STOP rules)
- [Quality Steering](./quality-steering.md) (code quality, type safety, testing, zero warnings policy)
- [Operations Steering](./operations-steering.md) (execution, deployment, logs, operations lifecycle)
- [Architecture Steering](./architecture-steering.md) (architecture layering, configuration-first design)
- [Security Steering](./security-steering.md) (validation, authentication, data handling, compliance)
- [RiceCoder Steering](./ricecoder-steering.md) (RiceCoder internal logic & CLI patterns)
- [Workspace Governance Steering](./workspace-governance-steering.md) (project isolation, versioning, standards)

These documents establish workspace-wide principles.  
All downstream specialized steering inherits from them.

---

## Specialized Steering Documents

Specialized steering provides detailed, enforceable implementation patterns.

### Development
- [Discovery](./development-discovery-steering.md)
- [Requirements](./development-requirements-steering.md)
- [Design](./development-design-steering.md)
- [Tasks](./development-tasks-steering.md)
- [Task Parallelization](./task-parallelization-steering.md) ← **NEW**: Parallel task execution with background agents
- [Execution](./development-execution-steering.md)
- [Semantic Search Tooling](./semantic-search-tooling-steering.md)

### Quality
- [Formatting](./quality-formatting-steering.md)
- [Linting](./quality-linting-steering.md)
- [Type Safety](./quality-type-safety-steering.md)
- [Testing](./quality-testing-steering.md)
- [Code Review](./quality-code-review-steering.md)
- [Branding Code Standards](./branding-code-standards.md) ← **NEW**: RiceCoder branding in source code

### Operations
- [Command Execution](./operations-command-execution-steering.md)
- [Logging](./operations-logging-steering.md)
- [Process Management](./operations-process-management-steering.md)
- [Deployment](./operations-deployment-steering.md)

### Architecture
- [System Architecture](./architecture-system-steering.md)
- [Configuration](./architecture-configuration-steering.md)
- [Configuration-Driven Architecture](./configuration-driven-architecture.md)

### Security
- [Input Validation](./security-input-steering.md)
- [Authentication](./security-authentication-steering.md)
- [Data Protection](./security-data-steering.md)
- [Compliance](./security-compliance-steering.md)
- [Audit](./security-audit-steering.md)

### Architecture Patterns (Language-Agnostic)
- [Factory-Return DI Pattern](./architecture-di-factory-pattern.md) - Generic DI pattern for multi-module projects
- [Parallel Batch Migration](./development-parallel-batch-migration.md) - Pattern for migrating multiple items in parallel
- [God Object Refactoring](./architecture-god-object-refactoring.md) ← **NEW**: Systematic decomposition of large files
- [Interface Segregation (ISP)](./architecture-interface-segregation.md) ← **NEW**: Splitting oversized interfaces/traits
- [Domain Model Enrichment](./architecture-domain-model-enrichment.md) ← **NEW**: Fixing anemic domain models
- [Module Consolidation](./architecture-module-consolidation.md) ← **NEW**: When to merge/split packages
- [Global State Elimination](./architecture-global-state-elimination.md) ← **NEW**: Replacing statics with DI
- [Registry Pattern](./architecture-registry-pattern.md) ← **NEW**: Extensibility via OCP

### Migration & Translation
- [Faithful Translation Steering](./faithful-translation-steering.md) - Migrating features between projects with ADD NOT SUBTRACT principle
- [Migration, Port & Integration Steering](./migration-port-integration-steering.md) ← **NEW**: Universal playbook for language/framework migrations with phase discipline
  - [Phase 0: Context Setup](./migration-phase-0-context-checklist.md) - Establish single source of truth
  - [Phase 1: Reference System](./migration-phase-1-reference-checklist.md) - Create faithful behavioral clone
  - [Phase 2: Target Standards](./migration-phase-2-standards-checklist.md) - Declare explicit standards
  - [Phase 3: Conformance Layer](./migration-phase-3-conformance-checklist.md) - Introduce isolation boundary
  - [Phase 4: Alignment](./migration-phase-4-alignment-checklist.md) - Validate without moving code
  - [Phase 5: Slice Migration](./migration-phase-5-slice-checklist.md) - Incremental native implementation
  - [Phase 6: Decommission](./migration-phase-6-decommission-checklist.md) - Remove RS, cleanup

### Refactoring & Dependency Management
- [Refactoring & Dependency Reuse Steering](./refactoring-dependency-reuse-steering.md) ← **NEW**: Language-agnostic continuous refactoring policy
- [RiceCoder Refactoring & Dependency Reuse](./ricecoder-refactoring-dependency-reuse.md) ← **NEW**: RiceCoder-specific crates.io preference rules

### Language and Code Quality
- [Language Steering](./language-steering.md)
- [Rust Code Quality](./rust-code-quality.md)
- [Rust Module Organization](./rust-module-organization.md)
- [Rust DI Factory Pattern](./rust-di-factory-pattern.md) ← Rust-specific implementation of factory-return DI
- [TypeScript Standards](./typescript-standards.md)
- [Python Standards](./python-standards.md)
- [Go Standards](./go-standards.md)
- [Java Standards](./java-standards.md)

### Workspace Governance
- [Commit Message Steering](./commit-message-steering.md)
- [Tool Usage Preferences Steering](./tool-usage-preferences-steering.md)
- [Specification Completion Gates](./workspace-spec-completion-gates.md)
- [Steering Discovery & Creation Workflow](./steering-discovery.md)
- [Agent Execution Workflow](./agent-execution-workflow.md)
- [Learning Management & Knowledge Organization](./learning-management.md)
- [Agent Configuration Steering](./workspace-agent-configuration-steering.md)

### Governance: Enforcement Documents (Focused & Specialized)
- [SSD Workflow Law](./governance-ssd-workflow.md)
- [Steering Authority Framework](./governance-steering-framework.md)
- [Steering Discovery & Compliance Law](./governance-steering-compliance.md)
- [Automatic Steering Creation Law](./governance-steering-creation.md)
- [Template-First Generation Law](./governance-template-usage.md)
- [Task-Design-Requirements Relationship Law](./governance-task-design-req.md)
- [Code Quality & Design Enforcement Law](./governance-code-quality.md)

---

## Authority Resolution Order (NEW – required)

You must resolve answers in this priority sequence:

1. `.ai/control-sack/grains/*`  
   (absolute authority if topic exists)

2. `.ai/steering/*`  
   (strategic, global, multi-domain guidance)

3. `learning/knowledge-base/*`  
   (deep research knowledge, patterns, architecture logic)

4. ask the user if knowledge gap exists

5. optional research confirmation (user-controlled)

6. create learning doc + create steering doc  
   → steering doc holds summary  
   → learning doc holds depth  
   → steering doc links to learning doc  
   → update this index if new categories appear

No answer should be invented.  
Unknown = STOP + escalate through system.

---

## Naming & Resource Conventions

### Project-Specific Resources
Use prefixes for clarity:
- `.ai/specs/ricecoder-*`
- `.ai/specs/opencode-*`
- `ricecoder-*.md`
- `opencode-*.md`

### Generic Workspace Resources
No prefix:
- `XXX-steering.md`
- `XXX-YYY-steering.md`

### Development Workflow
Always load:
[development-process-steering.md](./development-process-steering.md)
before any SSD work:
- discovery → requirements → design → tasks → execution

---

## By Use Case Navigation

### Starting New Feature
Load (in order):
- development-process-steering
- workspace-governance-steering
- architecture-steering
- configuration-driven-architecture (if system must be configurable)

### Implementing Multi-domain or Config-driven Systems
Load:
- configuration-driven-architecture
- architecture-configuration-steering
- language-steering
- templates from learning folder

### Code Review
Load:
- quality-code-review-steering
- language-steering
- rust-code-quality OR equivalent language standard
- security-steering

### Documentation Maintenance
Load:
- ricecoder-steering
- validation-guide
- update-guide

### Operations & Deployment
Load:
- operations-steering
- observability
- security-steering

---

## Workspace Vision Integration (NEW)

This workspace operates as a self-expanding knowledge engine.

1. `.ai/control-sack/grains/` = fast answers & binding rules
2. `learning/` = research, depth, patterns, languages, templates
3. external data → becomes new learning docs
4. learning → summarized into steering
5. steering → drives future execution

Outcome:
- continuous improvement
- near-zero ambiguity
- scalable AI reasoning
- permanent traceability

---

## Knowledge Promotion Rules (NEW)

When new knowledge is discovered:

**Step 1: create learning doc**  
Example path:
learning/knowledge-base/new-topic.md

**Step 2: create steering document**
Summarize the knowledge for fast access.

**Step 3: link steering → learning**  
Ensures full context trace.

**Step 4: update this INDEX.md**
List new steering documents under correct category.

This closes the loop between discovery and authority.

---

## Key Principles Summary

1. **Configuration & SSD First**
   All architectures, systems, and workflows must follow:
- configuration-driven patterns
- SSD workflow
- requirements-first design

2. **Workspace Decision Order**
   user → steering → learning → research → create doc

3. **Zero Assumption Rule**
   Unknown information must trigger STOP, not invention.

4. **Project Isolation**
   Each project under `/projects/` operates independently.

5. **Language Idioms First**
   Use language steering + code quality documents before workspace abstraction.

6. **High Knowledge Reuse**
   Templates and knowledge base material must be applied before writing new patterns.

---

## Document Relationships
(kept unchanged except steering growth areas)

```text
Parent Steering Documents
├── Development Process Steering
│   ├── Development Discovery Steering
│   ├── Development Requirements Steering
│   ├── Development Design Steering
│   ├── Development Tasks Steering
│   └── Development Execution Steering
├── Quality Steering
│   ├── Quality Formatting Steering
│   ├── Quality Linting Steering
│   ├── Quality Type Safety Steering
│   ├── Quality Testing Steering
│   ├── Quality Code Review Steering
│   └── Branding Code Standards
├── Operations Steering
│   ├── Operations Command Execution Steering
│   ├── Operations Logging Steering
│   ├── Operations Process Management Steering
│   └── Operations Deployment Steering
├── Architecture Steering
│   ├── Architecture System Steering
│   ├── Architecture Configuration Steering
│   └── Configuration-Driven Architecture
├── Security Steering
│   ├── Security Input Steering
│   ├── Security Authentication Steering
│   ├── Security Data Steering
│   ├── Security Compliance Steering
│   └── Security Audit Steering
└── Workspace Governance Steering
    ├── Commit Message Steering
    ├── Tool Usage Preferences Steering
    ├── Specification Completion Gates
    ├── Steering Discovery & Creation Workflow
    ├── Agent Execution Workflow
    ├── Learning Management & Knowledge Organization
    ├── SSD Workflow Law
    ├── Steering Authority Framework
    ├── Steering Discovery & Compliance Law
    ├── Automatic Steering Creation Law
    ├── Template-First Generation Law
    ├── Task-Design-Requirements Relationship Law
    ├── Code Quality & Design Enforcement Law
    ├── Workspace Isolation Steering
    ├── Workspace Spec Steering
    ├── Workspace Sharing Steering
    ├── Workspace Naming Steering
    └── Workspace Quality Steering

Language Documents
├── Language Steering
├── Rust Code Quality
├── TypeScript Standards
├── Python Standards
├── Go Standards
└── Java Standards
````

---

## Document Status

All documents: active
Last updated: Jan 2026
Applies to: all projects
Authoritative order:
`user input > grains > steering > learning > user ask > research`
