# Template Precedence and Conflict Resolution Research Summary

## Design Sections Reviewed

### Design Section 7: Template Generation Semantics

The design document defines a clear template precedence hierarchy:

```
1. Project-specific templates (highest priority)
2. Product-level templates (grouped projects)
3. Workspace-level templates
4. Language/framework templates
5. Default templates (lowest priority)
```

Template inheritance is also defined:

```
Template Hierarchy:
├── Base Template
│   ├── Language-specific Template
│   │   ├── Framework-specific Template
│   │   │   └── Project-specific Template
```

Conflict resolution strategy when multiple templates apply to the same file:

1. **Precedence Rule**: Use highest priority template
2. **Merge Rule**: Merge compatible templates
3. **Override Rule**: Project template overrides others
4. **Manual Resolution**: Require developer decision

Template transformation order:

```
1. Load base template
2. Apply language-specific transformations
3. Apply framework-specific transformations
4. Apply project-specific transformations
5. Apply metadata substitutions
6. Apply validation rules
7. Apply formatting rules
8. Output final file
```

### Design Section 8: Metadata Lifecycle and Mutation Rules

Metadata conflict resolution when conflicts detected:

1. **Identify Conflict**: Determine source of conflict
2. **Analyze Impact**: Assess impact of each option
3. **Apply Rules**: Use conflict resolution rules
4. **Require Approval**: If unresolvable, require human decision
5. **Document**: Log conflict and resolution
6. **Update**: Apply resolution to metadata

## Requirements Reviewed

### Requirement 4: Deterministic Code Generation

- THE Generation_Engine SHALL produce deterministic and reproducible code generation results
- THE Generation_Engine SHALL generate code using consistent patterns across all generation operations
- THE Generation_Engine SHALL respect workspace rules and architectural constraints during generation
- THE Generation_Engine SHALL validate output before completing generation
- WHEN generation completes, THE Generation_Engine SHALL update Metadata to track what was generated

### Requirement 25: Correction Propagation Chain

- WHEN generated code issues are detected, THE Workspace_System SHALL fix them immediately
- THE Workspace_System SHALL update source Templates to prevent issue recurrence
- THE Workspace_System SHALL update related Templates and Boilerplates
- WHERE issues are systemic, THE Workspace_System SHALL update workspace rules
- THE Workspace_System SHALL ensure future generations benefit from corrections

### Requirement 32: Validation and Correction Phase

- THE Generation_Engine SHALL include a validation phase in all generation operations
- THE Validation_Engine SHALL check syntax, schemas, and rules
- WHEN validation fails, THE Validation_Engine SHALL block generation
- THE AI_Component SHALL provide auto-correction suggestions
- THE Workspace_System SHALL document validation results

### Requirement 70: Research-First Implementation

- Developer SHALL research best practices before implementation
- Workspace_System SHALL document research findings
- AI_Component SHALL use research to inform design decisions

## Best Practices Researched

### Precedence Algorithm Patterns

#### 1. Linear Priority Stack

**Concept**: Templates are evaluated in priority order, first match wins.

**Algorithm**:

```
for each template in priority_order:
    if template.matches(file):
        return template
return default_template
```

**Advantages**:

- Simple to understand and implement
- Deterministic (always same result)
- Fast (O(n) where n is number of templates)
- Easy to debug

**Disadvantages**:

- No merging capability
- All-or-nothing selection
- Doesn't support partial overrides

**Use Case**: When templates are mutually exclusive and only one applies.

#### 2. Hierarchical Inheritance

**Concept**: Templates form inheritance hierarchy, child overrides parent.

**Algorithm**:

```
template = load_base_template()
for each specialization in specialization_chain:
    template = merge(template, specialization)
return template
```

**Advantages**:

- Supports code reuse
- Clear inheritance chain
- Supports partial overrides
- Flexible specialization

**Disadvantages**:

- More complex implementation
- Potential for deep inheritance chains
- Merge conflicts possible
- Harder to debug

**Use Case**: When templates specialize from base templates (e.g., base → language → framework → project).

#### 3. Weighted Priority System

**Concept**: Each template has a weight/score, highest score wins.

**Algorithm**:

```
scores = {}
for each template:
    score = calculate_score(template, context)
    scores[template] = score
return template_with_highest_score(scores)
```

**Advantages**:

- Flexible scoring system
- Can consider multiple factors
- Supports complex selection logic
- Extensible

**Disadvantages**:

- More complex to implement
- Scoring logic can be opaque
- Harder to debug
- Performance overhead

**Use Case**: When template selection depends on multiple factors (language, framework, project type, etc.).

#### 4. Composition-Based Merging

