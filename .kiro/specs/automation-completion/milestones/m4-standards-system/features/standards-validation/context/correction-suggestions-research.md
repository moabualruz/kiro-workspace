# Research Summary: Correction Suggestions for Standards Validation

## Design Sections Reviewed

### Correction Suggester Component (Design Section 4)

**Key Insights**:

- The Correction Suggester is responsible for analyzing violation patterns and generating suggestions
- Two types of suggestions are needed:
  1. **Deterministic fixes**: Automated corrections for violations with clear, unambiguous solutions
  2. **Guidance-based fixes**: Manual resolution guidance for violations without deterministic solutions
- Suggestions must include:
  - Description of the fix
  - Corrected code snippet (for deterministic fixes)
  - Guidance text (for non-deterministic fixes)
  - Rationale explaining why the fix is correct
  - Prioritization by impact and ease of implementation

### Components and Interfaces (Design Section 5)

**Key Insights**:

- The `CorrectionSuggestion` structure includes:
  - `description`: What the fix does
  - `corrected_code`: Optional corrected code (only for deterministic fixes)
  - `guidance`: Guidance text for manual fixes
  - `is_deterministic`: Boolean flag indicating fix type
- Suggestions are embedded in `Violation` structures
- The system must support multiple suggestion types:
  - `AutomaticFix(String)`: Corrected code
  - `GuidedFix(String)`: Guidance for manual fix
  - `ReferenceLink(String)`: Link to documentation

### Data Models (Design Section 6)

**Key Insights**:

- Violations include optional `suggestion` field
- Violation report schema shows example suggestion structure
- Suggestions are part of the violation report JSON output
- Suggestions must be serializable and include all necessary context

## Requirements Reviewed

### Requirement F4-1-3.1: Deterministic Correction Availability

**Key Constraints**:

- System SHALL provide automated correction suggestions for violations with deterministic fixes
- Examples: formatting, naming conventions
- Applies to violations that have clear, unambiguous solutions
- Must be available when violations are detected

### Requirement F4-1-3.2: Correction Suggestion Content

**Key Constraints**:

- Suggestions must include:
  - Corrected code snippet
  - Transformation applied (description of what changed)
  - Rationale for the correction
- All three elements are required for deterministic fixes
- Must be clear and actionable

### Requirement F4-1-3.3: Non-Deterministic Guidance Provision

**Key Constraints**:

- For violations without deterministic fixes, provide guidance
- Guidance must include:
  - How to manually resolve the violation
  - Examples or references to the standard rule
- Must help developers understand the issue and fix it

## Best Practices Researched

### 1. Deterministic Fix Patterns

**Formatting Fixes**:

- **Indentation normalization**: Convert tabs to spaces or vice versa
  - Pattern: Detect indentation inconsistency, apply configured indentation style
  - Example: `\t` → `  ` (4 spaces)
  - Deterministic: Yes (based on configuration)

- **Whitespace normalization**: Remove trailing whitespace, normalize line endings
  - Pattern: Detect extra whitespace, remove it
  - Example: `const x = 1  ;` → `const x = 1;`
  - Deterministic: Yes

- **Brace/bracket formatting**: Normalize brace placement and spacing
  - Pattern: Detect brace position, move to configured location
  - Example: `if (x) {` → `if (x)\n{` (based on style)
  - Deterministic: Yes (based on configuration)

**Naming Convention Fixes**:

- **Case conversion**: Convert between naming styles
  - Patterns:
    - `snake_case` → `camelCase`: Split on `_`, capitalize each word except first
    - `camelCase` → `snake_case`: Insert `_` before capitals, lowercase all
    - `PascalCase` → `camelCase`: Lowercase first letter
    - `kebab-case` → `camelCase`: Split on `-`, capitalize each word except first
  - Deterministic: Yes (algorithmic transformation)
  - Example: `user_name` → `userName`

- **Prefix/suffix addition**: Add or remove standard prefixes/suffixes
  - Patterns:
    - Add `I` prefix to interfaces: `UserService` → `IUserService`
    - Add `_` prefix to private members: `name` → `_name`
    - Remove `get` prefix from getters: `getName()` → `name()`
  - Deterministic: Yes (pattern-based)

**Import/Reference Fixes**:

- **Import path normalization**: Fix relative import paths
  - Pattern: Detect incorrect relative path, calculate correct path
  - Example: `../models/user` → `../entities/user.entity`
  - Deterministic: Yes (based on file structure)

- **Unused import removal**: Remove imports that aren't used
  - Pattern: Detect unused imports, remove them
  - Deterministic: Yes (based on AST analysis)

- **Missing import addition**: Add required imports
  - Pattern: Detect undefined symbols, add corresponding imports
  - Deterministic: Mostly yes (may have multiple options)

