use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::infrastructure::standards::enforcement_types::CodeLocation;
use crate::infrastructure::standards::exception_management::repository::ExceptionRequestRepository;
use crate::infrastructure::standards::exception_management::{
    ApprovedExceptionRecord, CreateExceptionRequest, ExceptionApprovalWorkflow, ExceptionDuration,
    ExceptionManagementError, ExceptionManagementResult, ExceptionMatcher, ExceptionReporter,
    ExceptionRequestHandler, ExceptionScope, InMemoryExceptionRegistry,
    InMemoryExceptionRequestRepository,
};

/// API request for creating an exception request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateExceptionRequestDto {
    pub developer_id: String,
    pub workspace_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_file: String,
    pub violation_line: usize,
    pub violation_column: usize,
    pub violation_context: String,
    pub rationale: String,
    pub scope: ExceptionScopeDto,
    pub duration: ExceptionDurationDto,
}

/// API representation of exception scope
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ExceptionScopeDto {
    #[serde(rename = "single_file")]
    SingleFile { file: String },
    #[serde(rename = "project")]
    Project { project_id: String },
    #[serde(rename = "workspace")]
    Workspace,
}

impl ExceptionScopeDto {
    fn to_domain(self) -> ExceptionScope {
        match self {
            ExceptionScopeDto::SingleFile { file } => ExceptionScope::SingleFile(file),
            ExceptionScopeDto::Project { project_id } => ExceptionScope::Project(project_id),
            ExceptionScopeDto::Workspace => ExceptionScope::Workspace,
        }
    }

    fn from_domain(scope: &ExceptionScope) -> Self {
        match scope {
            ExceptionScope::SingleFile(file) => {
                ExceptionScopeDto::SingleFile { file: file.clone() }
            },
            ExceptionScope::Project(project_id) => ExceptionScopeDto::Project {
                project_id: project_id.clone(),
            },
            ExceptionScope::Workspace => ExceptionScopeDto::Workspace,
        }
    }
}

/// API representation of exception duration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ExceptionDurationDto {
    #[serde(rename = "permanent")]
    Permanent,
    #[serde(rename = "time_limited")]
    TimeLimited { expires_at: String },
}

impl ExceptionDurationDto {
    fn to_domain(self) -> ExceptionManagementResult<ExceptionDuration> {
        match self {
            ExceptionDurationDto::Permanent => Ok(ExceptionDuration::Permanent),
            ExceptionDurationDto::TimeLimited { expires_at } => {
                let expires_at = chrono::DateTime::parse_from_rfc3339(&expires_at)
                    .map_err(|_| {
                        ExceptionManagementError::ValidationError(
                            "Invalid date format for expires_at".to_string(),
                        )
                    })?
                    .with_timezone(&chrono::Utc);
                Ok(ExceptionDuration::TimeLimited { expires_at })
            },
        }
    }

    fn from_domain(duration: &ExceptionDuration) -> Self {
        match duration {
            ExceptionDuration::Permanent => ExceptionDurationDto::Permanent,
            ExceptionDuration::TimeLimited { expires_at } => ExceptionDurationDto::TimeLimited {
                expires_at: expires_at.to_rfc3339(),
            },
        }
    }
}

/// API response for exception request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExceptionRequestResponseDto {
    pub id: String,
    pub developer_id: String,
    pub workspace_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_file: String,
    pub violation_line: usize,
    pub violation_column: usize,
    pub rationale: String,
    pub scope: ExceptionScopeDto,
    pub duration: ExceptionDurationDto,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl ExceptionRequestResponseDto {
    fn from_domain(
        request: &crate::infrastructure::standards::exception_management::ExceptionRequest,
    ) -> Self {
        Self {
            id: request.id.clone(),
            developer_id: request.developer_id.clone(),
            workspace_id: request.workspace_id.clone(),
            standard_id: request.standard_id.clone(),
            standard_name: request.standard_name.clone(),
            violation_file: request.violation_location.file.clone(),
            violation_line: request.violation_location.line,
            violation_column: request.violation_location.column,
            rationale: request.rationale.clone(),
            scope: ExceptionScopeDto::from_domain(&request.scope),
            duration: ExceptionDurationDto::from_domain(&request.duration),
            status: format!("{:?}", request.status),
            created_at: request.created_at.to_rfc3339(),
            updated_at: request.updated_at.to_rfc3339(),
        }
    }
}

