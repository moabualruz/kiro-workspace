# Test Extraction Analysis

## Overview

Analysis of 398 files containing embedded test code that needs to be extracted and moved to `tests/` directory.

## Summary Statistics

| Category | File Count | Test Modules | Estimated Lines |
|----------|-----------|--------------|-----------------|
| Workflow | 50+ | 50+ | 5,000+ |
| Standards | 50+ | 50+ | 4,000+ |
| Learning | 30+ | 30+ | 3,000+ |
| Protocol | 16 | 16 | 1,600+ |
| Generation | 15 | 15 | 1,500+ |
| Governance | 15 | 15 | 1,500+ |
| Metadata | 20 | 20 | 2,000+ |
| CLI | 20 | 20 | 2,000+ |
| LLM Integration | 10 | 10 | 1,000+ |
| Document Management | 11 | 11 | 1,100+ |
| Commands | 7 | 7 | 700+ |
| Core | 6 | 6 | 600+ |
| Build | 5 | 5 | 500+ |
| Storage | 4 | 4 | 400+ |
| Telemetry | 5 | 5 | 500+ |
| Testing | 9 | 9 | 900+ |
| Migration | 3 | 3 | 300+ |
| MCP | 2 | 2 | 200+ |
| **TOTAL** | **398** | **398** | **~27,000+** |

## Detailed Breakdown by Module

### Workflow Module (50+ files)

**Files with tests:**

- validation_phase.rs
- validation_engine.rs
- validation.rs
- transaction_log.rs
- template_integrity_monitor.rs
- sync_engine.rs
- state.rs
- source_identification.rs
- snapshot_validation.rs
- snapshot_storage.rs
- snapshot_rollback.rs
- safe_regeneration.rs
- rule_conflict_detector.rs
- regeneration.rs
- refinement_phase.rs (2 test modules)
- recovery.rs
- phase.rs
- persistence.rs
- operation_queue.rs
- mode_indicator.rs
- mod.rs
- migration_rollback.rs
- migration_orchestrator.rs
- migration_dashboard.rs
- metadata_consistency_monitor.rs
- message_protocol.rs
- manual_rollback.rs
- issue_tracking.rs
- integrity.rs
- hybrid_mode.rs
- health_dashboard.rs
- health_check.rs
- glossary_extractor.rs
- fallback_manager.rs
- event_proposal_generator.rs
- error.rs
- entity_proposal_generator.rs
- engine.rs
- domain_discovery_session.rs
- domain_discovery.rs
- disagreement_resolution.rs
- correction_propagation.rs
- context_validator.rs
- context_loader.rs
- context_applier.rs
- context.rs
- connectivity_monitor.rs
- conflict_resolver.rs
- conflict_detector.rs

**Estimated test code: 5,000+ lines**

### Standards Module (50+ files)

**Files with tests:**

- All 50+ files in standards/ and standards/exception_management/

**Estimated test code: 4,000+ lines**

### Learning Module (30+ files)

**Files with tests:**

- All files in learning/improvement_proposals/
- All files in learning/pattern_extraction/
- Core learning files

**Estimated test code: 3,000+ lines**

### Protocol Module (16 files)

**Files with tests:**

- confidence.rs
- config.rs
- coordinator.rs
- disagreement.rs
- error.rs
- examples.rs
- fallback.rs
- handlers.rs
- integration.rs
- llm_health_check.rs
- llm_output_validation.rs
- llm_refinement_handler.rs
- logger.rs
- low_confidence_handler.rs
- metrics.rs
- router.rs
- schemas.rs
- timeout.rs
- types.rs
- validation_error.rs
- validator.rs

**Estimated test code: 1,600+ lines**

### Generation Module (15 files)

**Files with tests:**

- boilerplate_loader.rs
- boilerplate_registry.rs
- boilerplate.rs
- cache.rs
- conflict_resolver.rs
- crud_generator.rs
- graphql_generator.rs
- llm_refinement_integration.rs
- migration_generator.rs
- mode2_executor.rs
- mode2_sandbox.rs
- mode2_validation.rs
- orchestrator.rs
- precedence.rs
- registry.rs
- renderer.rs
- spec_generator.rs
- standards_integration.rs
- standards_validation_integration.rs
- standards_validation_metrics.rs
- standards_validation_pipeline.rs
- standards_workflow_integration.rs
- template_activation.rs
- template_validator.rs
- template.rs

**Estimated test code: 1,500+ lines**

### Governance Module (15 files)

**Files with tests:**

- access_control_manager.rs
- access_control.rs
- audit_logger.rs
- compliance_coordinator.rs
- compliance_error_handler.rs
- compliance_reporter.rs
- compliance_reporting.rs
- compliance_schema.rs
- compliance_storage.rs
- compliance_validator.rs
- compliance.rs
- evaluator.rs
- export_engine.rs
- feature_flag.rs
- isolation.rs
- mod.rs
- project_ranker.rs
- registry.rs
- remediation_tracker.rs
- report_filter.rs
- report_generator.rs
- report_metadata.rs
- rule.rs
- security_enforcer.rs
- security.rs
- steering_engine.rs
- steering_loader.rs
- steering.rs
- trend_analyzer.rs

**Estimated test code: 1,500+ lines**

### Metadata Module (20 files)

**Files with tests:**

- atomic_manager.rs
- audit_trail.rs
- backup_scheduler.rs
- backup_verification.rs
- collaboration_audit_trail.rs
- concurrent_update_handler.rs
- feature_reservation.rs
- file_store.rs
- merge_conflict_resolver.rs
- project_archival_manager.rs
- project_archival.rs
- project_lifecycle_manager.rs
- project_lifecycle.rs
- project_store.rs
- recovery_procedures.rs
- scheduled_operations_executor.rs
- schema.rs
- sync_engine.rs
- sync.rs
- time_constraints.rs
- transaction.rs
- upgrade_backup.rs
- upgrade_manager.rs
- upgrade_migration.rs
- upgrade_validation.rs
- workspace_versioning.rs