**Concept**: Multiple templates are merged together to create final output.

**Algorithm**:

```
templates = find_all_matching_templates(file)
result = {}
for each template in templates (in priority order):
    result = merge(result, template)
return result
```

**Advantages**:

- Supports multiple templates
- Flexible composition
- Supports partial overrides
- Reusable components

**Disadvantages**:

- Complex merge logic
- Potential for conflicts
- Harder to understand
- Performance overhead

**Use Case**: When multiple templates contribute to final output (e.g., base + language + framework + project).

### Conflict Resolution Strategies

#### 1. First-Match Wins

**Strategy**: Use first matching template, ignore others.

**Conflict Resolution**:

```
if template_a.matches(file) and template_b.matches(file):
    use template_a (higher priority)
    ignore template_b
```

**Advantages**:

- Simple, deterministic
- No merge logic needed
- Fast

**Disadvantages**:

- Loses information from lower-priority templates
- No partial overrides
- All-or-nothing

**When to Use**: When templates are mutually exclusive.

#### 2. Deep Merge

**Strategy**: Recursively merge templates, child overrides parent.

**Conflict Resolution**:

```
result = {}
for each template in priority_order:
    result = deep_merge(result, template)
    
deep_merge(parent, child):
    for each key in child:
        if key in parent and both are objects:
            result[key] = deep_merge(parent[key], child[key])
        else:
            result[key] = child[key]
    return result
```

**Advantages**:

- Supports partial overrides
- Preserves non-conflicting content
- Flexible

**Disadvantages**:

- Complex merge logic
- Potential for unexpected merges
- Harder to debug

**When to Use**: When templates have nested structures and partial overrides are needed.

#### 3. Explicit Override Markers

**Strategy**: Use explicit markers to indicate overrides.

**Conflict Resolution**:

```
if template_a has @override marker:
    use template_a
    skip template_b
else if template_b has @override marker:
    use template_b
    skip template_a
else:
    merge templates
```

**Advantages**:

- Explicit, clear intent
- Prevents accidental overrides
- Supports both merge and override

**Disadvantages**:

- Requires markers in templates
- More verbose
- Requires discipline

**When to Use**: When you want explicit control over overrides.

#### 4. Conflict Resolution Rules

**Strategy**: Define rules for resolving specific conflicts.

**Conflict Resolution**:

```
if conflict detected:
    for each rule in conflict_resolution_rules:
        if rule.matches(conflict):
            return rule.resolve(conflict)
    if no rule matches:
        require_manual_resolution()
```

**Advantages**:

- Flexible, customizable
- Can handle complex scenarios
- Supports domain-specific logic

**Disadvantages**:

- Complex to implement
- Requires rule definition
- Harder to debug

**When to Use**: When conflicts have domain-specific resolution logic.

#### 5. Manual Resolution with Approval

**Strategy**: When conflicts can't be resolved automatically, require human approval.

**Conflict Resolution**:

```
if conflict detected:
    try automatic_resolution()
    if automatic_resolution fails:
        present_options_to_user()
        get_user_approval()
        apply_user_choice()
```

**Advantages**:

- Safe, prevents wrong choices
- Supports complex scenarios
- Maintains human control

**Disadvantages**:

- Requires user interaction
- Slows down generation
- Not suitable for automation

**When to Use**: When conflicts are complex or have business implications.

### Template Inheritance Patterns

#### 1. Single Inheritance

**Pattern**: Each template can inherit from one base template.

**Structure**:

```
Base Template
    ↓
Language-Specific Template
    ↓
Framework-Specific Template
    ↓
Project-Specific Template
```

**Advantages**:

- Simple, linear
- Easy to understand
- No diamond problem

**Disadvantages**:

- Limited code reuse
- Can't combine multiple specializations

**Use Case**: Linear specialization chain.

#### 2. Multiple Inheritance

**Pattern**: Each template can inherit from multiple base templates.

**Structure**:

```
Base Template A    Base Template B
        ↓                ↓
    Specialized Template
```

**Advantages**:

- Flexible code reuse
- Can combine multiple specializations

**Disadvantages**:

- Complex (diamond problem)
- Merge conflicts possible
- Harder to understand

**Use Case**: When template needs features from multiple bases.

#### 3. Mixin-Based Inheritance

**Pattern**: Templates are composed from mixins (small, focused templates).

**Structure**:

```
Base Template
    + Error Handling Mixin
    + Logging Mixin
    + Validation Mixin
    = Final Template
```

**Advantages**:

- Modular, reusable
- Clear separation of concerns
- Flexible composition

**Disadvantages**:

- More complex
- Requires mixin management
- Potential for conflicts