**Simple Transformations**:

- **Semicolon insertion/removal**: Add or remove semicolons
  - Pattern: Detect missing/extra semicolons, add/remove based on style
  - Deterministic: Yes

- **Quote normalization**: Convert between quote styles
  - Pattern: Detect quote style, convert to configured style
  - Example: `'string'` → `"string"`
  - Deterministic: Yes

- **Operator spacing**: Normalize spacing around operators
  - Pattern: Detect spacing inconsistency, normalize
  - Example: `x=1` → `x = 1`
  - Deterministic: Yes

### 2. Non-Deterministic Fix Patterns

**Complexity Reduction**:

- **Function too long**: Suggest breaking into smaller functions
  - Why non-deterministic: Multiple valid ways to refactor
  - Guidance: Identify cohesive blocks, extract to separate functions
  - Example: "Consider extracting lines 10-20 into a separate function"

- **Cyclomatic complexity too high**: Suggest reducing branches
  - Why non-deterministic: Multiple valid refactoring approaches
  - Guidance: Use early returns, extract conditions to variables, use switch statements
  - Example: "Consider using a switch statement instead of nested if-else"

- **Parameter count too high**: Suggest using objects or builders
  - Why non-deterministic: Multiple valid approaches
  - Guidance: Group related parameters into objects, use builder pattern
  - Example: "Consider grouping parameters into a configuration object"

**Security Issues**:

- **SQL injection risk**: Suggest using parameterized queries
  - Why non-deterministic: Context-dependent fix
  - Guidance: Use prepared statements, parameterized queries, ORM
  - Example: "Use parameterized queries instead of string concatenation"

- **XSS vulnerability**: Suggest using proper escaping
  - Why non-deterministic: Depends on context and framework
  - Guidance: Use framework's built-in escaping, sanitize input
  - Example: "Use framework's HTML escaping function"

**Type/Semantic Issues**:

- **Type mismatch**: Suggest type conversion or refactoring
  - Why non-deterministic: Multiple valid fixes
  - Guidance: Cast to correct type, refactor to use correct type
  - Example: "Consider casting to string or refactoring to use correct type"

- **Null reference risk**: Suggest null checks
  - Why non-deterministic: Multiple valid approaches
  - Guidance: Add null checks, use optional chaining, use null coalescing
  - Example: "Add null check before accessing property"

### 3. Guidance Generation Strategies

**Strategy 1: Rule-Based Guidance**

- Map each rule to standard guidance templates
- Include:
  - What the rule checks for
  - Why it matters (best practice, performance, security)
  - How to fix it (general approach)
  - Examples of correct code
  - Links to documentation

**Strategy 2: Context-Aware Guidance**

- Analyze the specific violation context
- Provide guidance tailored to the code structure
- Example: For complexity violation, suggest specific refactoring based on code pattern

**Strategy 3: Progressive Guidance**

- Start with simple explanation
- Provide examples
- Link to detailed documentation
- Offer interactive help or tools

**Strategy 4: Multi-Language Guidance**

- Provide language-specific guidance
- Include language idioms and best practices
- Show language-specific examples

### 4. Implementation Patterns

**Pattern 1: Visitor Pattern for AST Transformation**

```rust
trait ASTTransformer {
    fn transform(&self, node: &ASTNode) -> ASTNode;
}

// Specific transformers
struct CaseConverter { from: CaseStyle, to: CaseStyle }
struct IndentationNormalizer { style: IndentStyle }
struct ImportPathFixer { base_path: String }
```

**Pattern 2: Strategy Pattern for Suggestion Generation**

```rust
trait SuggestionStrategy {
    fn can_suggest(&self, violation: &Violation) -> bool;
    fn generate_suggestion(&self, violation: &Violation) -> CorrectionSuggestion;
}

// Specific strategies
struct FormattingSuggestionStrategy;
struct NamingConventionSuggestionStrategy;
struct ComplexityGuidanceStrategy;
```

**Pattern 3: Template-Based Guidance**

```rust
struct GuidanceTemplate {
    rule_id: String,
    title: String,
    explanation: String,
    examples: Vec<CodeExample>,
    documentation_link: String,
}

// Load from configuration
let templates = load_guidance_templates("standards/guidance.yaml");
```

### 5. Code Snippet Generation

**Best Practices**:

- Show before/after code snippets
- Highlight the changed parts
- Include context (surrounding code)
- Keep snippets concise (5-10 lines max)
- Use syntax highlighting in reports

**Example**:

```
Before:
  const user_name = "John";

After:
  const userName = "John";

Rationale: Variable names should use camelCase for consistency with JavaScript conventions.
```

### 6. Prioritization Strategy

