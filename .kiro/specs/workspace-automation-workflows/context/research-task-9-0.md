# Research Summary: Task 9.0 - Steering Rule Patterns and Conditional Inclusion Strategies

## Design Sections Reviewed

### Design Section 31: Workspace Rules Enforcement

- **Rule Structure**: Rules define conditions and actions for workspace behavior
- **Rule Precedence**: Project-specific > Product-level > Workspace-level > Language/framework defaults
- **Rule Enforcement**: Rules are enforced at generation time, validation time, and approval time
- **Rule Versioning**: Rules are versioned and tracked for reproducibility
- **Key Insight**: Steering rules must be applied consistently across projects without connecting unrelated projects

### Design Section 35: Workspace Security Hardening

- **Security Boundaries**: Steering rules must enforce allowed operations (read, generate, validate, update, audit)
- **Threat Mitigation**: Steering rules prevent unauthorized code generation, unintended modification, cross-project contamination
- **Enforcement Mechanisms**: Access control, capability restrictions, audit logging, validation, sandboxing
- **Key Insight**: Steering rules are a security mechanism that must be enforced consistently

### Design Section 9: Governance Model Lifecycle

- **Rule Definition**: Define rule, document rationale, set enforcement level
- **Rule Validation**: Check for conflicts, validate syntax, test with existing projects
- **Rule Deployment**: Announce rule, set grace period, enable enforcement
- **Rule Monitoring**: Track violations, monitor impact, collect feedback
- **Rule Evolution**: Refine based on feedback, update documentation, version rule
- **Rule Deprecation**: Announce deprecation, set sunset date, migrate to new rule
- **Key Insight**: Steering rules have a complete lifecycle and must support evolution and deprecation

## Requirements Reviewed

### Requirement 14: Steering Rules and Workspace Guidance

**User Story**: As a workspace administrator, I want to define rules that guide AI behavior and enforce conventions.

**Acceptance Criteria**:

1. THE Workspace_System SHALL store Steering Rules in workspace configuration
2. THE Workspace_System SHALL include Steering Rules by default
3. THE Workspace_System SHALL support conditional inclusion of Steering Rules
4. THE Workspace_System SHALL apply Steering Rules project-by-project without connecting unrelated Projects
5. THE Workspace_System SHALL version and track Steering Rules

**Key Constraints**:

- Steering rules must be stored in workspace configuration (`.kiro/steering/`)
- Steering rules must be included by default
- Steering rules must support conditional inclusion (file matching patterns)
- Steering rules must apply per-project without cross-project contamination
- Steering rules must be versioned and tracked

### Requirement 31: Global Workspace Rules

**User Story**: As a workspace administrator, I want to enforce that no defaults are assumed.

**Acceptance Criteria**:

1. THE Workspace_System SHALL NOT make implicit assumptions
2. WHEN ambiguity exists, THE AI_Component SHALL ask the Developer for clarification
3. THE Workspace_System SHALL NOT apply defaults without Developer confirmation
4. THE Metadata_Store SHALL document all assumptions
5. THE Governance_Engine SHALL enforce rules consistently across all Projects

**Key Constraints**:

- No implicit assumptions in steering rules
- Steering rules must clarify ambiguities
- Steering rules must not apply defaults without confirmation
- Steering rules must document assumptions
- Steering rules must be enforced consistently

### Requirement 71: Workspace Rules Enforcement

**User Story**: As a workspace administrator, I want workspace rules consistently enforced.

**Acceptance Criteria**:

1. THE Governance_Engine SHALL enforce rules universally
2. THE Governance_Engine SHALL detect rule violations
3. THE Governance_Engine SHALL report rule violations
4. WHEN rule violations occur, THE Governance_Engine SHALL block execution
5. THE Workspace_System SHALL version and track rules

**Key Constraints**:

- Steering rules must be enforced universally
- Steering rules must detect violations
- Steering rules must report violations
- Steering rules must block execution on violation
- Steering rules must be versioned and tracked

### Requirement 70: Research-First Implementation