**Use Case**: When templates need to combine multiple concerns.

#### 4. Trait-Based Inheritance

**Pattern**: Templates implement traits that define required structure.

**Structure**:

```
Template Trait (defines interface)
    ↑
    ├─ Implementation A
    ├─ Implementation B
    └─ Implementation C
```

**Advantages**:

- Type-safe
- Clear contracts
- Flexible implementations

**Disadvantages**:

- More complex
- Requires trait definition
- Harder to debug

**Use Case**: When templates must conform to specific interface.

## Recommended Approach for AutoHelper

### Precedence Algorithm

Use **Hierarchical Inheritance** with **Linear Priority Stack** for template selection:

1. **Priority Order** (highest to lowest):
   - Project-specific templates
   - Product-level templates (for grouped projects)
   - Workspace-level templates
   - Language/framework templates
   - Default templates

2. **Selection Algorithm**:

   ```rust
   fn select_template(file: &str, context: &TemplateContext) -> Result<Template> {
       for priority_level in PRIORITY_ORDER {
           if let Some(template) = find_template(file, priority_level, context) {
               return Ok(template);
           }
       }
       Err("No template found")
   }
   ```

3. **Inheritance Chain**:
   - Load base template
   - Apply language-specific overrides
   - Apply framework-specific overrides
   - Apply project-specific overrides
   - Validate final template

### Conflict Resolution Strategy

Use **Deep Merge** with **Explicit Override Markers** for conflict resolution:

1. **Merge Strategy**:
   - When multiple templates apply to same file
   - Recursively merge template content
   - Child templates override parent templates
   - Preserve non-conflicting content

2. **Override Markers**:
   - Use `@override` marker to indicate explicit override
   - Use `@merge` marker to indicate merge
   - Use `@skip` marker to skip template

3. **Conflict Detection**:
   - Detect when multiple templates modify same section
   - Report conflicts with context
   - Require approval for unresolvable conflicts

### Implementation Structure

```rust
pub struct TemplatePrecedenceEngine {
    templates: HashMap<String, Vec<Template>>,  // Grouped by priority
    cache: TemplateCache,
}

impl TemplatePrecedenceEngine {
    pub fn select_template(
        &self,
        file: &str,
        context: &TemplateContext,
    ) -> GenerationResult<Template> {
        // Implement priority-based selection
    }
    
    pub fn resolve_conflicts(
        &self,
        templates: Vec<Template>,
    ) -> GenerationResult<Template> {
        // Implement conflict resolution
    }
    
    pub fn apply_inheritance(
        &self,
        template: &Template,
    ) -> GenerationResult<Template> {
        // Implement inheritance chain
    }
}

pub struct ConflictResolver {
    rules: Vec<ConflictResolutionRule>,
}

impl ConflictResolver {
    pub fn resolve(
        &self,
        conflicts: Vec<Conflict>,
    ) -> GenerationResult<Vec<Resolution>> {
        // Implement conflict resolution
    }
}
```

## Implementation Considerations

### 1. Determinism

- Template selection must be deterministic (same input → same output)
- Use sorted keys for consistent ordering
- Document any non-deterministic behavior
- Validate all inputs before processing

### 2. Performance

- Cache template selection results
- Minimize file I/O
- Support parallel template processing
- Monitor cache hit rates

### 3. Error Handling

- Validate template syntax on load
- Report conflicts clearly
- Support dry-run mode
- Provide helpful error messages

### 4. Extensibility

- Support custom precedence rules
- Support custom conflict resolution
- Support custom inheritance strategies
- Support custom template loaders

## Gaps or Concerns

1. **Complex Inheritance Chains**: How to handle deep inheritance chains efficiently
2. **Circular Dependencies**: How to detect and prevent circular template dependencies
3. **Performance at Scale**: How to handle large numbers of templates efficiently
4. **Merge Conflicts**: How to handle complex merge conflicts in template content
5. **Validation**: How to validate merged templates before output

## Sources

- Design Document Section 7: Template Generation Semantics
- Design Document Section 8: Metadata Lifecycle and Mutation Rules
- Rust trait system and inheritance patterns
- Template engine best practices (Handlebars, Jinja2, Liquid)
- Merge algorithm research (3-way merge, recursive merge)
- Conflict resolution strategies from version control systems (Git, Mercurial)

## Next Steps

1. Implement `TemplatePrecedenceEngine` with priority-based selection
2. Implement `ConflictResolver` with merge and override strategies
3. Implement template inheritance chain resolution
4. Add comprehensive tests for precedence and conflict resolution
5. Document precedence rules and conflict resolution strategies
6. Integrate with existing template and boilerplate systems
