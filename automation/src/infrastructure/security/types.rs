//! Core types for input validation and security auditing.
//!
//! This module defines the fundamental data structures used throughout the security
//! validation system, including input entry points, validation gaps, and audit reports.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a location in the codebase where an input entry point is found.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::CodeLocation;
///
/// let location = CodeLocation {
///     file: "src/cli/parser.rs".to_string(),
///     line: 42,
///     function: "parse_project_name".to_string(),
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CodeLocation {
    /// File path relative to project root
    pub file: String,
    /// Line number in the file
    pub line: u32,
    /// Function or method name
    pub function: String,
}

impl fmt::Display for CodeLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.file, self.line, self.function)
    }
}

/// Represents the type of user input entry point.
///
/// # Variants
///
/// - `CliArgument`: Command-line argument passed to the application
/// - `FilePath`: File path provided as input
/// - `ApiParameter`: Parameter in an API request
/// - `ConfigurationValue`: Value from configuration file or environment
/// - `UserInput`: Direct user input (e.g., from stdin)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InputType {
    /// Command-line argument
    CliArgument,
    /// File path input
    FilePath,
    /// API parameter
    ApiParameter,
    /// Configuration value
    ConfigurationValue,
    /// Direct user input
    UserInput,
}

impl fmt::Display for InputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputType::CliArgument => write!(f, "CLI Argument"),
            InputType::FilePath => write!(f, "File Path"),
            InputType::ApiParameter => write!(f, "API Parameter"),
            InputType::ConfigurationValue => write!(f, "Configuration Value"),
            InputType::UserInput => write!(f, "User Input"),
        }
    }
}

/// Describes the current validation approach for an input entry point.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::ValidationApproach;
///
/// let approach = ValidationApproach {
///     validation_rules: "Alphanumeric and hyphens only".to_string(),
///     sanitization_methods: "None".to_string(),
///     error_handling: "Returns error on invalid input".to_string(),
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationApproach {
    /// Description of validation rules applied
    pub validation_rules: String,
    /// Description of sanitization methods used
    pub sanitization_methods: String,
    /// Description of error handling approach
    pub error_handling: String,
}

/// Represents a user input entry point in the codebase.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::{
///     InputEntryPoint, CodeLocation, InputType, ValidationApproach,
/// };
///
/// let entry_point = InputEntryPoint {
///     location: CodeLocation {
///         file: "src/cli/parser.rs".to_string(),
///         line: 42,
///         function: "parse_project_name".to_string(),
///     },
///     input_type: InputType::CliArgument,
///     data_type: "String".to_string(),
///     current_validation: ValidationApproach {
///         validation_rules: "Alphanumeric and hyphens".to_string(),
///         sanitization_methods: "None".to_string(),
///         error_handling: "Returns error".to_string(),
///     },
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputEntryPoint {
    /// Location in the codebase
    pub location: CodeLocation,
    /// Type of input entry point
    pub input_type: InputType,
    /// Expected data type (e.g., "String", "Path", "Integer")
    pub data_type: String,
    /// Current validation approach
    pub current_validation: ValidationApproach,
}

impl fmt::Display for InputEntryPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({}) at {}",
            self.input_type, self.data_type, self.location
        )
    }
}

/// Represents the type of vulnerability identified in an input entry point.
///
/// # Variants
///
/// - `SqlInjection`: SQL injection vulnerability
/// - `CommandInjection`: Command injection vulnerability
/// - `PathTraversal`: Directory traversal vulnerability
/// - `XssInjection`: Cross-site scripting vulnerability
/// - `BufferOverflow`: Buffer overflow vulnerability
/// - `FormatString`: Format string vulnerability
/// - `Other`: Other vulnerability type
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VulnerabilityType {
    /// SQL injection
    SqlInjection,
    /// Command injection
    CommandInjection,
    /// Path traversal / directory traversal
    PathTraversal,
    /// Cross-site scripting (XSS)
    XssInjection,
    /// Buffer overflow
    BufferOverflow,
    /// Format string
    FormatString,
    /// Other vulnerability type
    Other(String),
}

impl fmt::Display for VulnerabilityType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VulnerabilityType::SqlInjection => write!(f, "SQL Injection"),
            VulnerabilityType::CommandInjection => write!(f, "Command Injection"),
            VulnerabilityType::PathTraversal => write!(f, "Path Traversal"),
            VulnerabilityType::XssInjection => write!(f, "XSS Injection"),
            VulnerabilityType::BufferOverflow => write!(f, "Buffer Overflow"),
            VulnerabilityType::FormatString => write!(f, "Format String"),
            VulnerabilityType::Other(s) => write!(f, "Other: {}", s),
        }
    }
}

