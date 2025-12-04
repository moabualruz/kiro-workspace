# Ricecoder Domain-Specific Agents - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 3)

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Domain-Specific Agents module provides specialized agents for different domains (web, backend, DevOps) with domain expertise and best practices.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                 Domain Agent Manager                         │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Domain    │  │   Agent     │  │    Knowledge        │ │
│  │  Registry   │  │   Factory   │  │    Base             │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│                    Domain Agents                             │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌──────────┐ │
│  │  Web   │ │Backend │ │ DevOps │ │Database│ │  Mobile  │ │
│  │ Agent  │ │ Agent  │ │ Agent  │ │ Agent  │ │  Agent   │ │
│  └────────┘ └────────┘ └────────┘ └────────┘ └──────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### DomainAgentManager - Central coordinator
### DomainRegistry - Registers domain agents
### AgentFactory - Creates domain agents
### KnowledgeBase - Domain knowledge storage

### Domain Agents
- WebAgent - Frontend/web development
- BackendAgent - Backend/API development
- DevOpsAgent - Infrastructure/deployment
- DatabaseAgent - Database design/optimization
- MobileAgent - Mobile app development

## Data Models

```rust
pub struct DomainAgent {
    pub id: String,
    pub domain: Domain,
    pub capabilities: Vec<DomainCapability>,
    pub knowledge: DomainKnowledge,
}

pub enum Domain {
    Web,
    Backend,
    DevOps,
    Database,
    Mobile,
    Custom(String),
}

pub struct DomainCapability {
    pub name: String,
    pub description: String,
    pub patterns: Vec<Pattern>,
}

pub struct DomainKnowledge {
    pub best_practices: Vec<BestPractice>,
    pub patterns: Vec<Pattern>,
    pub anti_patterns: Vec<AntiPattern>,
}
```

## Correctness Properties

### Property 1: Domain Detection Accuracy
*For any* project, the correct domain agent SHALL be selected.
**Validates: Requirements 1.1, 1.2**

### Property 2: Knowledge Application Relevance
*For any* domain task, applied knowledge SHALL be relevant to the domain.
**Validates: Requirements 2.1, 2.2**

---

## Dependencies

- `ricecoder-agents` - Agent framework
- `ricecoder-research` - Project analysis