**User Story**: As a development team, I want implementations based on current best practices.

**Acceptance Criteria**:

1. THE Developer SHALL research best practices before implementation
2. THE Workspace_System SHALL document research findings
3. THE AI_Component SHALL use research to inform design decisions
4. THE Workspace_System SHALL update research regularly
5. THE Workspace_System SHALL include multiple sources in research

## Best Practices Researched

### 1. Steering Rules vs Governance Rules

**Finding**: Steering rules and governance rules serve different purposes and require different architectures.

**Steering Rules**:

- Guide AI behavior and conventions
- Provide context and best practices
- Suggest improvements and patterns
- Are advisory and informational
- Can be overridden by developers
- Are applied to AI components

**Governance Rules**:

- Enforce workspace integrity and compliance
- Prevent side effects and violations
- Block unauthorized operations
- Are mandatory and enforced
- Cannot be overridden without approval
- Are applied to automation components

**Sources**:

- Policy as Code (HashiCorp)
- Configuration Management (Ansible, Terraform)
- AI Prompt Engineering (OpenAI, Anthropic)
- Steering Files (Kiro IDE)
- Linting and Style Guides (ESLint, Prettier)

**Application**: Implement steering rules as:

- Markdown files in `.kiro/steering/`
- Loaded at runtime and provided to AI components
- Applied per-project without cross-project contamination
- Versioned and tracked for reproducibility
- Separate from governance rules (which are enforced by automation)

### 2. Conditional Inclusion Strategies

**Finding**: Conditional inclusion allows steering rules to be applied selectively based on file patterns, project types, and contexts.

**Strategies**:

1. **Always Included** (default): Rule is included for all projects
2. **File Matching**: Rule is included only for files matching patterns (e.g., `*.ts`, `src/**/*.js`)
3. **Project Type Matching**: Rule is included based on project type (e.g., `language: typescript`, `framework: nestjs`)
4. **Context Matching**: Rule is included based on context (e.g., `phase: generation`, `operation: create_entity`)
5. **Manual Inclusion**: Rule is included only when explicitly referenced via `#` in chat

**Sources**:

- Glob patterns (npm, webpack)
- File matching (ESLint, Prettier)
- Conditional configuration (Ansible, Terraform)
- Feature flags (LaunchDarkly, Unleash)
- Context-based routing (Express middleware)

**Application**: Implement conditional inclusion with:

- Front-matter metadata in steering files (YAML)
- Glob patterns for file matching
- Project type and language matching
- Context-based matching (phase, operation)
- Manual inclusion via context keys

### 3. Steering Rule Loading and Caching

**Finding**: Steering rules must be loaded efficiently and cached to avoid repeated file I/O.

**Strategies**:

1. **Lazy Loading**: Load rules only when needed
2. **Eager Loading**: Load all rules at startup
3. **Selective Loading**: Load rules based on context
4. **Caching**: Cache loaded rules in memory
5. **Invalidation**: Invalidate cache when rules change
6. **Versioning**: Track rule versions for cache invalidation

**Sources**:

- File system caching (OS level)
- In-memory caching (Redis, Memcached)
- Cache invalidation strategies (TTL, event-based)
- Lazy loading patterns (Python, JavaScript)
- Module loading (Node.js, Python)

**Application**: Implement loading and caching with:

- Lazy loading on first access
- In-memory cache with TTL
- File system watcher for invalidation
- Version tracking for cache keys
- Efficient file I/O with batching

### 4. Steering Rule Application Patterns

**Finding**: Steering rules must be applied at the right time in the workflow and in the right order.

**Application Points**:

1. **Analysis Phase**: Provide context for intent analysis
2. **Clarification Phase**: Guide clarification questions
3. **Refinement Phase**: Inform domain model refinement
4. **Generation Phase**: Guide code generation
5. **Validation Phase**: Inform validation rules
6. **Business Logic Phase**: Guide business logic implementation

**Application Order**:

1. Load workspace-level steering rules
2. Load project-level steering rules (if exists)
3. Load language/framework-specific rules
4. Load operation-specific rules
5. Merge rules (project overrides workspace, specific overrides general)
6. Apply rules to AI component context

**Sources**:

- Middleware patterns (Express, Django)
- Aspect-oriented programming (AOP)
- Decorator patterns (Python, Java)
- Hook systems (WordPress, Git)
- Event-driven architecture

**Application**: Implement application with:

- Clear application points in workflow
- Ordered loading (workspace → project → language → operation)
- Rule merging with precedence
- Context injection into AI components
- Audit logging of applied rules

### 5. Steering Rule Schema and Format

**Finding**: Steering rules must have a clear schema that supports metadata, conditions, and content.

**Schema Components**:

1. **Metadata**: Title, description, version, author, created date
2. **Inclusion Rules**: When to include this rule (always, file matching, project type, context)
3. **Content**: The actual guidance text (Markdown)
4. **References**: Links to related files, documentation, examples
5. **Deprecation**: Deprecation status, migration path

**Format**:

- Markdown files with YAML front-matter
- Front-matter defines metadata and inclusion rules
- Content is Markdown guidance text
- File references via `#[[file:<path>]]` syntax

**Sources**:

- Jekyll front-matter (static site generators)
- Hugo front-matter (static site generators)
- Markdown metadata (Pandoc)
- YAML configuration (Ansible, Kubernetes)
- Steering files (Kiro IDE)

**Application**: Implement schema with:

- YAML front-matter for metadata
- Glob patterns for file matching
- Project type and language matching
- Context-based matching
- File references for documentation

### 6. Per-Project Steering Rules

**Finding**: Steering rules must be applied per-project without connecting unrelated projects.

**Strategies**:

1. **Workspace-Level Rules**: Apply to all projects
2. **Project-Level Rules**: Override workspace rules for specific project
3. **Product-Level Rules**: Apply to grouped projects (when explicitly instructed)
4. **Language/Framework Rules**: Apply based on technology stack
5. **Operation-Specific Rules**: Apply based on operation (create_entity, generate_code, etc.)

**Isolation Mechanisms**:

- Project-specific rules stored in `.kiro/specs/<project-name>/context/`
- Workspace rules stored in `.kiro/steering/`
- No cross-project rule sharing unless explicitly instructed
- Rules applied per-project context
- No implicit dependencies between projects

**Sources**:

- Project isolation patterns (monorepo tools)
- Workspace configuration (Yarn, Lerna)
- Per-project configuration (ESLint, Prettier)
- Context-based routing (Express middleware)
- Namespace isolation (Kubernetes)

**Application**: Implement per-project application with:

- Separate rule loading per project
- Project context injection
- No cross-project rule sharing
- Explicit sharing only when instructed
- Audit logging of applied rules per project

### 7. Steering Rule Versioning and Evolution

**Finding**: Steering rules must be versioned and support evolution without breaking existing projects.

**Versioning Strategy**:

1. **Semantic Versioning**: major.minor.patch
2. **Backward Compatibility**: Track compatibility across versions
3. **Deprecation Path**: Announce deprecation, set sunset date
4. **Migration Guide**: Provide migration path to new rule
5. **Grace Period**: Allow time for projects to migrate

**Evolution Process**:

1. Create new rule version
2. Mark old version as deprecated
3. Announce deprecation with timeline
4. Provide migration guide
5. Set grace period (e.g., 3 months)
6. Enforce new rule after grace period
7. Archive old rule

**Sources**:

- Semantic versioning (SemVer)
- API versioning strategies
- Deprecation policies (Python, Node.js)
- Feature flags and toggles
- Configuration management

**Application**: Implement versioning with:

- Semantic versioning for rules
- Backward compatibility tracking
- Deprecation notices in rules
- Migration guides in documentation
- Grace periods for enforcement

### 8. Steering Rule Documentation and Discovery

**Finding**: Steering rules must be well-documented and discoverable by developers.

**Documentation Elements**:

1. **Rule Title**: Clear, descriptive title
2. **Rule Description**: What does this rule do?
3. **Rule Rationale**: Why does this rule exist?
4. **Rule Scope**: Which projects/operations does it apply to?
5. **Rule Examples**: How does it work in practice?
6. **Rule References**: Links to related documentation
7. **Rule Deprecation**: When will it be removed?

**Discovery Mechanisms**:

1. **Rule Registry**: Central list of all rules
2. **Rule Search**: Search rules by keyword
3. **Rule Categorization**: Organize rules by category
4. **Rule Tagging**: Tag rules for easy discovery
5. **Rule Recommendations**: Suggest relevant rules based on context

**Sources**:

- Technical documentation best practices
- API documentation (OpenAPI, GraphQL)
- Policy documentation (AWS, Azure)
- Help systems (IDE, CLI)
- Search and discovery (Elasticsearch)

**Application**: Implement documentation with:

- Clear rule titles and descriptions
- Rule rationale and examples
- Rule registry with search
- Rule categorization and tagging
- Rule recommendations based on context

### 9. Steering Rule Conflict Resolution

**Finding**: Steering rules may conflict and require resolution strategies.

**Conflict Types**:

1. **Overlapping**: Multiple rules apply to same context
2. **Contradictory**: Rules suggest conflicting approaches
3. **Precedence**: Rules have different priorities

**Resolution Strategies**:

1. **Precedence-Based**: Higher priority rule wins
2. **Merge-Based**: Combine compatible rules
3. **Manual Resolution**: Present to developer, require decision
4. **Conflict Avoidance**: Detect conflicts at definition time

**Precedence Order**:

1. Project-specific rules (highest priority)
2. Product-level rules (grouped projects)
3. Language/framework-specific rules
4. Workspace-level rules
5. Default rules (lowest priority)

**Sources**:

- CSS cascade and specificity (W3C)
- Kubernetes admission controller ordering
- Firewall rule precedence
- Policy evaluation order (AWS IAM)
- Conflict resolution strategies (Git, Operational Transformation)

**Application**: Implement conflict resolution with:

- Clear precedence hierarchy
- Conflict detection at load time
- Merge strategies for compatible rules
- Manual resolution for incompatible rules
- Audit logging of conflicts and resolutions

### 10. Steering Rule Performance and Scalability

**Finding**: Steering rules must be loaded and applied efficiently without impacting performance.

**Performance Considerations**:

1. **Load Time**: Rules should load quickly (< 100ms)
2. **Application Time**: Rules should apply quickly (< 50ms)
3. **Memory Usage**: Rules should use minimal memory
4. **Caching**: Rules should be cached to avoid repeated loading
5. **Lazy Loading**: Rules should be loaded only when needed

**Scalability Considerations**:

1. **Number of Rules**: Support 100+ rules
2. **Rule Size**: Support large rules (> 10KB)
3. **Project Count**: Support 100+ projects
4. **Concurrent Access**: Support concurrent rule loading
5. **File System**: Efficient file I/O with batching

**Sources**:

- Performance optimization (web development)
- Caching strategies (Redis, Memcached)
- Lazy loading patterns (JavaScript, Python)
- File system optimization (OS level)
- Parallel processing (async/await, threading)

**Application**: Implement performance with:

- Efficient file I/O with batching
- In-memory caching with TTL
- Lazy loading on first access
- Parallel rule loading
- Performance monitoring and optimization

## Recommended Approach

### 1. Steering Rule Schema

```yaml
---
# Front-matter metadata
title: "Rule Title"
description: "Rule description"
version: "1.0.0"
author: "workspace-admin"
created: "2024-01-01"
updated: "2024-01-01"

# Inclusion rules (optional)
inclusion: "always|fileMatch|manual"  # Default: always
fileMatchPattern: "*.ts"  # For fileMatch inclusion
projectType: "typescript|nestjs"  # Optional project type matching
phase: "analysis|clarification|refinement|generation|validation"  # Optional phase matching

# Deprecation (optional)
deprecated: false
deprecationDate: "2024-12-31"
migrationPath: "new-rule-name"

# References (optional)
references:
  - file: "path/to/related/file.md"
  - url: "https://example.com"

---

# Markdown content
## Rule Content

This is the actual steering rule content in Markdown format.

### Examples

```typescript
// Example code
```

### References

- [Link 1](https://example.com)
- [Link 2](https://example.com)

```

