# Hierarchical Specification Management

## Overview

For large projects with multiple features and milestones, specifications should be organized hierarchically with dependency tracking and rollup aggregation. This approach is based on industry-standard practices from Agile (Epic → Feature → Story → Task) and PMBOK (Requirements Traceability Matrix).

## Hierarchy Levels

### Level 1: Project

**Purpose**: Top-level specification for the entire project

**Location**: `specs/project-name/`

**Files**:

- `requirements.md` - High-level project requirements
- `design.md` - Overall system architecture
- `tasks.md` - Major milestones and phases
- `dependencies.md` - Cross-milestone dependencies
- `traceability-matrix.md` - Requirements rollup from all features

**Scope**: Strategic goals, system-wide requirements, architectural decisions

**Example**:

```
specs/e-commerce-platform/
├── requirements.md          # Project-level requirements
├── design.md               # System architecture
├── tasks.md                # Major milestones
├── dependencies.md         # Milestone dependencies
├── traceability-matrix.md  # Rollup from all features
└── milestones/             # Milestone subdirectories
```

### Level 2: Milestone

**Purpose**: Major project phases or releases

**Location**: `specs/project-name/milestones/milestone-name/`

**Files**:

- `requirements.md` - Milestone-specific requirements
- `design.md` - Milestone architecture and integration
- `tasks.md` - Features within this milestone
- `dependencies.md` - Feature dependencies
- `rollup.md` - Aggregated status from all features

**Scope**: Release goals, phase objectives, integration points

**Example**:

```
specs/e-commerce-platform/milestones/v1.0-mvp/
├── requirements.md          # MVP requirements
├── design.md               # MVP architecture
├── tasks.md                # Features in MVP
├── dependencies.md         # Feature dependencies
├── rollup.md              # Status rollup
└── features/               # Feature subdirectories
```

### Level 3: Feature

**Purpose**: Specific functionality or capability

**Location**: `specs/project-name/milestones/milestone-name/features/feature-name/`

**Files**:

- `requirements.md` - Feature requirements (user stories)
- `design.md` - Feature design
- `tasks.md` - Implementation tasks
- `dependencies.md` - Task dependencies
- `status.md` - Current status and progress

**Scope**: User-facing functionality, business capabilities

**Example**:

```
specs/e-commerce-platform/milestones/v1.0-mvp/features/user-authentication/
├── requirements.md          # Authentication requirements
├── design.md               # Authentication design
├── tasks.md                # Implementation tasks
├── dependencies.md         # Task dependencies
├── status.md              # Current status
└── context/                # Research and notes
```

### Level 4: Task (within feature tasks.md)

**Purpose**: Specific implementation work

**Format**: Numbered list within `tasks.md`

**Scope**: Actionable coding work (4-40 hours each)

## Dependency Types

### 1. Finish-to-Start (FS)

**Definition**: Task B cannot start until Task A finishes

**Example**: Design must finish before implementation starts

**Format**:

```yaml
task_id: 2.1
depends_on:
  - task: 1.3
    type: finish-to-start
    description: "Requires completed design"
```

### 2. Start-to-Start (SS)

**Definition**: Task B cannot start until Task A starts

**Example**: Testing can start when implementation starts

**Format**:

```yaml
task_id: 3.1
depends_on:
  - task: 2.1
    type: start-to-start
    description: "Can begin testing as implementation progresses"
```

### 3. Finish-to-Finish (FF)

**Definition**: Task B cannot finish until Task A finishes

**Example**: Documentation must finish when implementation finishes

**Format**:

```yaml
task_id: 4.1
depends_on:
  - task: 2.5
    type: finish-to-finish
    description: "Documentation completes with implementation"
```

### 4. Start-to-Finish (SF)

**Definition**: Task B cannot finish until Task A starts

**Example**: Old system shutdown after new system starts

**Format**:

```yaml
task_id: 5.1
depends_on:
  - task: 6.1
    type: start-to-finish
    description: "Legacy system runs until migration starts"
```

## Traceability Matrix

### Purpose

Track requirements from project level down to individual tasks and back up.

### Format

**Project-Level Traceability Matrix** (`specs/project-name/traceability-matrix.md`):

