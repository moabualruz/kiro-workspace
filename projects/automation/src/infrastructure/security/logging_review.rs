//! # Logging Review and Analysis
//!
//! This module provides tools to scan the codebase for sensitive data exposure in logging statements.
//! It identifies problematic logging patterns and provides remediation guidance.
//!
//! ## Overview
//!
//! The logging review system:
//! - Scans all Rust source files for logging statements
//! - Detects sensitive data patterns (passwords, API keys, tokens, credentials, file paths)
//! - Classifies findings by risk level (HIGH/MEDIUM/LOW)
//! - Provides specific remediation steps with code examples
//! - Generates actionable reports with before/after examples
//!
//! ## Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::LoggingReview;
//! use std::path::Path;
//!
//! let review = LoggingReview::scan_codebase(Path::new("src"))?;
//! let report = review.generate_report();
//! println!("{}", report);
//! ```

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Represents a sensitive data pattern that could be exposed in logs.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SensitivePattern {
    /// Password patterns (password, passwd, pwd, secret)
    Password,
    /// API key patterns (api_key, apikey, sk_live_, sk_test_)
    ApiKey,
    /// Token patterns (token, auth_token, access_token, jwt, bearer)
    Token,
    /// Credential patterns (user:password, username:password)
    Credential,
    /// File path patterns (/home/, /etc/, /var/, C:\Users\)
    FilePath,
    /// Internal path patterns (project-specific paths)
    InternalPath,
    /// Custom pattern
    Custom(String),
}

impl std::fmt::Display for SensitivePattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SensitivePattern::Password => write!(f, "Password"),
            SensitivePattern::ApiKey => write!(f, "API Key"),
            SensitivePattern::Token => write!(f, "Token"),
            SensitivePattern::Credential => write!(f, "Credential"),
            SensitivePattern::FilePath => write!(f, "File Path"),
            SensitivePattern::InternalPath => write!(f, "Internal Path"),
            SensitivePattern::Custom(s) => write!(f, "Custom: {}", s),
        }
    }
}

/// Risk level classification for logging findings.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum RiskLevel {
    /// Low risk - suspicious pattern that may be false positive
    Low,
    /// Medium risk - potential exposure or indirect reference
    Medium,
    /// High risk - direct exposure of sensitive data
    High,
}

impl std::fmt::Display for RiskLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RiskLevel::Low => write!(f, "LOW"),
            RiskLevel::Medium => write!(f, "MEDIUM"),
            RiskLevel::High => write!(f, "HIGH"),
        }
    }
}

/// A single finding from the logging review.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LoggingFinding {
    /// Path to the file containing the finding
    pub file_path: PathBuf,
    /// Line number where the finding was detected
    pub line_number: usize,
    /// Column number where the finding was detected
    pub column: usize,
    /// The sensitive pattern detected
    pub pattern: SensitivePattern,
    /// Risk level classification
    pub risk_level: RiskLevel,
    /// Surrounding code context
    pub context: String,
    /// Remediation steps
    pub remediation: String,
    /// Code example showing secure alternative
    pub code_example: String,
}

/// Results from scanning the codebase for logging security issues.
#[derive(Debug)]
pub struct LoggingReview {
    /// All findings from the scan
    pub findings: Vec<LoggingFinding>,
    /// Timestamp when the scan was performed
    pub scan_timestamp: SystemTime,
    /// Path to the codebase that was scanned
    pub codebase_path: PathBuf,
}

impl LoggingReview {
    /// Create a new logging review.
    pub fn new(codebase_path: PathBuf) -> Self {
        LoggingReview {
            findings: Vec::new(),
            scan_timestamp: SystemTime::now(),
            codebase_path,
        }
    }

    /// Scan a codebase for logging security issues.
    pub fn scan_codebase(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut review = LoggingReview::new(path.to_path_buf());
        Self::scan_directory(path, &mut review)?;
        Ok(review)
    }

    /// Recursively scan a directory for Rust source files.
    fn scan_directory(
        path: &Path,
        review: &mut LoggingReview,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !path.is_dir() {
            return Ok(());
        }

        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();

            // Skip common directories that shouldn't be scanned
            if let Some(name) = path.file_name() {
                let name_str = name.to_string_lossy();
                if name_str.starts_with('.') || name_str == "target" || name_str == "node_modules" {
                    continue;
                }
            }

            if path.is_dir() {
                Self::scan_directory(&path, review)?;
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                Self::scan_file(&path, review)?;
            }
        }

