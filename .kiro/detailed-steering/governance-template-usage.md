# Template-First Generation Law

**Category:** Workspace Governance  
**Focus:** Template enforcement for document creation  
**Version:** 1.0  
**Date:** 2025-12-23

---

## Law: All Documents Use Templates

All formatted document creation MUST use templates from:

`learning/templates/`

---

## Law: Which Template to Use

| Document Type | Template | Location |
|---|---|---|
| Steering doc | `TEMPLATE.md` | `learning/templates/steering/` |
| Development spec | `TEMPLATE-development.md` | `learning/templates/steering/` |
| Quality spec | `TEMPLATE-quality.md` | `learning/templates/steering/` |
| Architecture spec | `TEMPLATE-architecture.md` | `learning/templates/steering/` |
| Learning (knowledge-base) | Use TEMPLATE structure | `learning/templates/` |
| Requirements | Use spec template | `.kiro/specs/` |
| Design | Use spec template | `.kiro/specs/` |

---

## Law: Template Evolution

You MUST evolve templates when:

- Structural repetition emerges in steering
- Learning docs show same structure
- New category of documents appears
- Existing template becomes outdated

**Process:**
1. Identify repeated pattern
2. Extract into template
3. Create `TEMPLATE-[type].md`
4. Update existing docs to use template
5. Document template in learning/templates/

---

## Law: Never Create Without Template

Do NOT:
- ❌ Write steering doc without loading TEMPLATE.md first
- ❌ Create learning doc without checking templates
- ❌ Make up document structure
- ❌ Invent formatting

Do:
- ✅ Copy appropriate template
- ✅ Fill in sections per template
- ✅ Follow structure exactly
- ✅ Document why if deviating

---

## Law: Template Consistency

All documents using same template MUST:

- Have identical structure
- Have same section headers
- Use same formatting
- Include same metadata

Consistency enables:
- Fast navigation
- Predictable content
- Easy searching
- Automated processing

---

## Law: Category-Specific Templates

For steering documents by category:

**Development:** `TEMPLATE-development.md`
- Use for: Feature implementation guidance
- Contains: SSD workflow, implementation rules, code quality standards

**Quality:** `TEMPLATE-quality.md`
- Use for: Code quality, testing, review guidance
- Contains: Standards, verification methods, metrics, checklist

**Architecture:** `TEMPLATE-architecture.md`
- Use for: System design, module organization
- Contains: Architecture patterns, design rules, implementation checklist

---

## Law: Template Metadata

Every template MUST include:

- [ ] **Category** (Development|Quality|Architecture|Security|Operations|Language|Workspace)
- [ ] **Version** (1.0 or semantic version)
- [ ] **Date** (YYYY-MM-DD)
- [ ] **Purpose** (one paragraph)
- [ ] **Keywords** (for document loading)

---

## Law: Learning Domain Execution

Every folder under `learning/` is writable.

When creating learning docs:

1. Check existing templates in `learning/templates/`
2. Use appropriate template or create new one
3. Fill in content per template
4. Follow naming conventions
5. Link to steering doc (when steering created)

---

## Law: Governance Document Templates

New governance documents use:

Template: `governance-[topic].md` pattern

Structure:
- Title with Law statement
- Category: Workspace Governance
- Focus: Clear single topic
- Version & Date
- Core law statement (1-2 paragraphs)
- Detailed rules/laws (numbered)
- Examples/exceptions
- Keywords for loading
- References

**Target:** Each governance doc <300 lines (stay focused)

---

## Law: Template Violation

If document is created WITHOUT template:

- [ ] Stop and reject document
- [ ] Return to template
- [ ] Rewrite using template
- [ ] Verify structure matches
- [ ] Re-submit for indexing

Templates are NON-NEGOTIABLE for consistency.

---

## Keywords for Loading This Document

When you encounter:
- "Use template"
- "Template law"
- "Document structure"
- "Before creating doc"

→ Load this document

---

## Reference

- **AGENTS.md** - Template-First Generation Law
- **learning/templates/steering/TEMPLATE.md** - Primary steering template
- **learning/templates/steering/TEMPLATE-[category].md** - Category-specific templates