### 2. Steering Rule Loader

```rust
pub struct SteeringRuleLoader {
    workspace_path: PathBuf,
    cache: Arc<RwLock<HashMap<String, SteeringRule>>>,
    file_watcher: Arc<FileWatcher>,
}

impl SteeringRuleLoader {
    pub fn new(workspace_path: PathBuf) -> Result<Self>;
    pub fn load_rules(&self, context: &RuleContext) -> Result<Vec<SteeringRule>>;
    pub fn load_workspace_rules(&self) -> Result<Vec<SteeringRule>>;
    pub fn load_project_rules(&self, project_name: &str) -> Result<Vec<SteeringRule>>;
    pub fn load_language_rules(&self, language: &str) -> Result<Vec<SteeringRule>>;
    pub fn load_operation_rules(&self, operation: &str) -> Result<Vec<SteeringRule>>;
    pub fn find_rules(&self, criteria: RuleCriteria) -> Result<Vec<SteeringRule>>;
    pub fn invalidate_cache(&self);
}

pub struct SteeringRule {
    pub id: String,
    pub title: String,
    pub description: String,
    pub version: String,
    pub content: String,  // Markdown content
    pub inclusion: InclusionStrategy,
    pub metadata: HashMap<String, String>,
    pub references: Vec<Reference>,
    pub deprecated: bool,
    pub deprecation_date: Option<DateTime<Utc>>,
    pub migration_path: Option<String>,
}

pub enum InclusionStrategy {
    Always,
    FileMatch(String),  // Glob pattern
    ProjectType(String),
    Phase(String),
    Manual,
}

pub struct RuleContext {
    pub project: Option<String>,
    pub language: Option<String>,
    pub framework: Option<String>,
    pub phase: Option<String>,
    pub operation: Option<String>,
    pub file_path: Option<String>,
}
```

### 3. Steering Rule Application Engine

```rust
pub struct SteeringRuleEngine {
    loader: Arc<SteeringRuleLoader>,
    merger: Arc<RuleMerger>,
}

impl SteeringRuleEngine {
    pub fn new(loader: Arc<SteeringRuleLoader>) -> Self;
    pub fn apply_rules(&self, context: &RuleContext) -> Result<AppliedRules>;
    pub fn get_rules_for_context(&self, context: &RuleContext) -> Result<Vec<SteeringRule>>;
    pub fn merge_rules(&self, rules: &[SteeringRule]) -> Result<MergedRules>;
    pub fn format_for_ai(&self, rules: &[SteeringRule]) -> Result<String>;
}

pub struct AppliedRules {
    pub rules: Vec<SteeringRule>,
    pub merged_content: String,
    pub precedence_order: Vec<String>,
    pub conflicts: Vec<RuleConflict>,
    pub timestamp: DateTime<Utc>,
}

pub struct MergedRules {
    pub content: String,
    pub sections: Vec<RuleSection>,
    pub metadata: HashMap<String, String>,
}

pub struct RuleSection {
    pub title: String,
    pub content: String,
    pub source_rules: Vec<String>,
}
```

### 4. Conditional Inclusion Evaluator

```rust
pub struct InclusionEvaluator;

impl InclusionEvaluator {
    pub fn should_include(
        strategy: &InclusionStrategy,
        context: &RuleContext,
    ) -> Result<bool>;
    
    pub fn matches_file_pattern(pattern: &str, file_path: &str) -> bool;
    pub fn matches_project_type(project_type: &str, context: &RuleContext) -> bool;
    pub fn matches_phase(phase: &str, context: &RuleContext) -> bool;
    pub fn matches_operation(operation: &str, context: &RuleContext) -> bool;
}
```