```markdown
# Requirements Traceability Matrix

## Project: E-Commerce Platform

| Req ID | Requirement | Milestone | Features | Status | Test Coverage |
|--------|-------------|-----------|----------|--------|---------------|
| P-1.1 | User authentication | v1.0-mvp | user-authentication | In Progress | 75% |
| P-1.2 | Password reset | v1.0-mvp | user-authentication | Not Started | 0% |
| P-2.1 | Product catalog | v1.0-mvp | product-catalog | Complete | 100% |
| P-2.2 | Search functionality | v1.1 | search-engine | Not Started | 0% |

## Rollup Summary

### By Milestone
- v1.0-mvp: 60% complete (3/5 features done)
- v1.1: 0% complete (0/8 features started)

### By Status
- Complete: 1 requirement (20%)
- In Progress: 1 requirement (20%)
- Not Started: 3 requirements (60%)

### Test Coverage
- Average: 35%
- Target: 80%
```

## Rollup Mechanism

### Feature → Milestone Rollup

**Feature Status** (`specs/.../features/user-authentication/status.md`):

```markdown
# Feature Status: User Authentication

## Progress
- Requirements: 100% complete
- Design: 100% complete
- Tasks: 60% complete (6/10 tasks done)

## Task Breakdown
- [x] 1. Setup (100%)
- [x] 2. Password hashing (100%)
- [x] 3. JWT tokens (100%)
- [ ] 4. Session management (40%)
- [ ] 5. Password reset (0%)

## Blockers
- None

## Dependencies
- Waiting on: database-setup (feature in data-layer milestone)
- Blocking: user-profile (feature in v1.0-mvp)

## Updated: 2024-11-18
```

**Milestone Rollup** (`specs/.../milestones/v1.0-mvp/rollup.md`):

```markdown
# Milestone Rollup: v1.0 MVP

## Overall Progress: 45%

## Features Status

| Feature | Requirements | Design | Tasks | Overall | Blockers |
|---------|--------------|--------|-------|---------|----------|
| user-authentication | 100% | 100% | 60% | 87% | None |
| product-catalog | 100% | 100% | 100% | 100% | None |
| shopping-cart | 100% | 80% | 20% | 67% | 1 |
| checkout | 50% | 0% | 0% | 17% | 2 |
| payment-integration | 100% | 100% | 0% | 67% | 1 |

## Milestone Health: ⚠️ At Risk

### Risks
1. Checkout feature behind schedule
2. Payment integration blocked by external API access

### Mitigation
- Prioritize checkout feature
- Escalate API access request

## Dependencies
- External: Payment gateway API (blocked)
- Internal: All features depend on user-authentication

## Timeline
- Start: 2024-10-01
- Target: 2024-12-31
- Current: 2024-11-18
- Days Remaining: 43
- Projected Completion: 2025-01-15 (2 weeks late)

## Updated: 2024-11-18
```

### Milestone → Project Rollup

**Project Traceability** (`specs/e-commerce-platform/traceability-matrix.md`):

```markdown
# Project Traceability Matrix

## Milestones Progress

| Milestone | Features | Complete | In Progress | Not Started | Overall |
|-----------|----------|----------|-------------|-------------|---------|
| v1.0-mvp | 5 | 1 (20%) | 3 (60%) | 1 (20%) | 45% |
| v1.1 | 8 | 0 (0%) | 0 (0%) | 8 (100%) | 0% |
| v2.0 | 12 | 0 (0%) | 0 (0%) | 12 (100%) | 0% |

## Project Health: ⚠️ At Risk

### Critical Path
1. v1.0-mvp (at risk, 2 weeks behind)
2. v1.1 (not started, depends on v1.0)
3. v2.0 (not started, depends on v1.1)

### Overall Timeline Impact
- Original End Date: 2025-06-30
- Projected End Date: 2025-07-14 (2 weeks late)

## Requirements Coverage

| Category | Total | Covered | Coverage |
|----------|-------|---------|----------|
| Authentication | 5 | 5 | 100% |
| Product Management | 8 | 6 | 75% |
| Order Processing | 10 | 2 | 20% |
| Payment | 4 | 4 | 100% |
| Reporting | 6 | 0 | 0% |

## Updated: 2024-11-18
```

## Dependency Tracking

### Dependencies File Format

**Feature Dependencies** (`specs/.../features/user-authentication/dependencies.md`):

