# Ricecoder Multi-Project Orchestration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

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

The Orchestration module provides workspace-level operations across multiple projects, enabling coordinated changes and cross-project analysis.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                 Orchestration Manager                        │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Workspace  │  │   Cross     │  │    Dependency       │ │
│  │   Scanner   │  │   Project   │  │    Analyzer         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Batch      │  │   Impact    │  │    Sync             │ │
│  │  Executor   │  │   Analyzer  │  │    Manager          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### OrchestrationManager - Central coordinator
### WorkspaceScanner - Scans workspace for projects
### CrossProjectAnalyzer - Analyzes cross-project dependencies
### DependencyAnalyzer - Analyzes project dependencies
### BatchExecutor - Executes operations across projects
### ImpactAnalyzer - Analyzes impact of changes
### SyncManager - Synchronizes changes across projects

## Data Models

```rust
pub struct Workspace {
    pub root: PathBuf,
    pub projects: Vec<Project>,
    pub dependencies: Vec<ProjectDependency>,
}

pub struct Project {
    pub path: PathBuf,
    pub name: String,
    pub project_type: ProjectType,
}

pub struct ProjectDependency {
    pub from: String,
    pub to: String,
    pub dependency_type: DependencyType,
}

pub enum DependencyType { Direct, Transitive, Dev }
```

## Correctness Properties

### Property 1: Workspace Discovery Completeness
*For any* workspace, all projects SHALL be discovered.
**Validates: Requirements 1.1, 1.2**

### Property 2: Dependency Graph Accuracy
*For any* workspace, the dependency graph SHALL reflect actual dependencies.
**Validates: Requirements 2.1, 2.2**

---

## Dependencies

- `ricecoder-research` - Project analysis
- `ricecoder-files` - File operations
