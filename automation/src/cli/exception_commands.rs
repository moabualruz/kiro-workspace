/// Exception Management Commands
///
/// Provides CLI commands for managing standards exceptions:
/// - Request: Create exception requests
/// - Status: Check request status
/// - Admin: Administrator approval workflow
/// - Report: Generate exception usage reports
use clap::Subcommand;

/// Exception management subcommands
#[derive(Subcommand, Debug)]
pub enum ExceptionCommands {
    /// Request a standards exception
    Request {
        /// Standard ID to request exception for
        #[arg(short, long)]
        standard: String,

        /// File path where violation occurs
        #[arg(short, long)]
        file: String,

        /// Line number of violation
        #[arg(short, long)]
        line: usize,

        /// Column number of violation
        #[arg(short, long)]
        column: Option<usize>,

        /// Rationale for exception
        #[arg(short, long)]
        rationale: String,

        /// Exception scope (file, project, workspace)
        #[arg(short, long, default_value = "file")]
        scope: String,

        /// Exception duration (permanent or days)
        #[arg(short, long, default_value = "permanent")]
        duration: String,

        /// Interactive mode for guided request
        #[arg(short, long)]
        interactive: bool,
    },

    /// Check exception request status
    Status {
        /// Request ID to check
        #[arg(value_name = "REQUEST_ID")]
        request_id: Option<String>,

        /// Show all my requests
        #[arg(long)]
        all: bool,

        /// Filter by status (pending, approved, rejected)
        #[arg(short, long)]
        status: Option<String>,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Administrator exception management
    #[command(subcommand)]
    Admin(AdminExceptionCommands),

    /// Exception reporting
    #[command(subcommand)]
    Report(ReportExceptionCommands),
}

/// Administrator exception management subcommands
#[derive(Subcommand, Debug)]
pub enum AdminExceptionCommands {
    /// View pending exception requests
    Pending {
        /// Filter by standard ID
        #[arg(short, long)]
        standard: Option<String>,

        /// Filter by developer ID
        #[arg(short, long)]
        developer: Option<String>,

        /// Sort by field (created, developer, standard)
        #[arg(short, long, default_value = "created")]
        sort: String,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Approve an exception request
    Approve {
        /// Request ID to approve
        #[arg(value_name = "REQUEST_ID")]
        request_id: String,

        /// Approval notes
        #[arg(short, long)]
        notes: Option<String>,

        /// Notify developer
        #[arg(long, default_value = "true")]
        notify: bool,
    },

    /// Reject an exception request
    Reject {
        /// Request ID to reject
        #[arg(value_name = "REQUEST_ID")]
        request_id: String,

        /// Rejection reason
        #[arg(short, long)]
        reason: String,

        /// Notify developer
        #[arg(long, default_value = "true")]
        notify: bool,
    },

    /// Request modifications to an exception request
    Modify {
        /// Request ID to request modifications for
        #[arg(value_name = "REQUEST_ID")]
        request_id: String,

        /// Feedback for developer
        #[arg(short, long)]
        feedback: String,

        /// Notify developer
        #[arg(long, default_value = "true")]
        notify: bool,
    },

    /// Revoke an approved exception
    Revoke {
        /// Exception ID to revoke
        #[arg(value_name = "EXCEPTION_ID")]
        exception_id: String,

        /// Revocation reason
        #[arg(short, long)]
        reason: String,

        /// Notify developer
        #[arg(long, default_value = "true")]
        notify: bool,
    },
}

/// Exception reporting subcommands
#[derive(Subcommand, Debug)]
pub enum ReportExceptionCommands {
    /// Generate exception usage report
    Usage {
        /// Start date (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Filter by standard ID
        #[arg(short, long)]
        standard: Option<String>,

        /// Filter by project ID
        #[arg(short, long)]
        project: Option<String>,

        /// Output format (text, json, csv)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Show frequently excepted standards
    FrequentlyExcepted {
        /// Number of standards to show
        #[arg(short, long, default_value = "10")]
        limit: usize,

        /// Start date (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Show approval metrics
    Metrics {
        /// Start date (YYYY-MM-DD)
        #[arg(short, long)]
        start_date: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(short, long)]
        end_date: Option<String>,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },

    /// Show developer exception statistics
    Developer {
        /// Developer ID (optional, shows all if not specified)
        #[arg(value_name = "DEVELOPER_ID")]
        developer_id: Option<String>,

        /// Output format (text, json)
        #[arg(short, long, default_value = "text")]
        format: String,
    },
}