**Estimated test code: 2,000+ lines**

### CLI Module (20 files)

**Files with tests:**

- backward_compat.rs
- completion_command.rs
- completion.rs
- compliance_commands.rs
- error_command.rs
- error.rs
- help_command.rs
- help.rs
- integration.rs
- parser.rs
- prompts.rs
- registry.rs
- router.rs
- interactive/command_wrapper.rs
- interactive/error_handler.rs
- interactive/errors.rs
- interactive/help_integration.rs
- interactive/loader.rs
- interactive/mod.rs
- interactive/models.rs
- interactive/orchestrator.rs
- interactive/progress_engine.rs
- interactive/prompt_engine.rs
- interactive/summary_engine.rs
- interactive/validation_engine.rs
- interactive/workflow_registry.rs

**Estimated test code: 2,000+ lines**

### LLM Integration Module (10 files)

**Files with tests:**

- api.rs
- config_manager.rs
- config.rs
- error.rs
- executor.rs
- models.rs
- clients/lm_studio.rs
- clients/mock.rs
- clients/ollama.rs
- feedback/callback.rs
- feedback/cli.rs
- feedback/logging.rs
- feedback_impl/callback.rs
- feedback_impl/cli.rs
- feedback_impl/logging.rs
- validators/breaking_changes.rs
- validators/default.rs
- validators/syntax.rs

**Estimated test code: 1,000+ lines**

### Document Management Module (11 files)

**Files with tests:**

- access_control.rs
- audit_security.rs
- audit.rs
- encryption.rs
- error.rs
- fallback_context.rs
- generation_context.rs
- generation_reporting.rs
- health.rs
- lifecycle.rs
- logging.rs
- metadata_manager.rs
- metrics.rs
- mod.rs
- models.rs
- query.rs
- service.rs
- storage.rs
- validator.rs

**Estimated test code: 1,100+ lines**

### Commands Module (7 files)

**Files with tests:**

- archival.rs
- document.rs
- entity.rs
- learning.rs
- migrate.rs
- portability.rs
- project.rs
- snapshot.rs
- spec.rs
- standards_cli.rs
- dataset_builder/classifier.rs
- dataset_builder/config.rs
- dataset_builder/error.rs
- dataset_builder/models.rs
- dataset_builder/scanner.rs
- dataset_builder/writer.rs

**Estimated test code: 700+ lines**

### Core Module (6 files)

**Files with tests:**

- identity.rs
- initialization.rs
- mod.rs
- namespace.rs
- versioning.rs

**Estimated test code: 600+ lines**

### Build Module (5 files)

**Files with tests:**

- executor.rs
- metrics.rs
- report.rs
- reproducible.rs
- storage.rs

**Estimated test code: 500+ lines**

### Storage Module (4 files)

**Files with tests:**

- audit_log.rs
- backup.rs
- filesystem.rs
- portability.rs

**Estimated test code: 400+ lines**

### Telemetry Module (5 files)

**Files with tests:**

- aggregator.rs
- collector.rs
- metrics.rs
- privacy.rs
- reporter.rs

**Estimated test code: 500+ lines**

### Testing Module (9 files)

**Files with tests:**

- approval_history.rs
- error.rs
- fs_snapshot_optimized.rs
- fs_snapshot.rs
- normalization.rs
- snapshot_cache.rs
- snapshot_size_reporter.rs
- snapshot.rs
- validation.rs

**Estimated test code: 900+ lines**

### Migration Module (3 files)

**Files with tests:**

- analyzer.rs
- config_migration.rs
- detection.rs
- domain_extractor.rs

**Estimated test code: 300+ lines**

### MCP Module (2 files)

**Files with tests:**

- tool_definitions.rs
- validation.rs

**Estimated test code: 200+ lines**

## Extraction Strategy

### Automated Extraction

Create a Rust script that:

1. Parses each `.rs` file
2. Identifies `#[cfg(test)]` blocks
3. Extracts test module code
4. Creates corresponding test file in `tests/`
5. Removes test block from source file
6. Updates imports automatically

### Manual Review

After automated extraction:

1. Verify all tests compile
2. Verify all tests pass
3. Check for any import issues
4. Ensure test organization is logical

## Expected Outcomes

### Before Refactoring

- 398 files with embedded test code
- ~27,000+ lines of test code mixed with production code
- Larger binary size
- Unclear separation of concerns

### After Refactoring

- 398 production files (clean, test-free)
- 398+ test files in `tests/` directory
- Smaller binary size (test code not compiled)
- Clear separation of production and test code
- Better IDE support and navigation
- Follows Rust best practices

## Implementation Priority

1. **High Priority**: Workflow, Standards, Learning modules (130+ files)
2. **Medium Priority**: Protocol, Generation, Governance, Metadata (66 files)
3. **Low Priority**: CLI, LLM, Document Management, Commands (48 files)
4. **Maintenance**: Core, Build, Storage, Telemetry, Testing, Migration, MCP (34 files)

## Risks and Mitigations

| Risk | Mitigation |
|------|-----------|
| Breaking test imports | Automated script with verification |
| Lost test coverage | Run full test suite after extraction |
| Compilation errors | Incremental extraction with testing |
| Performance regression | Benchmark before and after |
| CI/CD pipeline issues | Update test discovery paths |

## Timeline Estimate

- **Automated Extraction**: 2-4 hours
- **Verification & Fixes**: 4-6 hours
- **CI/CD Updates**: 1-2 hours
- **Documentation**: 1 hour

**Total: 8-13 hours**