### 5. Steering Rule Registry

```rust
pub struct SteeringRuleRegistry {
    rules: Arc<RwLock<HashMap<String, SteeringRule>>>,
    index: Arc<RwLock<RuleIndex>>,
}

impl SteeringRuleRegistry {
    pub fn register_rule(&self, rule: SteeringRule) -> Result<()>;
    pub fn unregister_rule(&self, rule_id: &str) -> Result<()>;
    pub fn get_rule(&self, rule_id: &str) -> Result<Option<SteeringRule>>;
    pub fn list_rules(&self) -> Result<Vec<SteeringRule>>;
    pub fn find_rules(&self, criteria: RuleCriteria) -> Result<Vec<SteeringRule>>;
    pub fn search_rules(&self, query: &str) -> Result<Vec<SteeringRule>>;
}

pub struct RuleIndex {
    by_title: HashMap<String, String>,
    by_tag: HashMap<String, Vec<String>>,
    by_phase: HashMap<String, Vec<String>>,
    by_language: HashMap<String, Vec<String>>,
}
```

## Implementation Considerations

### 1. Per-Project Isolation

- Load workspace rules for all projects
- Load project-specific rules only for that project
- No cross-project rule sharing
- Explicit sharing only when instructed

### 2. Conditional Inclusion

- Support multiple inclusion strategies
- Evaluate conditions at load time
- Cache inclusion decisions
- Audit logging of included/excluded rules

### 3. Rule Merging

- Merge compatible rules
- Detect conflicts
- Apply precedence rules
- Document merge decisions

### 4. Performance

- Lazy load rules on first access
- Cache loaded rules in memory
- Invalidate cache on file changes
- Batch file I/O operations

### 5. Auditability

- Log all rule loads
- Log all rule applications
- Log all conflicts and resolutions
- Track rule versions

### 6. Extensibility

- Support custom inclusion strategies
- Support custom rule formats
- Support custom merge strategies
- Support custom application points

## Gaps or Concerns

### 1. Rule Composition

- Design doesn't specify how to compose complex rules
- Recommendation: Support rule composition (AND, OR, NOT operators)

### 2. Rule Testing

- Design doesn't specify rule testing framework
- Recommendation: Implement rule testing with sample contexts

### 3. Rule Performance Monitoring

- Design doesn't specify performance monitoring
- Recommendation: Track rule loading and application time

### 4. Rule Debugging

- Design doesn't specify debugging capabilities
- Recommendation: Implement rule tracing and debugging tools

### 5. Rule Rollback

- Design doesn't specify rollback for rule changes
- Recommendation: Support atomic rule updates with rollback

## Sources

1. Kiro Steering Files: <https://kiro.dev/docs/steering-files>
2. Jekyll Front-Matter: <https://jekyllrb.com/docs/front-matter/>
3. Hugo Front-Matter: <https://gohugo.io/content-management/front-matter/>
4. Glob Patterns: <https://en.wikipedia.org/wiki/Glob_(programming)>
5. ESLint Configuration: <https://eslint.org/docs/user-guide/configuring>
6. Prettier Configuration: <https://prettier.io/docs/en/configuration.html>
7. Ansible Conditionals: <https://docs.ansible.com/ansible/latest/user_guide/playbooks_conditionals.html>
8. Kubernetes Admission Controllers: <https://kubernetes.io/docs/reference/access-authn-authz/admission-controllers/>
9. Policy as Code: <https://www.hashicorp.com/resources/policy-as-code>
10. Semantic Versioning: <https://semver.org/>

## Next Steps

1. Implement `SteeringRule` struct with schema validation
2. Create `SteeringRuleLoader` with file I/O and caching
3. Implement `InclusionEvaluator` for conditional inclusion
4. Create `SteeringRuleEngine` for rule application
5. Implement `SteeringRuleRegistry` for rule management
6. Add rule merging and conflict detection
7. Implement comprehensive rule validation
8. Add audit logging for all rule operations
9. Create rule testing framework
10. Add performance monitoring and optimization