        Ok(())
    }

    /// Scan a single Rust source file for logging issues.
    fn scan_file(
        path: &Path,
        review: &mut LoggingReview,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let findings = Self::analyze_log_statements(&content);

        for mut finding in findings {
            finding.file_path = path.to_path_buf();
            review.add_finding(finding);
        }

        Ok(())
    }

    /// Analyze log statements in source code for sensitive data.
    pub fn analyze_log_statements(content: &str) -> Vec<LoggingFinding> {
        let mut findings = Vec::new();

        // Patterns for detecting logging statements
        let log_patterns = [
            r#"println!"#,
            r#"eprintln!"#,
            r#"log::(debug|info|warn|error)"#,
            r#"tracing::(debug|info|warn|error)"#,
            r#"format!"#,
            r#"log!"#,
        ];

        // Sensitive data patterns
        let sensitive_patterns = [
            (
                SensitivePattern::Password,
                vec![
                    r"(?i)password\s*[:=]",
                    r"(?i)passwd\s*[:=]",
                    r"(?i)pwd\s*[:=]",
                    r"(?i)secret\s*[:=]",
                    r"(?i)secret\s*:",
                ],
            ),
            (
                SensitivePattern::ApiKey,
                vec![
                    r"(?i)api_key\s*[:=]",
                    r"(?i)apikey\s*[:=]",
                    r"(?i)api-key\s*[:=]",
                    r"(?i)sk_(live|test)_",
                ],
            ),
            (
                SensitivePattern::Token,
                vec![
                    r"(?i)token\s*[:=]",
                    r"(?i)auth_token\s*[:=]",
                    r"(?i)access_token\s*[:=]",
                    r"(?i)jwt\s*[:=]",
                    r"(?i)bearer\s+",
                    r"eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+",
                ],
            ),
            (
                SensitivePattern::Credential,
                vec![
                    r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+:[a-zA-Z0-9!@#$%^&*()_+\-=\[\]{};:',.<>?/]+",
                    r"(?i)(username|user)\s*[:=].*(?i)(password|passwd|pwd)\s*[:=]",
                ],
            ),
            (
                SensitivePattern::FilePath,
                vec![
                    r"/home/[a-zA-Z0-9_\-/]+",
                    r"/etc/[a-zA-Z0-9_.\-/]+",
                    r"/var/[a-zA-Z0-9_.\-/]+",
                    r"C:\\Users\\[a-zA-Z0-9_\-\\]+",
                ],
            ),
        ];

        for (line_num, line) in content.lines().enumerate() {
            let line_number = line_num + 1;

            // Check if line contains a logging statement
            let is_log_line = log_patterns.iter().any(|pattern| {
                Regex::new(pattern)
                    .ok()
                    .and_then(|re| re.find(line))
                    .is_some()
            });

            if !is_log_line {
                continue;
            }

            // Check for sensitive patterns in this log line
            for (pattern, regexes) in &sensitive_patterns {
                for regex_str in regexes {
                    if let Ok(re) = Regex::new(regex_str) {
                        if let Some(mat) = re.find(line) {
                            let column = mat.start() + 1;
                            let context = Self::extract_context(content, line_number);
                            let remediation = Self::get_remediation(pattern);
                            let code_example = Self::get_code_example(pattern);

                            findings.push(LoggingFinding {
                                file_path: PathBuf::new(),
                                line_number,
                                column,
                                pattern: pattern.clone(),
                                risk_level: Self::classify_risk(pattern),
                                context,
                                remediation,
                                code_example,
                            });
                        }
                    }
                }
            }
        }

        findings
    }

    /// Extract surrounding code context for a finding.
    fn extract_context(content: &str, line_number: usize) -> String {
        let lines: Vec<&str> = content.lines().collect();
        let start = if line_number > 2 { line_number - 3 } else { 0 };
        let end = std::cmp::min(line_number + 2, lines.len());

        let mut context = String::new();
        for i in start..end {
            if i < lines.len() {
                if i == line_number - 1 {
                    context.push_str(">>> ");
                } else {
                    context.push_str("    ");
                }
                context.push_str(lines[i]);
                context.push('\n');
            }
        }

        context
    }

    /// Classify the risk level for a sensitive pattern.
    pub fn classify_risk(pattern: &SensitivePattern) -> RiskLevel {
        match pattern {
            SensitivePattern::Password | SensitivePattern::ApiKey | SensitivePattern::Token => {
                RiskLevel::High
            },
            SensitivePattern::Credential | SensitivePattern::FilePath => RiskLevel::Medium,
            SensitivePattern::InternalPath => RiskLevel::Low,
            SensitivePattern::Custom(_) => RiskLevel::Medium,
        }
    }

    /// Get remediation guidance for a sensitive pattern.
    pub fn get_remediation(pattern: &SensitivePattern) -> String {
        match pattern {
            SensitivePattern::Password => {
                "Never log passwords or password-related information. Instead:\n\
                 1. Log only that authentication was attempted\n\
                 2. Use a correlation ID to track the request\n\
                 3. Log authentication success/failure without credentials\n\
                 4. Store detailed audit logs in a secure, separate system"
                    .to_string()
            },
            SensitivePattern::ApiKey => "Never log API keys or tokens. Instead:\n\
                 1. Log only the operation being performed\n\
                 2. Use a correlation ID to track the request\n\
                 3. Log success/failure without the key\n\
                 4. Store API keys in environment variables or secrets manager"
                .to_string(),
            SensitivePattern::Token => "Never log authentication tokens. Instead:\n\
                 1. Log only that a token was used\n\
                 2. Use a correlation ID to track the request\n\
                 3. Log token validation success/failure without the token\n\
                 4. Store tokens securely in memory using SecretString"
                .to_string(),
            SensitivePattern::Credential => "Never log credentials in any form. Instead:\n\
                 1. Log only the authentication attempt\n\
                 2. Use a correlation ID to track the request\n\
                 3. Log success/failure without credentials\n\
                 4. Implement secure credential storage"
                .to_string(),
            SensitivePattern::FilePath => {
                "Be cautious logging file paths as they may reveal system structure. Instead:\n\
                 1. Log only the operation (e.g., 'file processed')\n\
                 2. Use a correlation ID to track the request\n\
                 3. Log file type or size instead of full path\n\
                 4. Store full paths in audit logs only"
                    .to_string()
            },
            SensitivePattern::InternalPath => {
                "Avoid logging internal paths that reveal system structure. Instead:\n\
                 1. Log only the operation being performed\n\
                 2. Use a correlation ID to track the request\n\
                 3. Log relative paths or symbolic names\n\
                 4. Store full paths in secure audit logs only"
                    .to_string()
            },
            SensitivePattern::Custom(s) => {
                format!("Review logging of custom pattern: {}", s)
            },
        }
    }

    /// Get a code example for secure logging of a sensitive pattern.
    pub fn get_code_example(pattern: &SensitivePattern) -> String {
        match pattern {
            SensitivePattern::Password => {
                "// INSECURE:\nprintln!(\"User {} logged in with password {}\", user, password);\n\n\
                 // SECURE:\nlog::info!(\"Authentication attempt for user {}\", user);\n\
                 log::info!(\"Authentication successful for user {}\", user);".to_string()
            }
            SensitivePattern::ApiKey => {
                "// INSECURE:\nlog::info!(\"Using API key: {}\", api_key);\n\n\
                 // SECURE:\nlog::info!(\"API request initiated\");\n\
                 log::info!(\"API request completed successfully\");".to_string()
            }
            SensitivePattern::Token => {
                "// INSECURE:\nlog::info!(\"Token: {}\", token);\n\n\
                 // SECURE:\nlog::info!(\"Token validation successful\");\n\
                 log::info!(\"Request authorized\");".to_string()
            }
            SensitivePattern::Credential => {
                "// INSECURE:\nlog::info!(\"Credentials: {}:{}\", user, pass);\n\n\
                 // SECURE:\nlog::info!(\"Login attempt for user {}\", user);\n\
                 log::info!(\"Login successful\");".to_string()
            }
            SensitivePattern::FilePath => {
                "// INSECURE:\nlog::info!(\"Processing file: {}\", full_path);\n\n\
                 // SECURE:\nlog::info!(\"Processing file of type: {}\", file_type);\n\
                 log::info!(\"File processed successfully\");".to_string()
            }
            SensitivePattern::InternalPath => {
                "// INSECURE:\nlog::info!(\"Config at: {}\", config_path);\n\n\
                 // SECURE:\nlog::info!(\"Configuration loaded\");\n\
                 log::info!(\"Configuration validated\");".to_string()
            }
            SensitivePattern::Custom(_) => {
                "Review the logging statement and remove sensitive data.".to_string()
            }
        }
    }

    /// Add a finding to the review.
    pub fn add_finding(&mut self, finding: LoggingFinding) {
        self.findings.push(finding);
    }

    /// Get all findings sorted by risk level (highest first).
    pub fn findings_by_risk(&self) -> Vec<&LoggingFinding> {
        let mut findings: Vec<_> = self.findings.iter().collect();
        findings.sort_by_key(|b| std::cmp::Reverse(b.risk_level));
        findings
    }

    /// Get findings for a specific file.
    pub fn findings_for_file(&self, path: &Path) -> Vec<&LoggingFinding> {
        self.findings
            .iter()
            .filter(|f| f.file_path == path)
            .collect()
    }

    /// Generate a human-readable report.
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("# Logging Security Review Report\n\n");
        report.push_str(&format!("Scanned: {}\n", self.codebase_path.display()));
        report.push_str(&format!("Findings: {}\n\n", self.findings.len()));

        if self.findings.is_empty() {
            report.push_str("No logging security issues found.\n");
            return report;
        }

        // Group by risk level
        let high_risk: Vec<_> = self
            .findings
            .iter()
            .filter(|f| f.risk_level == RiskLevel::High)
            .collect();
        let medium_risk: Vec<_> = self
            .findings
            .iter()
            .filter(|f| f.risk_level == RiskLevel::Medium)
            .collect();
        let low_risk: Vec<_> = self
            .findings
            .iter()
            .filter(|f| f.risk_level == RiskLevel::Low)
            .collect();

        if !high_risk.is_empty() {
            report.push_str("## HIGH RISK FINDINGS\n\n");
            for finding in high_risk {
                report.push_str(&self.format_finding(finding));
            }
        }

        if !medium_risk.is_empty() {
            report.push_str("## MEDIUM RISK FINDINGS\n\n");
            for finding in medium_risk {
                report.push_str(&self.format_finding(finding));
            }
        }

        if !low_risk.is_empty() {
            report.push_str("## LOW RISK FINDINGS\n\n");
            for finding in low_risk {
                report.push_str(&self.format_finding(finding));
            }
        }

        report
    }

    fn format_finding(&self, finding: &LoggingFinding) -> String {
        let mut output = String::new();
        output.push_str(&format!(
            "### {} - {} ({}:{})\n\n",
            finding.pattern,
            finding.file_path.display(),
            finding.line_number,
            finding.column
        ));
        output.push_str(&format!("**Risk Level:** {}\n\n", finding.risk_level));
        output.push_str("**Context:**\n```\n");
        output.push_str(&finding.context);
        output.push_str("\n```\n\n");
        output.push_str("**Remediation:**\n");
        output.push_str(&finding.remediation);
        output.push_str("\n\n");
        output.push_str("**Code Example:**\n```rust\n");
        output.push_str(&finding.code_example);
        output.push_str("\n```\n\n");
        output
    }

    /// Export findings as JSON.
    pub fn export_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.findings)
    }

    /// Get summary statistics.
    pub fn summary(&self) -> (usize, usize, usize, usize) {
        let total = self.findings.len();
        let high = self
            .findings
            .iter()
            .filter(|f| f.risk_level == RiskLevel::High)
            .count();
        let medium = self
            .findings
            .iter()
            .filter(|f| f.risk_level == RiskLevel::Medium)
            .count();
        let low = self
            .findings
            .iter()
            .filter(|f| f.risk_level == RiskLevel::Low)
            .count();
        (total, high, medium, low)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logging_review_creation() {
        let review = LoggingReview::new(PathBuf::from("src"));
        assert_eq!(review.findings.len(), 0);
        assert_eq!(review.codebase_path, PathBuf::from("src"));
    }

    #[test]
    fn test_add_finding() {
        let mut review = LoggingReview::new(PathBuf::from("src"));
        let finding = LoggingFinding {
            file_path: PathBuf::from("src/main.rs"),
            line_number: 42,
            column: 10,
            pattern: SensitivePattern::Password,
            risk_level: RiskLevel::High,
            context: "println!(\"password: {}\", pwd);".to_string(),
            remediation: "Use secure logging instead".to_string(),
            code_example: "log::info!(\"authentication attempt\");".to_string(),
        };
        review.add_finding(finding);
        assert_eq!(review.findings.len(), 1);
    }

    #[test]
    fn test_findings_by_risk() {
        let mut review = LoggingReview::new(PathBuf::from("src"));

        let low = LoggingFinding {
            file_path: PathBuf::from("src/main.rs"),
            line_number: 1,
            column: 1,
            pattern: SensitivePattern::Custom("test".to_string()),
            risk_level: RiskLevel::Low,
            context: "test".to_string(),
            remediation: "test".to_string(),
            code_example: "test".to_string(),
        };

        let high = LoggingFinding {
            file_path: PathBuf::from("src/main.rs"),
            line_number: 2,
            column: 1,
            pattern: SensitivePattern::Password,
            risk_level: RiskLevel::High,
            context: "test".to_string(),
            remediation: "test".to_string(),
            code_example: "test".to_string(),
        };

        review.add_finding(low);
        review.add_finding(high);

        let sorted = review.findings_by_risk();
        assert_eq!(sorted[0].risk_level, RiskLevel::High);
        assert_eq!(sorted[1].risk_level, RiskLevel::Low);
    }

    #[test]
    fn test_summary() {
        let mut review = LoggingReview::new(PathBuf::from("src"));

        for i in 0..3 {
            let finding = LoggingFinding {
                file_path: PathBuf::from("src/main.rs"),
                line_number: i,
                column: 1,
                pattern: SensitivePattern::Password,
                risk_level: if i == 0 {
                    RiskLevel::High
                } else {
                    RiskLevel::Medium
                },
                context: "test".to_string(),
                remediation: "test".to_string(),
                code_example: "test".to_string(),
            };
            review.add_finding(finding);
        }

        let (total, high, medium, low) = review.summary();
        assert_eq!(total, 3);
        assert_eq!(high, 1);
        assert_eq!(medium, 2);
        assert_eq!(low, 0);
    }

    #[test]
    fn test_pattern_detection_password() {
        let code = r#"
            println!("password: {}", pwd);
            log::info!("password = {}", secret);
        "#;
        let findings = LoggingReview::analyze_log_statements(code);
        assert!(findings
            .iter()
            .any(|f| f.pattern == SensitivePattern::Password));
    }

    #[test]
    fn test_pattern_detection_api_key() {
        let code = r#"
            log::info!("api_key: {}", key);
            println!("sk_live_abc123xyz");
        "#;
        let findings = LoggingReview::analyze_log_statements(code);
        assert!(findings
            .iter()
            .any(|f| f.pattern == SensitivePattern::ApiKey));
    }

    #[test]
    fn test_pattern_detection_token() {
        let code = r#"
            log::info!("token: {}", token);
            println!("bearer {}", auth_token);
        "#;
        let findings = LoggingReview::analyze_log_statements(code);
        assert!(findings
            .iter()
            .any(|f| f.pattern == SensitivePattern::Token));
    }

    #[test]
    fn test_pattern_detection_credentials() {
        let code = r#"
            log::info!("admin:secretpass123");
            println!("user@example.com:password123");
        "#;
        let findings = LoggingReview::analyze_log_statements(code);
        assert!(findings
            .iter()
            .any(|f| f.pattern == SensitivePattern::Credential));
    }

    #[test]
    fn test_pattern_detection_file_paths() {
        let code = r#"
            log::info!("file: /home/user/config");
            println!("path: /etc/passwd");
        "#;
        let findings = LoggingReview::analyze_log_statements(code);
        assert!(findings
            .iter()
            .any(|f| f.pattern == SensitivePattern::FilePath));
    }

    #[test]
    fn test_finding_has_all_required_fields() {
        let code = r#"
            println!("password: {}", pwd);
        "#;
        let findings = LoggingReview::analyze_log_statements(code);
        assert!(!findings.is_empty());

        let finding = &findings[0];
        assert!(finding.line_number > 0);
        assert!(finding.column > 0);
        assert_eq!(finding.pattern, SensitivePattern::Password);
        assert_eq!(finding.risk_level, RiskLevel::High);
        assert!(!finding.context.is_empty());
        assert!(!finding.remediation.is_empty());
        assert!(!finding.code_example.is_empty());
    }

    #[test]
    fn test_context_extraction() {
        let code = "line1\nline2\nline3\nline4\nline5";
        let context = LoggingReview::extract_context(code, 3);
        assert!(context.contains("line1"));
        assert!(context.contains("line2"));
        assert!(context.contains(">>>")); // Marker for the target line
        assert!(context.contains("line4"));
        assert!(context.contains("line5"));
    }

    #[test]
    fn test_remediation_guidance_password() {
        let remediation = LoggingReview::get_remediation(&SensitivePattern::Password);
        assert!(remediation.contains("Never log passwords"));
        assert!(remediation.contains("correlation ID"));
    }

    #[test]
    fn test_remediation_guidance_api_key() {
        let remediation = LoggingReview::get_remediation(&SensitivePattern::ApiKey);
        assert!(remediation.contains("Never log API keys"));
        assert!(remediation.contains("environment variables"));
    }

    #[test]
    fn test_code_example_includes_before_after() {
        let example = LoggingReview::get_code_example(&SensitivePattern::Password);
        assert!(example.contains("INSECURE"));
        assert!(example.contains("SECURE"));
    }

    #[test]
    fn test_report_generation_empty() {
        let review = LoggingReview::new(PathBuf::from("src"));
        let report = review.generate_report();
        assert!(report.contains("No logging security issues found"));
    }

    #[test]
    fn test_report_generation_with_findings() {
        let mut review = LoggingReview::new(PathBuf::from("src"));
        let finding = LoggingFinding {
            file_path: PathBuf::from("src/main.rs"),
            line_number: 42,
            column: 10,
            pattern: SensitivePattern::Password,
            risk_level: RiskLevel::High,
            context: "println!(\"password: {}\", pwd);".to_string(),
            remediation: "Use secure logging instead".to_string(),
            code_example: "log::info!(\"authentication attempt\");".to_string(),
        };
        review.add_finding(finding);

        let report = review.generate_report();
        assert!(report.contains("HIGH RISK"));
        assert!(report.contains("Password"));
        assert!(report.contains("src/main.rs"));
    }

    #[test]
    fn test_export_json() {
        let mut review = LoggingReview::new(PathBuf::from("src"));
        let finding = LoggingFinding {
            file_path: PathBuf::from("src/main.rs"),
            line_number: 42,
            column: 10,
            pattern: SensitivePattern::Password,
            risk_level: RiskLevel::High,
            context: "test".to_string(),
            remediation: "test".to_string(),
            code_example: "test".to_string(),
        };
        review.add_finding(finding);

        let json = review.export_json().expect("JSON export failed");
        assert!(json.contains("Password"));
        assert!(json.contains("src/main.rs"));
        assert!(json.contains("High")); // Serialized as "High" not "HIGH"
    }

    #[test]
    fn test_risk_classification() {
        assert_eq!(
            LoggingReview::classify_risk(&SensitivePattern::Password),
            RiskLevel::High
        );
        assert_eq!(
            LoggingReview::classify_risk(&SensitivePattern::ApiKey),
            RiskLevel::High
        );
        assert_eq!(
            LoggingReview::classify_risk(&SensitivePattern::Token),
            RiskLevel::High
        );
        assert_eq!(
            LoggingReview::classify_risk(&SensitivePattern::Credential),
            RiskLevel::Medium
        );
        assert_eq!(
            LoggingReview::classify_risk(&SensitivePattern::FilePath),
            RiskLevel::Medium
        );
        assert_eq!(
            LoggingReview::classify_risk(&SensitivePattern::InternalPath),
            RiskLevel::Low
        );
    }

    #[test]
    fn test_findings_for_file() {
        let mut review = LoggingReview::new(PathBuf::from("src"));

        let finding1 = LoggingFinding {
            file_path: PathBuf::from("src/main.rs"),
            line_number: 1,
            column: 1,
            pattern: SensitivePattern::Password,
            risk_level: RiskLevel::High,
            context: "test".to_string(),
            remediation: "test".to_string(),
            code_example: "test".to_string(),
        };

        let finding2 = LoggingFinding {
            file_path: PathBuf::from("src/lib.rs"),
            line_number: 2,
            column: 1,
            pattern: SensitivePattern::ApiKey,
            risk_level: RiskLevel::High,
            context: "test".to_string(),
            remediation: "test".to_string(),
            code_example: "test".to_string(),
        };

        review.add_finding(finding1);
        review.add_finding(finding2);

        let main_findings = review.findings_for_file(Path::new("src/main.rs"));
        assert_eq!(main_findings.len(), 1);
        assert_eq!(main_findings[0].pattern, SensitivePattern::Password);
    }
}
