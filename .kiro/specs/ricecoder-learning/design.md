# Ricecoder Learning System - Design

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

The Learning System captures patterns from user decisions, promotes rules from project to global scope, and tracks architectural intent evolution.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                   Learning Manager                           │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Pattern   │  │    Rule     │  │    Intent           │ │
│  │   Capturer  │  │   Promoter  │  │    Tracker          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Decision   │  │   Feedback  │  │    Analytics        │ │
│  │   Logger    │  │   Collector │  │    Engine           │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### LearningManager - Central coordinator
### PatternCapturer - Captures coding patterns from decisions
### RulePromoter - Promotes rules from project to global
### IntentTracker - Tracks architectural intent evolution
### DecisionLogger - Logs user decisions
### FeedbackCollector - Collects user feedback
### AnalyticsEngine - Analyzes patterns and trends

## Data Models

```rust
pub struct LearnedPattern {
    pub id: String,
    pub pattern_type: PatternType,
    pub description: String,
    pub examples: Vec<Example>,
    pub confidence: f32,
    pub occurrences: usize,
}

pub struct Rule {
    pub id: String,
    pub scope: RuleScope,
    pub pattern: String,
    pub action: String,
    pub source: RuleSource,
}

pub enum RuleScope { Project, Global }
pub enum RuleSource { Learned, Manual, Promoted }
```

## Correctness Properties

### Property 1: Pattern Capture Accuracy
*For any* repeated user decision, the system SHALL capture it as a pattern.
**Validates: Requirements 1.1, 1.2**

### Property 2: Rule Promotion Safety
*For any* rule promotion, the rule SHALL not conflict with existing global rules.
**Validates: Requirements 2.1, 2.2**

---

## Dependencies

- `ricecoder-storage` - Rule storage
- `ricecoder-agents` - Pattern analysis
