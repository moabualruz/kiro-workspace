# Ricecoder Research System - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The Research System analyzes project context, understands architectural intent, and provides context-aware assistance. Implements research-first development methodology.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                   Research Manager                           │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Project    │  │ Codebase    │  │    Architectural    │ │
│  │  Analyzer   │  │  Scanner    │  │    Intent Tracker   │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Pattern    │  │  Context    │  │    Dependency       │ │
│  │  Detector   │  │  Builder    │  │    Analyzer         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### ResearchManager
- Central coordinator for research operations
- Manages analysis lifecycle
- Caches research results

### ProjectAnalyzer
- Analyzes project structure
- Detects project type
- Identifies frameworks and tools

### CodebaseScanner
- Scans source files
- Extracts symbols and references
- Builds code graph

### ArchitecturalIntentTracker
- Tracks architectural decisions
- Understands design patterns
- Monitors evolution

### PatternDetector
- Detects coding patterns
- Identifies conventions
- Suggests improvements

### ContextBuilder
- Builds context for AI
- Prioritizes relevant files
- Manages context window

### DependencyAnalyzer
- Analyzes dependencies
- Detects version conflicts
- Suggests updates

## Data Models

```rust
pub struct ProjectContext {
    pub project_type: ProjectType,
    pub languages: Vec<Language>,
    pub frameworks: Vec<Framework>,
    pub structure: ProjectStructure,
    pub patterns: Vec<DetectedPattern>,
    pub dependencies: Vec<Dependency>,
    pub architectural_intent: ArchitecturalIntent,
}

pub enum ProjectType {
    Library,
    Application,
    Service,
    Monorepo,
    Unknown,
}

pub struct ProjectStructure {
    pub root: PathBuf,
    pub source_dirs: Vec<PathBuf>,
    pub test_dirs: Vec<PathBuf>,
    pub config_files: Vec<PathBuf>,
    pub entry_points: Vec<PathBuf>,
}

pub struct DetectedPattern {
    pub name: String,
    pub category: PatternCategory,
    pub confidence: f32,
    pub locations: Vec<PathBuf>,
    pub description: String,
}

pub enum PatternCategory {
    Architectural,
    Design,
    Coding,
    Testing,
    Configuration,
}

pub struct ArchitecturalIntent {
    pub style: ArchitecturalStyle,
    pub principles: Vec<String>,
    pub constraints: Vec<String>,
    pub decisions: Vec<ArchitecturalDecision>,
}

pub enum ArchitecturalStyle {
    Layered,
    Microservices,
    EventDriven,
    Monolithic,
    Serverless,
    Unknown,
}

pub struct ArchitecturalDecision {
    pub id: String,
    pub title: String,
    pub context: String,
    pub decision: String,
    pub consequences: Vec<String>,
    pub date: DateTime<Utc>,
}

pub struct CodeContext {
    pub files: Vec<FileContext>,
    pub symbols: Vec<Symbol>,
    pub references: Vec<Reference>,
    pub total_tokens: usize,
}

pub struct FileContext {
    pub path: PathBuf,
    pub relevance: f32,
    pub summary: Option<String>,
    pub content: Option<String>,
}
```

## Research Process

```rust
impl ResearchManager {
    pub async fn analyze_project(&self, root: &Path) -> Result<ProjectContext, ResearchError> {
        // 1. Detect project type
        let project_type = self.project_analyzer.detect_type(root)?;
        
        // 2. Scan codebase
        let scan_result = self.codebase_scanner.scan(root)?;
        
        // 3. Detect patterns
        let patterns = self.pattern_detector.detect(&scan_result)?;
        
        // 4. Analyze dependencies
        let dependencies = self.dependency_analyzer.analyze(root)?;
        
        // 5. Track architectural intent
        let intent = self.intent_tracker.analyze(&scan_result, &patterns)?;
        
        // 6. Build context
        Ok(ProjectContext {
            project_type,
            languages: scan_result.languages,
            frameworks: scan_result.frameworks,
            structure: scan_result.structure,
            patterns,
            dependencies,
            architectural_intent: intent,
        })
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Project Type Detection Consistency
*For any* project, analyzing the same project multiple times SHALL produce the same project type.
**Validates: Requirements 1.1, 1.2**

### Property 2: Pattern Detection Stability
*For any* codebase, pattern detection SHALL produce consistent results for unchanged code.
**Validates: Requirements 2.1, 2.2**

### Property 3: Context Relevance Ordering
*For any* query, context files SHALL be ordered by relevance with most relevant first.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ResearchError {
    #[error("Project not found: {0}")]
    ProjectNotFound(PathBuf),
    
    #[error("Scan failed: {0}")]
    ScanFailed(String),
    
    #[error("Analysis failed: {0}")]
    AnalysisFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

## Testing Strategy

### Unit Tests
- Project type detection tests
- Pattern detection tests
- Context building tests

### Property-Based Tests
- Project type detection consistency
- Pattern detection stability
- Context relevance ordering

### Integration Tests
- Full project analysis
- Real codebase scanning

---

## Dependencies

- `walkdir` - Directory traversal
- `tree-sitter` - Code parsing
- `ignore` - Gitignore support
- `rayon` - Parallel processing
