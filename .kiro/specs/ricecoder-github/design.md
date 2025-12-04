# Ricecoder GitHub Integration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Post-MVP (Phase 2)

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

The GitHub Integration module provides automated PR creation, issue assignment, and GitHub Actions integration for autonomous coding workflows.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                   GitHub Manager                             │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    PR       │  │   Issue     │  │    Actions          │ │
│  │   Manager   │  │   Manager   │  │    Integration      │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Review    │  │   Branch    │  │    Webhook          │ │
│  │   Handler   │  │   Manager   │  │    Handler          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### GitHubManager - Central coordinator
### PrManager - Creates and manages PRs
### IssueManager - Handles issue assignment
### ActionsIntegration - Integrates with GitHub Actions
### ReviewHandler - Handles PR reviews
### BranchManager - Manages branches
### WebhookHandler - Handles GitHub webhooks

## Data Models

```rust
pub struct PullRequest {
    pub id: String,
    pub title: String,
    pub description: String,
    pub branch: String,
    pub base: String,
    pub status: PrStatus,
    pub files: Vec<FileChange>,
}

pub struct Issue {
    pub id: String,
    pub title: String,
    pub body: String,
    pub labels: Vec<String>,
    pub assignees: Vec<String>,
    pub status: IssueStatus,
}

pub enum PrStatus { Draft, Open, Merged, Closed }
pub enum IssueStatus { Open, InProgress, Closed }
```

## Correctness Properties

### Property 1: PR Creation Integrity
*For any* PR creation, all specified files SHALL be included in the PR.
**Validates: Requirements 1.1, 1.2**

### Property 2: Issue Assignment Consistency
*For any* issue assignment, the assignee SHALL be notified.
**Validates: Requirements 2.1, 2.2**

---

## Dependencies

- `octocrab` - GitHub API client
- `ricecoder-files` - File operations