/// Represents the severity level of a validation gap or vulnerability.
///
/// # Variants
///
/// - `Critical`: Immediate action required; security breach likely
/// - `High`: Urgent action required; significant security risk
/// - `Medium`: Action required; moderate security risk
/// - `Low`: Action recommended; minor security risk
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Severity {
    /// Low severity - action recommended
    Low,
    /// Medium severity - action required
    Medium,
    /// High severity - urgent action required
    High,
    /// Critical severity - immediate action required
    Critical,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Critical => write!(f, "Critical"),
            Severity::High => write!(f, "High"),
            Severity::Medium => write!(f, "Medium"),
            Severity::Low => write!(f, "Low"),
        }
    }
}

/// Represents a validation gap or security vulnerability identified during audit.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::{
///     ValidationGap, InputEntryPoint, CodeLocation, InputType,
///     ValidationApproach, VulnerabilityType, Severity,
/// };
///
/// let gap = ValidationGap {
///     entry_point: InputEntryPoint {
///         location: CodeLocation {
///             file: "src/cli/parser.rs".to_string(),
///             line: 42,
///             function: "parse_project_name".to_string(),
///         },
///         input_type: InputType::CliArgument,
///         data_type: "String".to_string(),
///         current_validation: ValidationApproach {
///             validation_rules: "None".to_string(),
///             sanitization_methods: "None".to_string(),
///             error_handling: "None".to_string(),
///         },
///     },
///     vulnerability_type: VulnerabilityType::CommandInjection,
///     severity: Severity::High,
///     remediation: "Add input validation and sanitization".to_string(),
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidationGap {
    /// The input entry point with the gap
    pub entry_point: InputEntryPoint,
    /// Type of vulnerability
    pub vulnerability_type: VulnerabilityType,
    /// Severity level
    pub severity: Severity,
    /// Recommended remediation steps
    pub remediation: String,
}

impl fmt::Display for ValidationGap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} - {} ({}): {}",
            self.entry_point, self.vulnerability_type, self.severity, self.remediation
        )
    }
}

/// Represents the priority level for a recommendation.
///
/// # Variants
///
/// - `Critical`: Must be implemented immediately
/// - `High`: Should be implemented soon
/// - `Medium`: Should be implemented in next release
/// - `Low`: Can be implemented later
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    /// Low priority - can implement later
    Low,
    /// Medium priority - should implement in next release
    Medium,
    /// High priority - should implement soon
    High,
    /// Critical priority - must implement immediately
    Critical,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Critical => write!(f, "Critical"),
            Priority::High => write!(f, "High"),
            Priority::Medium => write!(f, "Medium"),
            Priority::Low => write!(f, "Low"),
        }
    }
}

/// Represents a recommendation for addressing validation gaps.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::{Recommendation, Priority};
///
/// let recommendation = Recommendation {
///     priority: Priority::High,
///     description: "Add input validation for CLI arguments".to_string(),
///     implementation_steps: vec![
///         "Add validation rules to clap parser".to_string(),
///         "Add sanitization for special characters".to_string(),
///         "Add error handling for invalid input".to_string(),
///     ],
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recommendation {
    /// Priority level
    pub priority: Priority,
    /// Description of the recommendation
    pub description: String,
    /// Step-by-step implementation instructions
    pub implementation_steps: Vec<String>,
}

impl fmt::Display for Recommendation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.priority, self.description)
    }
}

/// Represents a comprehensive audit report of input validation across the system.
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::{AuditReport, InputEntryPoint};
/// use std::collections::HashMap;
///
/// let report = AuditReport {
///     total_entry_points: 10,
///     validated_entry_points: 7,
///     identified_gaps: 3,
///     entry_points: vec![],
///     recommendations: vec![],
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditReport {
    /// Total number of input entry points found
    pub total_entry_points: usize,
    /// Number of entry points with adequate validation
    pub validated_entry_points: usize,
    /// Number of validation gaps identified
    pub identified_gaps: usize,
    /// All input entry points found
    pub entry_points: Vec<InputEntryPoint>,
    /// Recommendations for addressing gaps
    pub recommendations: Vec<Recommendation>,
}

