//! Compliance Reporting CLI Commands
//!
//! This module provides CLI commands for compliance reporting functionality,
//! including report generation, trend analysis, project ranking, data export,
//! and audit log querying.

use clap::Subcommand;

/// Compliance reporting subcommands
#[derive(Subcommand, Debug)]
pub enum ComplianceCommands {
    /// Generate a compliance report
    Report {
        /// Filter by project IDs (comma-separated)
        #[arg(short, long)]
        projects: Option<String>,

        /// Filter by standard IDs (comma-separated)
        #[arg(short, long)]
        standards: Option<String>,

        /// Start date for filtering (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date for filtering (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Output format (json, csv, text)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Save report to file
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Analyze compliance trends
    Trends {
        /// Project ID to analyze
        #[arg(short, long)]
        project: String,

        /// Start date for trend analysis (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date for trend analysis (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Time granularity (daily, weekly, monthly)
        #[arg(short, long, default_value = "daily")]
        granularity: String,

        /// Output format (json, text)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Save trends to file
        #[arg(short, long)]
        output: Option<String>,
    },

    /// List and rank projects by compliance
    Projects {
        /// Sort by criteria (violations, severity, compliance, updated)
        #[arg(short, long, default_value = "violations")]
        sort_by: String,

        /// Filter by standard IDs (comma-separated)
        #[arg(short, long)]
        standards: Option<String>,

        /// Minimum compliance percentage
        #[arg(short, long)]
        min_compliance: Option<f32>,

        /// Output format (json, text, table)
        #[arg(short, long, default_value = "table")]
        format: String,

        /// Save results to file
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Export compliance data
    Export {
        /// Report ID to export
        #[arg(short, long)]
        report_id: Option<String>,

        /// Export format (csv, json, pdf)
        #[arg(short, long, default_value = "json")]
        format: String,

        /// Filter by project IDs (comma-separated)
        #[arg(short, long)]
        projects: Option<String>,

        /// Filter by standard IDs (comma-separated)
        #[arg(short, long)]
        standards: Option<String>,

        /// Start date for filtering (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date for filtering (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Include audit trail in export
        #[arg(long)]
        include_audit: bool,

        /// Output file path
        #[arg(short, long)]
        output: String,
    },

    /// Query audit logs
    Audit {
        /// Filter by project IDs (comma-separated)
        #[arg(short, long)]
        projects: Option<String>,

        /// Filter by user (comma-separated)
        #[arg(short, long)]
        users: Option<String>,

        /// Filter by standard IDs (comma-separated)
        #[arg(short, long)]
        standards: Option<String>,

        /// Filter by action type (enforcement, report_generation)
        #[arg(short, long)]
        action_type: Option<String>,

        /// Start date for filtering (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date for filtering (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Output format (json, text, table)
        #[arg(short, long, default_value = "table")]
        format: String,

        /// Save results to file
        #[arg(short, long)]
        output: Option<String>,

        /// Limit number of results
        #[arg(short, long)]
        limit: Option<usize>,
    },

    /// Verify audit trail integrity
    Verify {
        /// Verify hash chain integrity
        #[arg(long)]
        hash_chain: bool,

        /// Verify storage integrity
        #[arg(long)]
        storage: bool,

        /// Output format (json, text)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Get compliance statistics
    Stats {
        /// Output format (json, text)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Save statistics to file
        #[arg(short, long)]
        output: Option<String>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_commands_enum() {
        // Verify that all compliance commands are defined
        let _cmd = ComplianceCommands::Report {
            projects: None,
            standards: None,
            start_date: None,
            end_date: None,
            format: "text".to_string(),
            output: None,
        };
    }
}
