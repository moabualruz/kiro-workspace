# Migration Identity

## Project Metadata

| Field | Value |
|-------|-------|
| **Project Name** | `{{project_name}}` |
| **Migration Type** | <!-- FILL: Port / Integration / Rewrite --> |
| **Source System** | `{{source_language}}` + `{{source_framework}}` |
| **Target System** | `{{target_language}}` + `{{target_framework}}` |
| **Source Repository** | `{{source_repository}}` |
| **Target Repository** | `{{target_repository}}` |
| **Migration Owner** | `{{migration_owner}}` |
| **Start Date** | `{{start_date}}` |
| **Target Completion** | `{{target_completion_date}}` |
| **Status** | <!-- FILL: Planning / In Progress / Blocked / Complete --> |

## Overview

<!-- FILL: 2-3 paragraph summary of the migration -->

**What:** [Describe source system being migrated]

**Why:** [Business/technical reasons for migration]

**How:** [High-level approach - characterization tests, phased port, etc.]

## Scope

### In Scope

<!-- FILL: List modules, subsystems, features included in migration -->

- [ ] Module/Subsystem 1: [Description]
- [ ] Module/Subsystem 2: [Description]
- [ ] Feature 1: [Description]
- [ ] Feature 2: [Description]

**Boundary Definition:**
- [Define what constitutes "in scope" - file paths, API endpoints, functionality]

### Out of Scope

<!-- FILL: Explicitly list what is NOT being migrated -->

- Deprecated Feature X (rationale: [why])
- Legacy Module Y (rationale: [why])
- Infrastructure Component Z (rationale: [why])

**Rationale for Exclusions:**
[Explain why each exclusion was made]

### Scope Changes

| Date | Change | Reason | Approved By |
|------|--------|--------|-------------|
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

## Success Criteria

### Behavioral Preservation

- [ ] All characterization tests pass (RS baseline: {{rs_test_count}})
- [ ] Performance benchmarks meet or exceed RS (threshold: {{performance_threshold}})
- [ ] Error handling preserves RS behavior (verified via error injection tests)
- [ ] Side effects match RS (database, filesystem, network)

### Architectural Compliance

- [ ] TSS structural rules enforced (verified via architecture tests)
- [ ] TSS behavioral rules enforced (verified via integration tests)
- [ ] TSS code rules enforced (verified via linting)
- [ ] Dependency graph matches TSS (no forbidden couplings)

### Quality Gates

- [ ] Code coverage ≥ {{target_coverage_percent}}%
- [ ] No critical dependency gaps unresolved
- [ ] All behavioral contracts documented
- [ ] Migration report complete (decision log, lessons learned)

### Acceptance Criteria

<!-- FILL: Specific criteria for stakeholder sign-off -->

1. [Criterion 1]
2. [Criterion 2]
3. [Criterion 3]

## Stakeholders

| Role | Name | Responsibility | Contact |
|------|------|----------------|---------|
| **Migration Owner** | `{{migration_owner}}` | Overall accountability | `{{owner_email}}` |
| **Technical Lead** | `{{tech_lead}}` | TSS definition, architecture reviews | `{{tech_lead_email}}` |
| **QA Lead** | `{{qa_lead}}` | Characterization tests, verification | `{{qa_lead_email}}` |
| **Product Owner** | `{{product_owner}}` | Scope approval, acceptance criteria | `{{product_owner_email}}` |
| **Domain Expert** | `{{domain_expert}}` | RS behavior validation | `{{domain_expert_email}}` |

## Constraints

### Technical Constraints

<!-- FILL: Technology, architecture, performance constraints -->

- [Constraint 1: e.g., Must support {{target_os}} only]
- [Constraint 2: e.g., Maximum response time {{max_latency}}ms]
- [Constraint 3: e.g., Must use {{required_library}} for {{purpose}}]

### Business Constraints

<!-- FILL: Timeline, budget, resource constraints -->

- [Constraint 1: e.g., Must complete by {{deadline}} for {{business_reason}}]
- [Constraint 2: e.g., Budget limit: {{budget}}]
- [Constraint 3: e.g., Team size: {{team_size}} developers]

### Regulatory/Compliance Constraints

<!-- FILL: Legal, security, compliance requirements -->

- [Constraint 1: e.g., Must comply with {{regulation}}]
- [Constraint 2: e.g., Data residency: {{region}}]

## Assumptions

<!-- FILL: Critical assumptions underlying the migration plan -->

1. [Assumption 1: e.g., RS code is frozen and will not change during migration]
2. [Assumption 2: e.g., Target framework {{target_framework}} version {{version}} is stable]
3. [Assumption 3: e.g., Domain expert available for RS behavior questions]

**Assumption Validation:**
- [ ] Assumption 1 verified: [How/When]
- [ ] Assumption 2 verified: [How/When]
- [ ] Assumption 3 verified: [How/When]

## Risks

| Risk | Impact | Probability | Mitigation | Owner |
|------|--------|-------------|------------|-------|
| <!-- FILL: e.g., Critical dependency has no target equivalent --> | High | Medium | [Mitigation strategy] | `{{owner}}` |
| <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> | <!-- FILL --> |

## Dependencies (External)

<!-- FILL: External dependencies NOT under migration team control -->

- **Team/System 1:** [What we depend on, by when]
- **Team/System 2:** [What we depend on, by when]

## Timeline

| Phase | Start Date | End Date | Status | Notes |
|-------|------------|----------|--------|-------|
| Phase 0: Planning | `{{phase0_start}}` | `{{phase0_end}}` | <!-- FILL --> | <!-- FILL --> |
| Phase 1: Characterization | `{{phase1_start}}` | `{{phase1_end}}` | <!-- FILL --> | <!-- FILL --> |
| Phase 2: Dependency Resolution | `{{phase2_start}}` | `{{phase2_end}}` | <!-- FILL --> | <!-- FILL --> |
| Phase 3: Port Execution | `{{phase3_start}}` | `{{phase3_end}}` | <!-- FILL --> | <!-- FILL --> |
| Phase 4: Verification | `{{phase4_start}}` | `{{phase4_end}}` | <!-- FILL --> | <!-- FILL --> |

## Communication Plan

- **Status Updates:** [Frequency, format, audience]
- **Escalation Path:** [Who to contact for blockers]
- **Decision Log:** [Where decisions are recorded]

## Validation Checklist

Before proceeding to Phase 1:

- [ ] All `{{placeholders}}` replaced
- [ ] Scope reviewed with stakeholders
- [ ] Success criteria agreed upon
- [ ] Risks assessed and mitigations defined
- [ ] Timeline realistic and approved
- [ ] All stakeholders identified and committed