/// API response for approved exception
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovedExceptionResponseDto {
    pub id: String,
    pub request_id: String,
    pub developer_id: String,
    pub workspace_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub violation_file: String,
    pub violation_line: usize,
    pub violation_column: usize,
    pub rationale: String,
    pub scope: ExceptionScopeDto,
    pub duration: ExceptionDurationDto,
    pub approver_id: String,
    pub approval_timestamp: String,
    pub approval_notes: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl ApprovedExceptionResponseDto {
    pub fn from_domain(record: &ApprovedExceptionRecord) -> Self {
        Self {
            id: record.id.clone(),
            request_id: record.request_id.clone(),
            developer_id: record.developer_id.clone(),
            workspace_id: record.workspace_id.clone(),
            standard_id: record.standard_id.clone(),
            standard_name: record.standard_name.clone(),
            violation_file: record.violation_location.file.clone(),
            violation_line: record.violation_location.line,
            violation_column: record.violation_location.column,
            rationale: record.rationale.clone(),
            scope: ExceptionScopeDto::from_domain(&record.scope),
            duration: ExceptionDurationDto::from_domain(&record.duration),
            approver_id: record.approver_id.clone(),
            approval_timestamp: record.approval_timestamp.to_rfc3339(),
            approval_notes: record.approval_notes.clone(),
            status: format!("{:?}", record.status),
            created_at: record.created_at.to_rfc3339(),
            updated_at: record.updated_at.to_rfc3339(),
        }
    }
}

/// API error response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

/// Application state for exception management API
pub struct ExceptionManagementState {
    pub request_handler: Arc<dyn ExceptionRequestHandler>,
    pub request_repository: Arc<InMemoryExceptionRequestRepository>,
    pub approval_workflow: Arc<dyn ExceptionApprovalWorkflow>,
    pub registry: Arc<InMemoryExceptionRegistry>,
    pub matcher: Arc<dyn ExceptionMatcher>,
    pub reporter: Arc<dyn ExceptionReporter>,
}

/// Create exception request endpoint
pub async fn create_exception_request(
    State(state): State<Arc<ExceptionManagementState>>,
    Json(dto): Json<CreateExceptionRequestDto>,
) -> Result<(StatusCode, Json<ExceptionRequestResponseDto>), (StatusCode, Json<ErrorResponse>)> {
    let duration = dto.duration.to_domain().map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "ValidationError".to_string(),
                message: format!("{:?}", e),
            }),
        )
    })?;

    let location = CodeLocation::new(
        dto.violation_file,
        dto.violation_line,
        dto.violation_column,
        dto.violation_context,
    );

    let request = CreateExceptionRequest {
        developer_id: dto.developer_id,
        workspace_id: dto.workspace_id,
        standard_id: dto.standard_id,
        standard_name: dto.standard_name,
        violation_location: location,
        rationale: dto.rationale,
        scope: dto.scope.to_domain(),
        duration,
    };

    match state.request_handler.create_request(request) {
        Ok(exception_request) => {
            // Store the request in the repository
            if let Err(e) = state.request_repository.store(&exception_request) {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse {
                        error: "StorageError".to_string(),
                        message: format!("{:?}", e),
                    }),
                ));
            }

            Ok((
                StatusCode::CREATED,
                Json(ExceptionRequestResponseDto::from_domain(&exception_request)),
            ))
        },
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "ValidationError".to_string(),
                message: format!("{:?}", e),
            }),
        )),
    }
}

/// Get exception request details endpoint
pub async fn get_exception_request(
    State(state): State<Arc<ExceptionManagementState>>,
    Path(request_id): Path<String>,
) -> Result<Json<ExceptionRequestResponseDto>, (StatusCode, Json<ErrorResponse>)> {
    match state.request_repository.get_by_id(&request_id) {
        Ok(Some(request)) => Ok(Json(ExceptionRequestResponseDto::from_domain(&request))),
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "NotFound".to_string(),
                message: format!("Exception request {} not found", request_id),
            }),
        )),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "StorageError".to_string(),
                message: format!("{:?}", e),
            }),
        )),
    }
}

/// Create the exception request API router
pub fn create_request_router() -> Router<Arc<ExceptionManagementState>> {
    Router::new()
        .route("/", post(create_exception_request))
        .route("/:request_id", get(get_exception_request))
}
