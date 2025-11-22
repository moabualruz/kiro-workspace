//! Governance and compliance system
//!
//! This module provides abstractions for workspace governance, compliance enforcement,
//! and security validation. The governance system ensures that all operations respect
//! workspace rules and compliance requirements.
//!
//! It includes two types of rules:
//! - **Governance Rules**: Mandatory rules that enforce workspace integrity and compliance
//! - **Steering Rules**: Advisory rules that guide AI behavior and workspace conventions

pub mod access_control;
pub mod access_control_manager;
pub mod audit_logger;
pub mod audit_logger_interface;
pub mod audit_test_utils;
pub mod compliance;
pub mod compliance_coordinator;
pub mod compliance_error_handler;
pub mod compliance_reporter;
pub mod compliance_reporting;
pub mod compliance_schema;
pub mod compliance_storage;
pub mod compliance_validator;
pub mod csrf_protection;
pub mod enterprise_models;
pub mod error;
pub mod evaluator;
pub mod export_engine;
pub mod feature_flag;
pub mod input_validation;
pub mod isolation;
pub mod output_encoding;
pub mod project_ranker;
pub mod rate_limiter;
pub mod registry;
pub mod remediation_tracker;
pub mod report_filter;
pub mod report_generator;
pub mod report_metadata;
pub mod rule;
pub mod security;
pub mod security_enforcer;
pub mod standards_applier_interface;
pub mod steering;
pub mod steering_engine;
pub mod steering_loader;
pub mod trend_analyzer;
pub mod unified_audit_logger;
pub mod unified_compliance_validator;
pub mod violation_detector;

#[cfg(test)]
pub mod isolation_tests;
#[cfg(test)]
pub mod rules_tests;
#[cfg(test)]
pub mod steering_tests;
#[cfg(test)]
pub mod test_fixtures;

// Re-export commonly used types
pub use error::GovernanceError;
pub use audit_logger::{AuditLoggingError, AuditLoggingResult, ComplianceAuditLogger};
pub use compliance_error_handler::{ComplianceError, ComplianceResult};
pub use report_generator::ReportGenerator;
pub use trend_analyzer::TrendAnalyzer;
pub use project_ranker::ProjectRanker;
pub use export_engine::ExportEngine;
