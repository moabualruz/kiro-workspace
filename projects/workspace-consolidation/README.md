# Workspace Consolidation Tool

A comprehensive Rust-based tool for consolidating and migrating workspace documentation into a unified canonical structure.

## Overview

This project implements the workspace consolidation feature specified in `.kiro/specs/workspace-consolidation/`. It provides systematic extraction, validation, migration, and audit capabilities for workspace content.

## Features

- **Content Extraction**: Recursively scan and extract Markdown files with topic categorization
- **Duplicate Detection**: Identify similar and conflicting content across the workspace
- **Cross-Reference Validation**: Verify alignment between requirements and implementations
- **Pattern Analysis**: Identify repeated patterns for generalization into standards
- **File Migration**: Map and migrate files to canonical folder structure
- **Link Management**: Update internal links to reflect new locations
- **Steering Updates**: Analyze and update steering documentation
- **Comprehensive Audit**: Validate consistency and completeness of consolidated content

## Building

```bash
cargo build --release
```

## Testing

Run all tests:

```bash
cargo test
```

Run specific test suite:

```bash
cargo test --test file_mapping_correctness
```

Run with output:

```bash
cargo test -- --nocapture
```

## Project Structure

```
src/
├── lib.rs                          # Library root
├── audit_report_generator.rs       # Audit report generation
├── cleanup_executor.rs             # Folder cleanup execution
├── conflict_resolver.rs            # Conflict resolution logic
├── content_rewriter.rs             # Content rewriting for consistency
├── contradiction_detector.rs       # Contradiction detection
├── coverage_analyzer.rs            # Standard coverage analysis
├── deleted_folders_documenter.rs   # Documentation of deleted folders
├── extracted_topics_documenter.rs  # Documentation of extracted topics
├── file_mapping_documenter.rs      # Documentation of file migrations
├── file_mapper.rs                  # File mapping logic
├── final_audit_report.rs           # Final audit report generation
├── folder_deleter.rs               # Folder deletion logic
├── link_updater.rs                 # Link update logic
├── link_validator.rs               # Link validation
├── migration_executor.rs           # Migration execution
├── migration_plan.rs               # Migration planning
├── organizational_needs_documenter.rs # Documentation of organizational needs
├── orphan_detector.rs              # Orphaned reference detection
├── research_findings_documenter.rs # Documentation of research findings
├── steering_analyzer.rs            # Steering file analysis
├── steering_executor.rs            # Steering update execution
├── steering_updater.rs             # Steering file updates
└── structure_validator.rs          # Structure validation

tests/
├── audit_report_completeness.rs
├── conflict_resolution_consistency.rs
├── content_rewriting_consistency.rs
├── cross_reference_validation.rs
├── file_mapping_correctness.rs
├── final_audit_report_completeness.rs
├── folder_cleanup_completeness.rs
├── link_update_completeness.rs
├── migration_documentation_accuracy.rs
├── new_steering_document_creation.rs
├── organizational_needs_documentation.rs
├── standard_generalization_validity.rs
└── steering_reference_accuracy.rs
```

## Test Coverage

- **Unit Tests**: 123 tests covering core functionality
- **Integration Tests**: 172 tests covering end-to-end workflows
- **Property-Based Tests**: 23 properties validating correctness guarantees
- **Total**: 295 tests with 100% pass rate

## Specification

For detailed requirements, design, and implementation plan, see:

- `.kiro/specs/workspace-consolidation/requirements.md` - Feature requirements
- `.kiro/specs/workspace-consolidation/design.md` - Technical design
- `.kiro/specs/workspace-consolidation/tasks.md` - Implementation plan

## License

Part of the Kiro workspace project.
