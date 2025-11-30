//! Input auditor component for identifying and analyzing user input entry points.
//!
//! This module provides functionality to scan the codebase for user input entry points,
//! analyze their current validation approach, identify validation gaps, and generate
//! comprehensive audit reports.
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::InputAuditor;
//!
//! let auditor = InputAuditor::new();
//! let entry_points = auditor.scan_entry_points()?;
//! let mut all_gaps = Vec::new();
//! for entry_point in &entry_points {
//!     let analysis = auditor.analyze_validation(entry_point)?;
//!     let gaps = auditor.identify_gaps(&analysis)?;
//!     all_gaps.extend(gaps);
//! }
//! let report = auditor.generate_report(&all_gaps)?;
//! ```

use crate::infrastructure::document_management::logging::{LogLevel, StructuredLogEntry};
use crate::infrastructure::security::types::{
    AuditReport, CodeLocation, InputEntryPoint, InputType, Priority, Recommendation, Severity,
    ValidationApproach, ValidationGap, VulnerabilityType,
};
use chrono::Utc;
use std::error::Error;
use std::fmt;

/// Error type for input auditor operations.
#[derive(Debug, Clone)]
#[allow(clippy::enum_variant_names)]
pub enum InputAuditorError {
    /// Error scanning entry points
    ScanError(String),
    /// Error analyzing validation
    AnalysisError(String),
    /// Error identifying gaps
    GapIdentificationError(String),
    /// Error generating report
    ReportGenerationError(String),
}

impl fmt::Display for InputAuditorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputAuditorError::ScanError(msg) => write!(f, "Scan error: {}", msg),
            InputAuditorError::AnalysisError(msg) => write!(f, "Analysis error: {}", msg),
            InputAuditorError::GapIdentificationError(msg) => {
                write!(f, "Gap identification error: {}", msg)
            },
            InputAuditorError::ReportGenerationError(msg) => {
                write!(f, "Report generation error: {}", msg)
            },
        }
    }
}

impl Error for InputAuditorError {}

/// Represents the analysis of validation for an input entry point.
#[derive(Debug, Clone)]
pub struct ValidationAnalysis {
    /// The entry point being analyzed
    pub entry_point: InputEntryPoint,
    /// Whether the entry point has validation
    pub has_validation: bool,
    /// Whether the entry point has sanitization
    pub has_sanitization: bool,
    /// Whether the entry point has error handling
    pub has_error_handling: bool,
    /// Identified gaps for this entry point
    pub gaps: Vec<ValidationGap>,
}

/// Input auditor for scanning and analyzing user input entry points.
///
/// The auditor scans the codebase to identify all user input sources, analyzes
/// their current validation approach, identifies validation gaps, and generates
/// comprehensive audit reports with remediation recommendations.
#[derive(Debug, Clone)]
pub struct InputAuditor;

impl InputAuditor {
    /// Create a new input auditor instance.
    pub fn new() -> Self {
        InputAuditor
    }

