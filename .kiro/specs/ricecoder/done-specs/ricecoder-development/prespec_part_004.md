---

### Milestone: M3-Template-And-Boilerplate-System

### Feature: F6-Template-Engine

**Description:**  
Build the template engine that processes templates with variable substitution, conditional logic, and file generation. This enables code generation from templates.

**User Value:**  
Users can generate code from templates, reducing boilerplate and ensuring consistency. Templates can be customized per project.

**Acceptance Criteria:**
- [ ] Template parsing and validation
- [ ] Variable substitution working
- [ ] Conditional logic (if/else) supported
- [ ] Loop support for repeated sections
- [ ] File generation from templates
- [ ] Template validation before generation
- [ ] Error messages for template issues
- [ ] Template caching for performance

**Dependencies:**  
F2-Core-Module-Architecture (needs core types)

**Research Step:**
Before implementation, research:
1. Check automation/src/infrastructure/generation/template.rs for template patterns
2. Review automation/src/infrastructure/generation/renderer.rs for rendering logic
3. Examine automation/src/infrastructure/generation/template_validator.rs for validation
4. Study automation/src/infrastructure/generation/boilerplate.rs for boilerplate handling
5. Document patterns and adapt for ricecoder

**Implementation Approach:**
- Use handlebars or tera template engine (evaluate both)
- Create infrastructure/templates/mod.rs with template system
- Implement variable substitution with context
- Add conditional and loop support
- Create template validator for syntax checking
- Implement file generation with proper error handling
- Add template caching for performance
- Support template inheritance and includes

**Inline Documentation Requirements:**
- Template engine: Document syntax and features
- Variable substitution: Explain context and variable resolution
- Validation: Document validation rules and error messages
- File generation: Explain file creation and error handling
- Caching: Document cache invalidation strategy

**Task Breakdown:**
1. Evaluate and select template engine (handlebars vs tera)
2. Implement template parsing and validation
3. Add variable substitution with context
4. Implement conditional and loop logic
5. Create file generation system
6. Add template caching
7. Implement error handling and reporting
8. Write template documentation and examples

---

### Feature: F7-Boilerplate-Management

**Description:**  
Implement the boilerplate management system that discovers, loads, and applies boilerplates to projects. Boilerplates are pre-configured project templates.

**User Value:**  
Users can quickly scaffold new projects or add features using boilerplates. Ensures consistency across projects.

**Acceptance Criteria:**
- [ ] Boilerplate discovery from global and project scopes
- [ ] Boilerplate loading and parsing
- [ ] Boilerplate application to projects
- [ ] Variable prompting for boilerplate customization
- [ ] Conflict resolution when files exist
- [ ] Boilerplate validation
- [ ] Documentation on creating boilerplates

**Dependencies:**  
F6-Template-Engine (needs template system)

**Research Step:**
Before implementation, research:
1. Check automation/src/infrastructure/boilerplate_management/ for boilerplate patterns
2. Review automation/src/infrastructure/boilerplate_management/service.rs for service patterns
3. Examine automation/src/infrastructure/boilerplate_management/registry.rs for registry
4. Study automation/src/infrastructure/generation/boilerplate_loader.rs for loading
5. Document patterns and adapt for ricecoder

**Implementation Approach:**
- Create infrastructure/boilerplates/mod.rs with boilerplate system
- Implement boilerplate discovery from ~/.ricecoder/boilerplates and ./.ricecoder/boilerplates
- Create boilerplate loader and parser
- Implement variable prompting for customization
- Add conflict resolution (skip, overwrite, merge)
- Create boilerplate validator
- Implement boilerplate application logic
- Add documentation on creating custom boilerplates

**Inline Documentation Requirements:**
- Boilerplate system: Document architecture and flow
- Discovery: Explain search paths and precedence
- Loading: Document boilerplate format and structure
- Application: Explain how boilerplates are applied
- Conflict resolution: Document strategies and user choices
- Validation: Document validation rules

**Task Breakdown:**
1. Design boilerplate format and structure
2. Implement boilerplate discovery system
3. Create boilerplate loader and parser
4. Implement variable prompting
5. Add conflict resolution logic
6. Create boilerplate validator
7. Implement boilerplate application
8. Write documentation on creating boilerplates
9. Create example boilerplates