impl fmt::Display for AuditReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Audit Report: {} total entry points, {} validated, {} gaps identified",
            self.total_entry_points, self.validated_entry_points, self.identified_gaps
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_location_display() {
        let location = CodeLocation {
            file: "src/cli/parser.rs".to_string(),
            line: 42,
            function: "parse_project_name".to_string(),
        };
        assert_eq!(
            location.to_string(),
            "src/cli/parser.rs:42:parse_project_name"
        );
    }

    #[test]
    fn test_input_type_display() {
        assert_eq!(InputType::CliArgument.to_string(), "CLI Argument");
        assert_eq!(InputType::FilePath.to_string(), "File Path");
        assert_eq!(InputType::ApiParameter.to_string(), "API Parameter");
        assert_eq!(
            InputType::ConfigurationValue.to_string(),
            "Configuration Value"
        );
        assert_eq!(InputType::UserInput.to_string(), "User Input");
    }

    #[test]
    fn test_vulnerability_type_display() {
        assert_eq!(
            VulnerabilityType::SqlInjection.to_string(),
            "SQL Injection"
        );
        assert_eq!(
            VulnerabilityType::CommandInjection.to_string(),
            "Command Injection"
        );
        assert_eq!(
            VulnerabilityType::PathTraversal.to_string(),
            "Path Traversal"
        );
        assert_eq!(VulnerabilityType::XssInjection.to_string(), "XSS Injection");
        assert_eq!(
            VulnerabilityType::BufferOverflow.to_string(),
            "Buffer Overflow"
        );
        assert_eq!(VulnerabilityType::FormatString.to_string(), "Format String");
        assert_eq!(
            VulnerabilityType::Other("Custom".to_string()).to_string(),
            "Other: Custom"
        );
    }

    #[test]
    fn test_severity_display() {
        assert_eq!(Severity::Critical.to_string(), "Critical");
        assert_eq!(Severity::High.to_string(), "High");
        assert_eq!(Severity::Medium.to_string(), "Medium");
        assert_eq!(Severity::Low.to_string(), "Low");
    }

    #[test]
    fn test_severity_ordering() {
        assert!(Severity::Critical > Severity::High);
        assert!(Severity::High > Severity::Medium);
        assert!(Severity::Medium > Severity::Low);
    }

    #[test]
    fn test_priority_display() {
        assert_eq!(Priority::Critical.to_string(), "Critical");
        assert_eq!(Priority::High.to_string(), "High");
        assert_eq!(Priority::Medium.to_string(), "Medium");
        assert_eq!(Priority::Low.to_string(), "Low");
    }

    #[test]
    fn test_priority_ordering() {
        assert!(Priority::Critical > Priority::High);
        assert!(Priority::High > Priority::Medium);
        assert!(Priority::Medium > Priority::Low);
    }

    #[test]
    fn test_input_entry_point_display() {
        let entry_point = InputEntryPoint {
            location: CodeLocation {
                file: "src/cli/parser.rs".to_string(),
                line: 42,
                function: "parse_project_name".to_string(),
            },
            input_type: InputType::CliArgument,
            data_type: "String".to_string(),
            current_validation: ValidationApproach {
                validation_rules: "Alphanumeric".to_string(),
                sanitization_methods: "None".to_string(),
                error_handling: "Returns error".to_string(),
            },
        };
        let display = entry_point.to_string();
        assert!(display.contains("CLI Argument"));
        assert!(display.contains("String"));
    }

    #[test]
    fn test_validation_gap_display() {
        let gap = ValidationGap {
            entry_point: InputEntryPoint {
                location: CodeLocation {
                    file: "src/cli/parser.rs".to_string(),
                    line: 42,
                    function: "parse_project_name".to_string(),
                },
                input_type: InputType::CliArgument,
                data_type: "String".to_string(),
                current_validation: ValidationApproach {
                    validation_rules: "None".to_string(),
                    sanitization_methods: "None".to_string(),
                    error_handling: "None".to_string(),
                },
            },
            vulnerability_type: VulnerabilityType::CommandInjection,
            severity: Severity::High,
            remediation: "Add validation".to_string(),
        };
        let display = gap.to_string();
        assert!(display.contains("Command Injection"));
        assert!(display.contains("High"));
    }

    #[test]
    fn test_recommendation_display() {
        let rec = Recommendation {
            priority: Priority::High,
            description: "Add validation".to_string(),
            implementation_steps: vec!["Step 1".to_string()],
        };
        let display = rec.to_string();
        assert!(display.contains("High"));
        assert!(display.contains("Add validation"));
    }

    #[test]
    fn test_audit_report_display() {
        let report = AuditReport {
            total_entry_points: 10,
            validated_entry_points: 7,
            identified_gaps: 3,
            entry_points: vec![],
            recommendations: vec![],
        };
        let display = report.to_string();
        assert!(display.contains("10"));
        assert!(display.contains("7"));
        assert!(display.contains("3"));
    }
}