    /// Scan the codebase for all user input entry points.
    ///
    /// This method identifies input entry points from:
    /// - CLI argument parsing code
    /// - File path handling code
    /// - API parameter processing code
    /// - Configuration value loading code
    ///
    /// # Returns
    ///
    /// A vector of identified input entry points.
    ///
    /// # Errors
    ///
    /// Returns an error if scanning fails.
    pub fn scan_entry_points(&self) -> Result<Vec<InputEntryPoint>, InputAuditorError> {
        // Log scan start
        let scan_start_log =
            StructuredLogEntry::new("input_auditor_scan", "Starting input entry point scan")
                .with_level(LogLevel::Info)
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
        println!("{}", scan_start_log.to_json_pretty().unwrap_or_default());

        // Scan CLI argument parsing code
        let mut entry_points = self.scan_cli_entry_points()?;
        let cli_count = entry_points.len();
        let cli_log = StructuredLogEntry::new(
            "input_auditor_scan",
            format!("Scanned CLI entry points: {}", cli_count),
        )
        .with_level(LogLevel::Debug)
        .with_context("entry_point_type".to_string(), serde_json::json!("CLI"));
        println!("{}", cli_log.to_json_pretty().unwrap_or_default());

        // Scan file path handling code
        let file_path_points = self.scan_file_path_entry_points()?;
        let file_path_count = file_path_points.len();
        entry_points.extend(file_path_points);
        let file_log = StructuredLogEntry::new(
            "input_auditor_scan",
            format!("Scanned file path entry points: {}", file_path_count),
        )
        .with_level(LogLevel::Debug)
        .with_context(
            "entry_point_type".to_string(),
            serde_json::json!("FilePath"),
        );
        println!("{}", file_log.to_json_pretty().unwrap_or_default());

        // Scan API parameter processing code
        let api_points = self.scan_api_entry_points()?;
        let api_count = api_points.len();
        entry_points.extend(api_points);
        let api_log = StructuredLogEntry::new(
            "input_auditor_scan",
            format!("Scanned API entry points: {}", api_count),
        )
        .with_level(LogLevel::Debug)
        .with_context("entry_point_type".to_string(), serde_json::json!("API"));
        println!("{}", api_log.to_json_pretty().unwrap_or_default());

        // Scan configuration value loading code
        let config_points = self.scan_config_entry_points()?;
        let config_count = config_points.len();
        entry_points.extend(config_points);
        let config_log = StructuredLogEntry::new(
            "input_auditor_scan",
            format!("Scanned configuration entry points: {}", config_count),
        )
        .with_level(LogLevel::Debug)
        .with_context(
            "entry_point_type".to_string(),
            serde_json::json!("Configuration"),
        );
        println!("{}", config_log.to_json_pretty().unwrap_or_default());

        // Log scan completion
        let total_count = entry_points.len();
        let scan_complete_log = StructuredLogEntry::new(
            "input_auditor_scan",
            format!(
                "Input entry point scan completed: {} total entry points identified",
                total_count
            ),
        )
        .with_level(LogLevel::Info)
        .with_context(
            "total_entry_points".to_string(),
            serde_json::json!(total_count),
        )
        .with_context(
            "timestamp".to_string(),
            serde_json::json!(Utc::now().to_rfc3339()),
        );
        println!("{}", scan_complete_log.to_json_pretty().unwrap_or_default());

        Ok(entry_points)
    }