```markdown
# Dependencies: User Authentication

## Upstream Dependencies (What we need)

### External Dependencies
| Dependency | Type | Status | Impact | Mitigation |
|------------|------|--------|--------|------------|
| bcrypt library | Library | Available | None | None |
| JWT library | Library | Available | None | None |

### Internal Dependencies
| Dependency | Type | Status | Impact | Mitigation |
|------------|------|--------|--------|------------|
| Database schema | Feature | Complete | None | None |
| API framework | Infrastructure | Complete | None | None |

## Downstream Dependencies (Who needs us)

| Dependent Feature | Milestone | Blocks | Priority |
|-------------------|-----------|--------|----------|
| user-profile | v1.0-mvp | Yes | High |
| order-history | v1.0-mvp | Yes | High |
| admin-panel | v1.1 | No | Medium |

## Task-Level Dependencies

### Task 2.1: Implement password hashing
**Depends On**:
- Task 1.2: Database connection setup (FS)
- Task 1.3: Configuration management (FS)

**Blocks**:
- Task 3.1: User registration endpoint (FS)
- Task 3.2: Login endpoint (FS)

### Task 2.2: Implement JWT generation
**Depends On**:
- Task 2.1: Password hashing (FS)

**Blocks**:
- Task 3.3: Protected routes middleware (FS)

## Critical Path
```

1.2 (DB Setup) → 2.1 (Password Hash) → 2.2 (JWT) → 3.3 (Middleware) → 4.1 (Testing)

```

## Updated: 2024-11-18
```

### Milestone Dependencies

**Milestone Dependencies** (`specs/.../milestones/v1.0-mvp/dependencies.md`):

```markdown
# Dependencies: v1.0 MVP

## Milestone-Level Dependencies

### Upstream (What MVP needs)
| Dependency | Type | Provider | Status | Risk |
|------------|------|----------|--------|------|
| Payment Gateway API | External | Stripe | Pending | High |
| Cloud Infrastructure | External | AWS | Ready | Low |
| Design System | Internal | Design Team | Complete | None |

### Downstream (What needs MVP)
| Dependent Milestone | Dependency Type | Impact |
|---------------------|-----------------|--------|
| v1.1 (Enhanced Features) | Hard | Cannot start without MVP |
| v2.0 (Enterprise Features) | Soft | Can start in parallel |

## Feature Dependencies Within Milestone

```mermaid
graph TD
    A[user-authentication] --> B[user-profile]
    A --> C[order-history]
    D[product-catalog] --> E[shopping-cart]
    E --> F[checkout]
    F --> G[payment-integration]
    A --> F
```

## Critical Path Features

1. user-authentication (foundation)
2. product-catalog (core functionality)
3. shopping-cart (depends on catalog)
4. checkout (depends on cart and auth)
5. payment-integration (depends on checkout)

## Parallel Tracks

- Track 1: Auth → Profile → History
- Track 2: Catalog → Cart → Checkout → Payment

## Updated: 2024-11-18

```


## Automated Rollup Process

### Update Workflow

1. **Developer updates feature status**
   - Marks tasks complete in `features/*/tasks.md`
   - Updates `features/*/status.md`

2. **Feature status rolls up to milestone**
   - Milestone `rollup.md` aggregates all feature statuses
   - Calculates milestone progress percentage
   - Identifies blockers and risks

3. **Milestone status rolls up to project**
   - Project `traceability-matrix.md` aggregates all milestones
   - Updates overall project health
   - Recalculates timeline projections

### Rollup Calculation Rules

**Feature Progress**:
```

Feature % = (Requirements % × 0.2) + (Design % × 0.3) + (Tasks % × 0.5)

```

**Milestone Progress**:
```

Milestone % = Average of all feature percentages

```

**Project Progress**:
```

Project % = Weighted average of milestone percentages
(MVP milestones weighted higher than future milestones)

```

### Status Indicators

| Indicator | Meaning | Criteria |
|-----------|---------|----------|
| ✅ On Track | Healthy | Progress ≥ 90% of target |
| ⚠️ At Risk | Warning | Progress 70-89% of target |
| 🔴 Blocked | Critical | Progress < 70% of target OR has blockers |
| ⏸️ Paused | On Hold | Intentionally paused |
| ✓ Complete | Done | 100% complete |

## Best Practices

### 1. Keep Specs Close to Code

