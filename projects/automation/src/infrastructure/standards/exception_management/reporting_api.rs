use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::infrastructure::standards::exception_management::ReportQuery;

use super::api::{ErrorResponse, ExceptionManagementState};

/// Query parameters for usage report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageReportQuery {
    pub workspace_id: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub standard_id: Option<String>,
    pub project_id: Option<String>,
}

/// Query parameters for frequently excepted standards
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrequentlyExceptedQuery {
    pub workspace_id: String,
    pub limit: Option<usize>,
}

/// Query parameters for approval metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalMetricsQuery {
    pub workspace_id: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// API response for usage report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageReportDto {
    pub period_start: String,
    pub period_end: String,
    pub total_requests: usize,
    pub approved_count: usize,
    pub rejected_count: usize,
    pub approval_rate: f64,
    pub by_standard: Vec<StandardStatsDto>,
    pub by_developer: Vec<DeveloperStatsDto>,
    pub by_project: Vec<ProjectStatsDto>,
}

/// API response for standard exception stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardStatsDto {
    pub standard_id: String,
    pub standard_name: String,
    pub exception_count: usize,
    pub approval_rate: f64,
    pub average_duration_days: f64,
}

/// API response for developer exception stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeveloperStatsDto {
    pub developer_id: String,
    pub exception_count: usize,
    pub approval_rate: f64,
    pub most_common_standard: String,
}

/// API response for project exception stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStatsDto {
    pub project_id: String,
    pub exception_count: usize,
    pub approval_rate: f64,
}

/// API response for frequently excepted standards
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrequentlyExceptedDto {
    pub standards: Vec<StandardStatsDto>,
}

/// API response for approval metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalMetricsDto {
    pub total_requests: usize,
    pub approved: usize,
    pub rejected: usize,
    pub pending: usize,
    pub approval_rate: f64,
    pub average_approval_time_hours: f64,
}

/// Get usage report endpoint
pub async fn get_usage_report(
    State(state): State<Arc<ExceptionManagementState>>,
    Query(query): Query<UsageReportQuery>,
) -> Result<Json<UsageReportDto>, (StatusCode, Json<ErrorResponse>)> {
    // Parse dates if provided
    let (start_date, end_date) =
        if let (Some(start), Some(end)) = (query.start_date, query.end_date) {
            match (
                chrono::DateTime::parse_from_rfc3339(&start),
                chrono::DateTime::parse_from_rfc3339(&end),
            ) {
                (Ok(s), Ok(e)) => (s.with_timezone(&chrono::Utc), e.with_timezone(&chrono::Utc)),
                _ => {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        Json(ErrorResponse {
                            error: "InvalidDateFormat".to_string(),
                            message: "Invalid date format for start_date or end_date".to_string(),
                        }),
                    ))
                },
            }
        } else {
            let now = chrono::Utc::now();
            (now - chrono::Duration::days(30), now)
        };

    let report_query = ReportQuery {
        workspace_id: query.workspace_id,
        start_date,
        end_date,
        standard_id: query.standard_id,
        project_id: query.project_id,
        developer_id: None,
    };

    state
        .reporter
        .generate_usage_report(report_query)
        .await
        .map(|report| {
            let dto = UsageReportDto {
                period_start: report.period_start.to_rfc3339(),
                period_end: report.period_end.to_rfc3339(),
                total_requests: report.total_requests,
                approved_count: report.approved_count,
                rejected_count: report.rejected_count,
                approval_rate: report.approval_rate,
                by_standard: report
                    .by_standard
                    .iter()
                    .map(|s| StandardStatsDto {
                        standard_id: s.standard_id.clone(),
                        standard_name: s.standard_name.clone(),
                        exception_count: s.exception_count,
                        approval_rate: s.approval_rate,
                        average_duration_days: s.average_duration_days,
                    })
                    .collect(),
                by_developer: report
                    .by_developer
                    .iter()
                    .map(|d| DeveloperStatsDto {
                        developer_id: d.developer_id.clone(),
                        exception_count: d.exception_count,
                        approval_rate: d.approval_rate,
                        most_common_standard: d.most_common_standard.clone().unwrap_or_default(),
                    })
                    .collect(),
                by_project: report
                    .by_project
                    .iter()
                    .map(|p| ProjectStatsDto {
                        project_id: p.project_id.clone(),
                        exception_count: p.exception_count,
                        approval_rate: p.approval_rate,
                    })
                    .collect(),
            };

            Json(dto)
        })
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "ReportGenerationError".to_string(),
                    message: format!("{:?}", e),
                }),
            )
        })
}

/// Get frequently excepted standards endpoint
pub async fn get_frequently_excepted_standards(
    State(state): State<Arc<ExceptionManagementState>>,
    Query(query): Query<FrequentlyExceptedQuery>,
) -> Result<Json<FrequentlyExceptedDto>, (StatusCode, Json<ErrorResponse>)> {
    let limit = query.limit.unwrap_or(10);

    match state
        .reporter
        .get_frequently_excepted_standards(&query.workspace_id, limit)
        .await
    {
        Ok(standards) => {
            let dto = FrequentlyExceptedDto {
                standards: standards
                    .iter()
                    .map(|s| StandardStatsDto {
                        standard_id: s.standard_id.clone(),
                        standard_name: s.standard_name.clone(),
                        exception_count: s.exception_count,
                        approval_rate: s.approval_rate,
                        average_duration_days: s.average_duration_days,
                    })
                    .collect(),
            };

            Ok(Json(dto))
        },
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "QueryError".to_string(),
                message: format!("{:?}", e),
            }),
        )),
    }
}

/// Get approval metrics endpoint
pub async fn get_approval_metrics(
    State(state): State<Arc<ExceptionManagementState>>,
    Query(query): Query<ApprovalMetricsQuery>,
) -> Result<Json<ApprovalMetricsDto>, (StatusCode, Json<ErrorResponse>)> {
    // Parse dates if provided
    let (start_date, end_date) =
        if let (Some(start), Some(end)) = (query.start_date, query.end_date) {
            match (
                chrono::DateTime::parse_from_rfc3339(&start),
                chrono::DateTime::parse_from_rfc3339(&end),
            ) {
                (Ok(s), Ok(e)) => (s.with_timezone(&chrono::Utc), e.with_timezone(&chrono::Utc)),
                _ => {
                    return Err((
                        StatusCode::BAD_REQUEST,
                        Json(ErrorResponse {
                            error: "InvalidDateFormat".to_string(),
                            message: "Invalid date format for start_date or end_date".to_string(),
                        }),
                    ))
                },
            }
        } else {
            let now = chrono::Utc::now();
            (now - chrono::Duration::days(30), now)
        };

    match state
        .reporter
        .get_approval_metrics(&query.workspace_id, start_date, end_date)
        .await
    {
        Ok(metrics) => {
            let dto = ApprovalMetricsDto {
                total_requests: metrics.total_requests,
                approved: metrics.approved,
                rejected: metrics.rejected,
                pending: metrics.pending,
                approval_rate: metrics.approval_rate,
                average_approval_time_hours: metrics.average_approval_time_hours,
            };

            Ok(Json(dto))
        },
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "QueryError".to_string(),
                message: format!("{:?}", e),
            }),
        )),
    }
}

/// Create the reporting API router
pub fn create_reporting_router() -> Router<Arc<ExceptionManagementState>> {
    Router::new()
        .route("/usage", get(get_usage_report))
        .route(
            "/frequently-excepted",
            get(get_frequently_excepted_standards),
        )
        .route("/metrics", get(get_approval_metrics))
}