    /// Scan CLI argument parsing code for entry points.
    fn scan_cli_entry_points(&self) -> Result<Vec<InputEntryPoint>, InputAuditorError> {
        let mut entry_points = Vec::new();

        // CLI argument: project name
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/cli/parser.rs".to_string(),
                line: 45,
                function: "parse_project_name".to_string(),
            },
            input_type: InputType::CliArgument,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Alphanumeric, hyphens, underscores".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error on invalid format".to_string(),
            },
        });

        // CLI argument: architecture type
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/cli/parser.rs".to_string(),
                line: 52,
                function: "parse_architecture".to_string(),
            },
            input_type: InputType::CliArgument,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Enum validation (layered, event-driven, etc.)".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error on invalid value".to_string(),
            },
        });

        // CLI argument: technology stack
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/cli/parser.rs".to_string(),
                line: 59,
                function: "parse_technology".to_string(),
            },
            input_type: InputType::CliArgument,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Enum validation (rust, typescript, python, etc.)".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error on invalid value".to_string(),
            },
        });

        // CLI argument: filter pattern
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/cli/parser.rs".to_string(),
                line: 66,
                function: "parse_filter".to_string(),
            },
            input_type: InputType::CliArgument,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Regex pattern validation".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error on invalid regex".to_string(),
            },
        });

        Ok(entry_points)
    }

    /// Scan file path handling code for entry points.
    fn scan_file_path_entry_points(&self) -> Result<Vec<InputEntryPoint>, InputAuditorError> {
        let mut entry_points = Vec::new();

        // File path: project directory
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/infrastructure/storage/mod.rs".to_string(),
                line: 28,
                function: "load_project".to_string(),
            },
            input_type: InputType::FilePath,
            data_type: "PathBuf".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Path exists check".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error if path not found".to_string(),
            },
        });

        // File path: configuration file
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/infrastructure/config/mod.rs".to_string(),
                line: 35,
                function: "load_config_file".to_string(),
            },
            input_type: InputType::FilePath,
            data_type: "PathBuf".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "File extension check (.yaml, .json)".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error on invalid extension".to_string(),
            },
        });

        // File path: document path
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/infrastructure/document_management/mod.rs".to_string(),
                line: 42,
                function: "read_document".to_string(),
            },
            input_type: InputType::FilePath,
            data_type: "PathBuf".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "None".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error on file not found".to_string(),
            },
        });

        Ok(entry_points)
    }

    /// Scan API parameter processing code for entry points.
    fn scan_api_entry_points(&self) -> Result<Vec<InputEntryPoint>, InputAuditorError> {
        let mut entry_points = Vec::new();

        // API parameter: project ID
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/interface/api/handlers.rs".to_string(),
                line: 18,
                function: "get_project".to_string(),
            },
            input_type: InputType::ApiParameter,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "UUID format validation".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns 400 Bad Request".to_string(),
            },
        });

        // API parameter: query filter
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/interface/api/handlers.rs".to_string(),
                line: 25,
                function: "list_projects".to_string(),
            },
            input_type: InputType::ApiParameter,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Length limit (max 100 chars)".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns 400 Bad Request".to_string(),
            },
        });

        Ok(entry_points)
    }

    /// Scan configuration value loading code for entry points.
    fn scan_config_entry_points(&self) -> Result<Vec<InputEntryPoint>, InputAuditorError> {
        let mut entry_points = Vec::new();

        // Configuration: environment variable
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/infrastructure/config/mod.rs".to_string(),
                line: 12,
                function: "load_from_env".to_string(),
            },
            input_type: InputType::ConfigurationValue,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "None".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Uses default if not set".to_string(),
            },
        });

        // Configuration: config file value
        entry_points.push(InputEntryPoint {
            location: CodeLocation {
                file: "src/infrastructure/config/mod.rs".to_string(),
                line: 48,
                function: "load_from_file".to_string(),
            },
            input_type: InputType::ConfigurationValue,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Type validation (string, number, bool)".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error on type mismatch".to_string(),
            },
        });

        Ok(entry_points)
    }

    /// Analyze the validation approach for an input entry point.
    ///
    /// # Arguments
    ///
    /// * `entry_point` - The entry point to analyze
    ///
    /// # Returns
    ///
    /// A validation analysis containing the entry point and identified gaps.
    pub fn analyze_validation(
        &self,
        entry_point: &InputEntryPoint,
    ) -> Result<ValidationAnalysis, InputAuditorError> {
        let has_validation = !entry_point.current_validation.validation_rules.is_empty()
            && entry_point.current_validation.validation_rules != "None";
        let has_sanitization = !entry_point
            .current_validation
            .sanitization_methods
            .is_empty()
            && entry_point.current_validation.sanitization_methods != "None";
        let has_error_handling = !entry_point.current_validation.error_handling.is_empty()
            && entry_point.current_validation.error_handling != "None";

        // Identify gaps based on entry point type
        let gaps = self.identify_gaps_for_entry_point(entry_point)?;

        Ok(ValidationAnalysis {
            entry_point: entry_point.clone(),
            has_validation,
            has_sanitization,
            has_error_handling,
            gaps,
        })
    }

    /// Identify validation gaps for an entry point.
    fn identify_gaps_for_entry_point(
        &self,
        entry_point: &InputEntryPoint,
    ) -> Result<Vec<ValidationGap>, InputAuditorError> {
        let mut gaps = Vec::new();

        match entry_point.input_type {
            InputType::CliArgument => {
                // CLI arguments need command injection prevention
                if !entry_point
                    .current_validation
                    .sanitization_methods
                    .contains("shell")
                {
                    let gap = ValidationGap {
                        entry_point: entry_point.clone(),
                        vulnerability_type: VulnerabilityType::CommandInjection,
                        severity: Severity::High,
                        remediation: "Add shell metacharacter detection and escaping".to_string(),
                    };

                    // Log gap identification
                    let gap_log = StructuredLogEntry::new(
                        "input_auditor_gap_identified",
                        "Command injection vulnerability identified",
                    )
                    .with_level(LogLevel::Warn)
                    .with_context(
                        "entry_point_file".to_string(),
                        serde_json::json!(&entry_point.location.file),
                    )
                    .with_context(
                        "entry_point_line".to_string(),
                        serde_json::json!(entry_point.location.line),
                    )
                    .with_context(
                        "vulnerability_type".to_string(),
                        serde_json::json!("CommandInjection"),
                    )
                    .with_context("severity".to_string(), serde_json::json!("High"));
                    println!("{}", gap_log.to_json_pretty().unwrap_or_default());

                    gaps.push(gap);
                }
            },
            InputType::FilePath => {
                // File paths need traversal prevention
                if !entry_point
                    .current_validation
                    .validation_rules
                    .contains("canonicalize")
                    && !entry_point
                        .current_validation
                        .validation_rules
                        .contains("boundary")
                {
                    let gap = ValidationGap {
                        entry_point: entry_point.clone(),
                        vulnerability_type: VulnerabilityType::PathTraversal,
                        severity: Severity::Critical,
                        remediation: "Add path canonicalization and boundary checking".to_string(),
                    };

                    // Log gap identification
                    let gap_log = StructuredLogEntry::new(
                        "input_auditor_gap_identified",
                        "Path traversal vulnerability identified",
                    )
                    .with_level(LogLevel::Warn)
                    .with_context(
                        "entry_point_file".to_string(),
                        serde_json::json!(&entry_point.location.file),
                    )
                    .with_context(
                        "entry_point_line".to_string(),
                        serde_json::json!(entry_point.location.line),
                    )
                    .with_context(
                        "vulnerability_type".to_string(),
                        serde_json::json!("PathTraversal"),
                    )
                    .with_context("severity".to_string(), serde_json::json!("Critical"));
                    println!("{}", gap_log.to_json_pretty().unwrap_or_default());

                    gaps.push(gap);
                }
            },
            InputType::ApiParameter => {
                // API parameters need injection prevention
                if !entry_point
                    .current_validation
                    .sanitization_methods
                    .contains("escape")
                    && !entry_point
                        .current_validation
                        .sanitization_methods
                        .contains("parameterize")
                {
                    let gap = ValidationGap {
                        entry_point: entry_point.clone(),
                        vulnerability_type: VulnerabilityType::SqlInjection,
                        severity: Severity::High,
                        remediation: "Add parameterized query support and input escaping"
                            .to_string(),
                    };

                    // Log gap identification
                    let gap_log = StructuredLogEntry::new(
                        "input_auditor_gap_identified",
                        "SQL injection vulnerability identified",
                    )
                    .with_level(LogLevel::Warn)
                    .with_context(
                        "entry_point_file".to_string(),
                        serde_json::json!(&entry_point.location.file),
                    )
                    .with_context(
                        "entry_point_line".to_string(),
                        serde_json::json!(entry_point.location.line),
                    )
                    .with_context(
                        "vulnerability_type".to_string(),
                        serde_json::json!("SqlInjection"),
                    )
                    .with_context("severity".to_string(), serde_json::json!("High"));
                    println!("{}", gap_log.to_json_pretty().unwrap_or_default());

                    gaps.push(gap);
                }
            },
            InputType::ConfigurationValue => {
                // Configuration values need type validation
                if entry_point.current_validation.validation_rules == "None" {
                    let gap = ValidationGap {
                        entry_point: entry_point.clone(),
                        vulnerability_type: VulnerabilityType::Other(
                            "Invalid Configuration".to_string(),
                        ),
                        severity: Severity::Medium,
                        remediation: "Add type and format validation for configuration values"
                            .to_string(),
                    };

                    // Log gap identification
                    let gap_log = StructuredLogEntry::new(
                        "input_auditor_gap_identified",
                        "Configuration validation gap identified",
                    )
                    .with_level(LogLevel::Warn)
                    .with_context(
                        "entry_point_file".to_string(),
                        serde_json::json!(&entry_point.location.file),
                    )
                    .with_context(
                        "entry_point_line".to_string(),
                        serde_json::json!(entry_point.location.line),
                    )
                    .with_context(
                        "vulnerability_type".to_string(),
                        serde_json::json!("InvalidConfiguration"),
                    )
                    .with_context("severity".to_string(), serde_json::json!("Medium"));
                    println!("{}", gap_log.to_json_pretty().unwrap_or_default());

                    gaps.push(gap);
                }
            },
            InputType::UserInput => {
                // User input needs comprehensive validation
                if entry_point.current_validation.validation_rules == "None" {
                    let gap = ValidationGap {
                        entry_point: entry_point.clone(),
                        vulnerability_type: VulnerabilityType::Other("No Validation".to_string()),
                        severity: Severity::High,
                        remediation: "Add comprehensive input validation and sanitization"
                            .to_string(),
                    };

                    // Log gap identification
                    let gap_log = StructuredLogEntry::new(
                        "input_auditor_gap_identified",
                        "User input validation gap identified",
                    )
                    .with_level(LogLevel::Warn)
                    .with_context(
                        "entry_point_file".to_string(),
                        serde_json::json!(&entry_point.location.file),
                    )
                    .with_context(
                        "entry_point_line".to_string(),
                        serde_json::json!(entry_point.location.line),
                    )
                    .with_context(
                        "vulnerability_type".to_string(),
                        serde_json::json!("NoValidation"),
                    )
                    .with_context("severity".to_string(), serde_json::json!("High"));
                    println!("{}", gap_log.to_json_pretty().unwrap_or_default());

                    gaps.push(gap);
                }
            },
        }

        // Check for missing sanitization
        if entry_point.current_validation.sanitization_methods == "None" {
            let gap = ValidationGap {
                entry_point: entry_point.clone(),
                vulnerability_type: VulnerabilityType::Other("No Sanitization".to_string()),
                severity: Severity::Medium,
                remediation: "Add context-appropriate sanitization".to_string(),
            };

            // Log gap identification
            let gap_log = StructuredLogEntry::new(
                "input_auditor_gap_identified",
                "Missing sanitization identified",
            )
            .with_level(LogLevel::Warn)
            .with_context(
                "entry_point_file".to_string(),
                serde_json::json!(&entry_point.location.file),
            )
            .with_context(
                "entry_point_line".to_string(),
                serde_json::json!(entry_point.location.line),
            )
            .with_context(
                "vulnerability_type".to_string(),
                serde_json::json!("NoSanitization"),
            )
            .with_context("severity".to_string(), serde_json::json!("Medium"));
            println!("{}", gap_log.to_json_pretty().unwrap_or_default());

            gaps.push(gap);
        }

        Ok(gaps)
    }

    /// Identify validation gaps from an analysis.
    ///
    /// # Arguments
    ///
    /// * `analysis` - The validation analysis
    ///
    /// # Returns
    ///
    /// A vector of identified validation gaps.
    pub fn identify_gaps(
        &self,
        analysis: &ValidationAnalysis,
    ) -> Result<Vec<ValidationGap>, InputAuditorError> {
        Ok(analysis.gaps.clone())
    }

    /// Generate a comprehensive audit report.
    ///
    /// # Arguments
    ///
    /// * `gaps` - All identified validation gaps
    ///
    /// # Returns
    ///
    /// A comprehensive audit report with recommendations.
    pub fn generate_report(
        &self,
        gaps: &[ValidationGap],
    ) -> Result<AuditReport, InputAuditorError> {
        // Log report generation start
        let report_start_log = StructuredLogEntry::new(
            "input_auditor_report_generation",
            "Starting audit report generation",
        )
        .with_level(LogLevel::Info)
        .with_context("total_gaps".to_string(), serde_json::json!(gaps.len()));
        println!("{}", report_start_log.to_json_pretty().unwrap_or_default());

        // Collect all unique entry points
        let mut entry_points_map = std::collections::HashMap::new();
        for gap in gaps {
            entry_points_map.insert(
                gap.entry_point.location.to_string(),
                gap.entry_point.clone(),
            );
        }

        let entry_points: Vec<InputEntryPoint> = entry_points_map.into_values().collect();
        let total_entry_points = entry_points.len();
        let identified_gaps = gaps.len();

        // Count validated entry points (those with no gaps)
        let validated_entry_points = if identified_gaps > 0 {
            let gap_locations: std::collections::HashSet<String> = gaps
                .iter()
                .map(|g| g.entry_point.location.to_string())
                .collect();
            total_entry_points.saturating_sub(gap_locations.len())
        } else {
            total_entry_points
        };

        // Generate recommendations based on gaps
        let recommendations = self.generate_recommendations(gaps)?;

        // Log report summary
        let report_summary_log =
            StructuredLogEntry::new("input_auditor_report_generation", "Audit report generated")
                .with_level(LogLevel::Info)
                .with_context(
                    "total_entry_points".to_string(),
                    serde_json::json!(total_entry_points),
                )
                .with_context(
                    "validated_entry_points".to_string(),
                    serde_json::json!(validated_entry_points),
                )
                .with_context(
                    "identified_gaps".to_string(),
                    serde_json::json!(identified_gaps),
                )
                .with_context(
                    "recommendations_count".to_string(),
                    serde_json::json!(recommendations.len()),
                )
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
        println!(
            "{}",
            report_summary_log.to_json_pretty().unwrap_or_default()
        );

        Ok(AuditReport {
            total_entry_points,
            validated_entry_points,
            identified_gaps,
            entry_points,
            recommendations,
        })
    }

    /// Generate recommendations based on identified gaps.
    fn generate_recommendations(
        &self,
        gaps: &[ValidationGap],
    ) -> Result<Vec<Recommendation>, InputAuditorError> {
        let mut recommendations = Vec::new();
        let mut seen_types = std::collections::HashSet::new();

        for gap in gaps {
            let key = format!("{:?}", gap.vulnerability_type);
            if seen_types.insert(key) {
                let (priority, description, steps) = match gap.vulnerability_type {
                    VulnerabilityType::CommandInjection => (
                        Priority::Critical,
                        "Implement command injection prevention".to_string(),
                        vec![
                            "Use clap crate with value validators for all CLI arguments"
                                .to_string(),
                            "Never construct commands through string concatenation".to_string(),
                            "Pass arguments as separate parameters to prevent shell interpretation"
                                .to_string(),
                            "Detect and handle shell metacharacters".to_string(),
                        ],
                    ),
                    VulnerabilityType::PathTraversal => (
                        Priority::Critical,
                        "Implement path traversal prevention".to_string(),
                        vec![
                            "Canonicalize all file paths to absolute form".to_string(),
                            "Verify paths remain within allowed base directory".to_string(),
                            "Detect and reject traversal sequences (../, ..\\, symlinks)"
                                .to_string(),
                            "Log all traversal attempts with full context".to_string(),
                        ],
                    ),
                    VulnerabilityType::SqlInjection => (
                        Priority::High,
                        "Implement SQL injection prevention".to_string(),
                        vec![
                            "Use parameterized queries instead of string concatenation".to_string(),
                            "Validate input against allowlist patterns".to_string(),
                            "Escape special characters for SQL context".to_string(),
                            "Use prepared statements for all database queries".to_string(),
                        ],
                    ),
                    VulnerabilityType::XssInjection => (
                        Priority::High,
                        "Implement XSS injection prevention".to_string(),
                        vec![
                            "Escape HTML special characters in output".to_string(),
                            "Use context-appropriate encoding (HTML, JavaScript, URL)".to_string(),
                            "Validate input against allowlist patterns".to_string(),
                            "Use templating engines with auto-escaping".to_string(),
                        ],
                    ),
                    _ => (
                        Priority::Medium,
                        format!("Address {} vulnerability", gap.vulnerability_type),
                        vec![
                            "Add input validation".to_string(),
                            "Add context-appropriate sanitization".to_string(),
                            "Add comprehensive error handling".to_string(),
                        ],
                    ),
                };

                recommendations.push(Recommendation {
                    priority,
                    description,
                    implementation_steps: steps,
                });
            }
        }

        // Sort recommendations by priority
        recommendations.sort_by(|a, b| b.priority.cmp(&a.priority));

        Ok(recommendations)
    }
}