```

project-root/
├── specs/                    # All specifications
│   └── project-name/
│       ├── requirements.md
│       ├── design.md
│       ├── tasks.md
│       ├── dependencies.md
│       ├── traceability-matrix.md
│       └── milestones/
│           └── milestone-name/
│               ├── requirements.md
│               ├── design.md
│               ├── tasks.md
│               ├── dependencies.md
│               ├── rollup.md
│               └── features/
│                   └── feature-name/
│                       ├── requirements.md
│                       ├── design.md
│                       ├── tasks.md
│                       ├── dependencies.md
│                       ├── status.md
│                       └── context/
└── src/                      # Implementation code
    └── features/
        └── feature-name/     # Matches spec structure

```

### 2. Update Frequency

- **Feature status**: Daily (by developers)
- **Milestone rollup**: Weekly (by tech lead)
- **Project traceability**: Bi-weekly (by project manager)
- **Dependencies**: As changes occur

### 3. Naming Conventions

**Use kebab-case for all directories**:
- ✅ `user-authentication`
- ✅ `shopping-cart`
- ❌ `UserAuthentication`
- ❌ `shopping_cart`

**Use descriptive milestone names**:
- ✅ `v1.0-mvp`
- ✅ `v1.1-enhanced-features`
- ✅ `v2.0-enterprise`
- ❌ `milestone1`
- ❌ `phase2`

### 4. Dependency Documentation

**Always document**:
- What you depend on (upstream)
- Who depends on you (downstream)
- Dependency type (FS, SS, FF, SF)
- Impact if dependency is delayed
- Mitigation strategies

### 5. Traceability Links

**In requirements.md**, link to parent:
```markdown
## Parent Requirements
- Project Requirement: P-1.1 (User Authentication)
- Milestone Requirement: M1-1.1 (MVP Authentication)
```

**MANDATORY in tasks.md**: Link to both requirements and design sections:

```markdown
- [ ] 2.1 Implement password hashing
  - _Requirements: F-1.2, M1-1.1, P-1.1_  ← MANDATORY: Read these before implementing
  - _Design Sections: 4, 7_                  ← MANDATORY: Read these before implementing
```

**For Large Projects**: This traceability is even more critical. Multiple teams working on different features must read the linked specifications to ensure consistency and proper integration.

**MANDATORY Task Format in Hierarchies**:
- Parent task: `[ ] X.` (e.g., `[ ] F-1.2 Task Name`)
- Research: `[ ] X.1` (always first sub-task - NO X.0!)
- Implementation: `[ ] X.2`, `[ ] X.3`, `[ ] X.4`, etc.
- **NEVER use .0 numbering anywhere - always start from .1!**

**Large Project Fallback**: If linking is incomplete in large hierarchies:
1. Read relevant milestone and feature specs
2. Identify requirements and design sections across the hierarchy
3. Update task linking with proper cross-references (F-1.2, M1-1.1, P-1.1)
4. Document any needed spec restructuring for better traceability

## Example: Complete Hierarchy

### Project Structure

```
specs/e-commerce-platform/
├── requirements.md                 # Project requirements
├── design.md                      # System architecture
├── tasks.md                       # Major milestones
├── dependencies.md                # Milestone dependencies
├── traceability-matrix.md         # Full project rollup
│
├── milestones/
│   ├── v1.0-mvp/
│   │   ├── requirements.md        # MVP requirements
│   │   ├── design.md             # MVP architecture
│   │   ├── tasks.md              # MVP features list
│   │   ├── dependencies.md       # Feature dependencies
│   │   ├── rollup.md            # MVP status rollup
│   │   │
│   │   └── features/
│   │       ├── user-authentication/
│   │       │   ├── requirements.md
│   │       │   ├── design.md
│   │       │   ├── tasks.md
│   │       │   ├── dependencies.md
│   │       │   ├── status.md
│   │       │   └── context/
│   │       │       ├── research-1.md
│   │       │       └── implementation-1.md
│   │       │
│   │       ├── product-catalog/
│   │       │   ├── requirements.md
│   │       │   ├── design.md
│   │       │   ├── tasks.md
│   │       │   ├── dependencies.md
│   │       │   ├── status.md
│   │       │   └── context/
│   │       │
│   │       └── shopping-cart/
│   │           ├── requirements.md
│   │           ├── design.md
│   │           ├── tasks.md
│   │           ├── dependencies.md
│   │           ├── status.md
│   │           └── context/
│   │
│   ├── v1.1-enhanced/
│   │   ├── requirements.md
│   │   ├── design.md
│   │   ├── tasks.md
│   │   ├── dependencies.md
│   │   ├── rollup.md
│   │   └── features/
│   │       ├── advanced-search/
│   │       ├── recommendations/
│   │       └── reviews-ratings/
│   │
│   └── v2.0-enterprise/
│       ├── requirements.md
│       ├── design.md
│       ├── tasks.md
│       ├── dependencies.md
│       ├── rollup.md
│       └── features/
│           ├── multi-tenant/
│           ├── advanced-analytics/
│           └── api-marketplace/
```