**Factors for Prioritization**:

1. **Impact**: How much does fixing this improve code quality?
   - Security issues: High impact
   - Performance issues: Medium-high impact
   - Style issues: Low impact

2. **Ease**: How easy is it to fix?
   - Automatic fixes: Easy (1 point)
   - Simple manual fixes: Medium (2 points)
   - Complex refactoring: Hard (3 points)

3. **Frequency**: How often does this violation occur?
   - Multiple occurrences: Higher priority
   - Single occurrence: Lower priority

**Scoring Formula**: `priority = impact * (1 / ease) * frequency_factor`

## Recommended Approach

### Correction Suggestion Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Violation Input                          │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│              Suggestion Strategy Selector                   │
│  - Analyze violation type and rule                          │
│  - Determine if deterministic or guidance-based             │
└────────────────────────┬────────────────────────────────────┘
                         │
         ┌───────────────┴───────────────┐
         │                               │
         ▼                               ▼
┌──────────────────────┐      ┌──────────────────────┐
│ Deterministic Fix    │      │ Guidance Generation  │
│ Generator            │      │ Engine               │
│                      │      │                      │
│ - AST Analysis       │      │ - Template Lookup    │
│ - Transformation     │      │ - Context Analysis   │
│ - Code Generation    │      │ - Example Selection  │
└──────────────────────┘      └──────────────────────┘
         │                               │
         └───────────────┬───────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│              Suggestion Prioritization                      │
│  - Score by impact, ease, frequency                         │
│  - Sort by priority                                         │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│           CorrectionSuggestion Output                       │
│  - description: String                                      │
│  - corrected_code: Option<String>                           │
│  - guidance: String                                         │
│  - is_deterministic: bool                                   │
└─────────────────────────────────────────────────────────────┘
```

### Implementation Phases

**Phase 1: Deterministic Fix Generators**

- Implement formatters (indentation, whitespace, braces)
- Implement naming convention converters
- Implement import path fixers
- Implement simple transformations (semicolons, quotes, operators)

**Phase 2: Guidance Generation**

- Create guidance template system
- Implement rule-to-guidance mapping
- Add context-aware guidance generation
- Include code examples and documentation links

**Phase 3: Prioritization and Ranking**

- Implement suggestion scoring
- Add prioritization logic
- Support filtering by priority
- Add batch suggestion handling

## Implementation Considerations

### 1. AST-Based Transformations

- Use language-specific parsers (tree-sitter, syn for Rust, etc.)
- Build AST, apply transformations, regenerate code
- Preserve comments and formatting where possible
- Handle edge cases (malformed code, special syntax)

### 2. Configuration-Driven Fixes

- Store fix patterns in configuration
- Support custom fix rules
- Allow overriding default fixes
- Version fix patterns with standards

### 3. Performance

- Cache parsed ASTs
- Parallelize suggestion generation
- Limit suggestion generation for large files
- Use lazy evaluation for guidance

### 4. Accuracy

- Validate generated code compiles/parses
- Test suggestions against actual violations
- Handle language-specific edge cases
- Provide fallback guidance if generation fails

### 5. User Experience

- Show clear before/after examples
- Explain rationale for each suggestion
- Provide links to documentation
- Support batch application of suggestions
- Allow user to customize suggestion preferences

## Gaps and Concerns

1. **Language Complexity**: Different languages have different syntax and semantics
   - Mitigation: Implement language-specific suggestion strategies
   - Use language-specific parsers and transformers

2. **Suggestion Accuracy**: Generated suggestions might not always be correct
   - Mitigation: Validate generated code, provide fallback guidance
   - Test suggestions thoroughly

3. **Performance**: Generating suggestions for large files could be slow
   - Mitigation: Implement caching, lazy evaluation, parallel processing
   - Set reasonable limits on suggestion generation

4. **User Preferences**: Different users may prefer different suggestion styles
   - Mitigation: Support configuration of suggestion preferences
   - Allow customization of guidance templates

## Sources

1. **Code Transformation Patterns**:
   - AST-based code generation: Compiler design principles
   - Visitor pattern: Gang of Four design patterns
   - Strategy pattern: Gang of Four design patterns

2. **Naming Convention Conversion**:
   - Case conversion algorithms: String manipulation best practices
   - Identifier parsing: Lexical analysis techniques

3. **Guidance Generation**:
   - Technical writing best practices
   - Documentation standards (JSDoc, Javadoc, etc.)
   - Error message design principles

4. **Code Quality**:
   - Cyclomatic complexity: McCabe's metric
   - Code smell detection: Refactoring literature
   - Security best practices: OWASP guidelines

---

**Research Completed**: November 20, 2025
**Researcher**: Kiro AI Assistant