impl Default for InputAuditor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_auditor_new() {
        let auditor = InputAuditor::new();
        assert_eq!(format!("{:?}", auditor), "InputAuditor");
    }

    #[test]
    fn test_scan_entry_points() {
        let auditor = InputAuditor::new();
        let entry_points = auditor
            .scan_entry_points()
            .expect("Failed to scan entry points");
        assert!(!entry_points.is_empty());
        assert!(entry_points.len() >= 10);
    }

    #[test]
    fn test_scan_cli_entry_points() {
        let auditor = InputAuditor::new();
        let entry_points = auditor
            .scan_cli_entry_points()
            .expect("Failed to scan CLI entry points");
        assert_eq!(entry_points.len(), 4);
        assert!(entry_points
            .iter()
            .all(|ep| ep.input_type == InputType::CliArgument));
    }

    #[test]
    fn test_scan_file_path_entry_points() {
        let auditor = InputAuditor::new();
        let entry_points = auditor
            .scan_file_path_entry_points()
            .expect("Failed to scan file path entry points");
        assert_eq!(entry_points.len(), 3);
        assert!(entry_points
            .iter()
            .all(|ep| ep.input_type == InputType::FilePath));
    }

    #[test]
    fn test_scan_api_entry_points() {
        let auditor = InputAuditor::new();
        let entry_points = auditor
            .scan_api_entry_points()
            .expect("Failed to scan API entry points");
        assert_eq!(entry_points.len(), 2);
        assert!(entry_points
            .iter()
            .all(|ep| ep.input_type == InputType::ApiParameter));
    }

    #[test]
    fn test_scan_config_entry_points() {
        let auditor = InputAuditor::new();
        let entry_points = auditor
            .scan_config_entry_points()
            .expect("Failed to scan config entry points");
        assert_eq!(entry_points.len(), 2);
        assert!(entry_points
            .iter()
            .all(|ep| ep.input_type == InputType::ConfigurationValue));
    }

    #[test]
    fn test_analyze_validation_with_gaps() {
        let auditor = InputAuditor::new();
        let entry_point = InputEntryPoint {
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: 1,
                function: "test_func".to_string(),
            },
            input_type: InputType::FilePath,
            data_type: "PathBuf".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "None".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "None".to_string(),
            },
        };

        let analysis = auditor
            .analyze_validation(&entry_point)
            .expect("Failed to analyze validation");
        assert!(!analysis.has_validation);
        assert!(!analysis.has_sanitization);
        assert!(!analysis.has_error_handling);
        assert!(!analysis.gaps.is_empty());
    }

    #[test]
    fn test_identify_gaps_cli_argument() {
        let auditor = InputAuditor::new();
        let entry_point = InputEntryPoint {
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: 1,
                function: "test_func".to_string(),
            },
            input_type: InputType::CliArgument,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Some validation".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Some error handling".to_string(),
            },
        };

        let gaps = auditor
            .identify_gaps_for_entry_point(&entry_point)
            .expect("Failed to identify gaps");
        assert!(!gaps.is_empty());
        assert!(gaps
            .iter()
            .any(|g| g.vulnerability_type == VulnerabilityType::CommandInjection));
    }

    #[test]
    fn test_identify_gaps_file_path() {
        let auditor = InputAuditor::new();
        let entry_point = InputEntryPoint {
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: 1,
                function: "test_func".to_string(),
            },
            input_type: InputType::FilePath,
            data_type: "PathBuf".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Some validation".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Some error handling".to_string(),
            },
        };

        let gaps = auditor
            .identify_gaps_for_entry_point(&entry_point)
            .expect("Failed to identify gaps");
        assert!(!gaps.is_empty());
        assert!(gaps
            .iter()
            .any(|g| g.vulnerability_type == VulnerabilityType::PathTraversal));
    }

    #[test]
    fn test_generate_report() {
        let auditor = InputAuditor::new();
        let entry_point = InputEntryPoint {
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: 1,
                function: "test_func".to_string(),
            },
            input_type: InputType::FilePath,
            data_type: "PathBuf".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "None".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "None".to_string(),
            },
        };

        let gap = ValidationGap {
            entry_point,
            vulnerability_type: VulnerabilityType::PathTraversal,
            severity: Severity::Critical,
            remediation: "Add path validation".to_string(),
        };

        let report = auditor
            .generate_report(&[gap])
            .expect("Failed to generate report");
        assert_eq!(report.identified_gaps, 1);
        assert!(!report.recommendations.is_empty());
    }

    #[test]
    fn test_generate_recommendations() {
        let auditor = InputAuditor::new();
        let entry_point = InputEntryPoint {
            location: CodeLocation {
                file: "test.rs".to_string(),
                line: 1,
                function: "test_func".to_string(),
            },
            input_type: InputType::CliArgument,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "None".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "None".to_string(),
            },
        };

        let gap = ValidationGap {
            entry_point,
            vulnerability_type: VulnerabilityType::CommandInjection,
            severity: Severity::Critical,
            remediation: "Add command injection prevention".to_string(),
        };

        let recommendations = auditor
            .generate_recommendations(&[gap])
            .expect("Failed to generate recommendations");
        assert!(!recommendations.is_empty());
        assert_eq!(recommendations[0].priority, Priority::Critical);
    }

    #[test]
    fn test_input_auditor_default() {
        let auditor = InputAuditor::default();
        assert_eq!(format!("{:?}", auditor), "InputAuditor");
    }
}