### Requirement ID Scheme

**Format**: `[Level]-[Number].[Subnumber]`

**Examples**:

- `P-1.1` = Project requirement 1.1
- `M1-1.1` = Milestone 1, requirement 1.1
- `F-1.1` = Feature requirement 1.1

**Full Traceability**:

```
P-1.1 (Project: User must authenticate)
  └─ M1-1.1 (MVP: Basic authentication)
      └─ F-1.1 (Feature: Password-based login)
          └─ Task 2.1 (Implement password hashing)
```

## Tools and Automation

### Recommended Tools

1. **Dependency Visualization**
   - Mermaid diagrams in markdown
   - GraphViz for complex dependencies
   - PlantUML for UML diagrams

2. **Status Tracking**
   - Markdown tables (simple, version-controlled)
   - YAML frontmatter for metadata
   - JSON for machine-readable status

3. **Rollup Automation**
   - Custom scripts to aggregate status
   - Git hooks to update rollups on commit
   - CI/CD integration for validation

### Sample Automation Script

**Purpose**: Auto-update milestone rollup from feature statuses

```bash
#!/bin/bash
# update-milestone-rollup.sh

MILESTONE_DIR="specs/project/milestones/v1.0-mvp"
FEATURES_DIR="$MILESTONE_DIR/features"
ROLLUP_FILE="$MILESTONE_DIR/rollup.md"

# Extract progress from each feature status.md
total_progress=0
feature_count=0

for feature in "$FEATURES_DIR"/*; do
  if [ -f "$feature/status.md" ]; then
    # Extract progress percentage
    progress=$(grep "Overall:" "$feature/status.md" | grep -oP '\d+%' | tr -d '%')
    total_progress=$((total_progress + progress))
    feature_count=$((feature_count + 1))
  fi
done

# Calculate average
if [ $feature_count -gt 0 ]; then
  avg_progress=$((total_progress / feature_count))
  
  # Update rollup.md
  sed -i "s/## Overall Progress: [0-9]*%/## Overall Progress: ${avg_progress}%/" "$ROLLUP_FILE"
  
  echo "Updated milestone rollup: ${avg_progress}%"
fi
```

## Migration Strategy

### From Flat to Hierarchical

**Step 1**: Identify project scope

- Is this a single feature or a project with multiple features?
- Will there be multiple releases/milestones?

**Step 2**: Create hierarchy

- If single feature: Keep flat structure (see [spec-file-formats.md](spec-file-formats.md#file-structure))
- If multiple features: Create milestone structure
- If multiple milestones: Create full project hierarchy

**Step 3**: Migrate existing specs

```bash
# Move existing spec to feature level
mkdir -p specs/project/milestones/v1.0/features/feature-name
mv specs/feature-name/* specs/project/milestones/v1.0/features/feature-name/
```

**Step 4**: Create rollup files

- Add `status.md` to each feature
- Add `rollup.md` to each milestone
- Add `traceability-matrix.md` to project

**Step 5**: Establish dependencies

- Document feature dependencies
- Document milestone dependencies
- Create dependency diagrams

For basic file structures and templates, see [spec-file-formats.md](spec-file-formats.md).

## Summary

Hierarchical specification management provides:

1. **Scalability**: Handle projects of any size
2. **Traceability**: Track requirements from project to task
3. **Visibility**: Clear status at all levels
4. **Dependencies**: Explicit dependency tracking
5. **Rollup**: Automated status aggregation
6. **Flexibility**: Works for single features or complex projects

**When to use**:

- ✅ Projects with 5+ features
- ✅ Multiple milestones/releases
- ✅ Complex dependencies
- ✅ Multiple teams
- ✅ Long-term projects (6+ months)

**When not to use**:

- ❌ Single, simple features
- ❌ Proof of concepts
- ❌ Quick prototypes
- ❌ Solo developer projects
- ❌ Short-term projects (< 1 month)
