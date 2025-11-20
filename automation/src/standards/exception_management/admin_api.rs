use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::standards::exception_management::{
    ExceptionApprovalWorkflow, InMemoryExceptionRegistry,
    InMemoryExceptionRequestRepository,
};
use crate::standards::exception_management::repository::ExceptionRequestRepository;
use crate::standards::exception_management::registry::ExceptionRegistry;

use super::api::{ApprovedExceptionResponseDto, ErrorResponse, ExceptionManagementState};

/// API request for approving an exception
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproveExceptionDto {
    pub approver_id: String,
    pub notes: Option<String>,
}

/// API request for rejecting an exception
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectExceptionDto {
    pub approver_id: String,
    pub reason: String,
}

/// API request for requesting modifications
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestModificationsDto {
    pub approver_id: String,
    pub feedback: String,
}

/// API response for pending requests dashboard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingRequestDto {
    pub id: String,
    pub developer_id: String,
    pub standard_id: String,
    pub standard_name: String,
    pub rationale: String,
    pub scope: String,
    pub created_at: String,
}

/// Approve exception endpoint
pub async fn approve_exception(
    State(state): State<Arc<ExceptionManagementState>>,
    Path(request_id): Path<String>,
    Json(dto): Json<ApproveExceptionDto>,
) -> Result<(StatusCode, Json<ApprovedExceptionResponseDto>), (StatusCode, Json<ErrorResponse>)> {
    // Get the request from repository
    let request = match state.request_repository.get_by_id(&request_id) {
        Ok(Some(req)) => req,
        Ok(None) => {
            return Err((
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "NotFound".to_string(),
                    message: format!("Exception request {} not found", request_id),
                }),
            ))
        }
        Err(e) => {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "StorageError".to_string(),
                    message: format!("{:?}", e),
                }),
            ))
        }
    };

    // Approve the exception
    match state
        .approval_workflow
        .approve_exception(&request_id, &dto.approver_id, dto.notes)
    {
        Ok(approved_record) => {
            // Store the approved exception in the registry
            if let Err(e) = state.registry.register_exception(&approved_record) {
                return Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse {
                        error: "StorageError".to_string(),
                        message: format!("{:?}", e),
                    }),
                ));
            }

            Ok((
                StatusCode::OK,
                Json(ApprovedExceptionResponseDto::from_domain(&approved_record)),
            ))
        }
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "ApprovalError".to_string(),
                message: format!("{:?}", e),
            }),
        )),
    }
}

/// Reject exception endpoint
pub async fn reject_exception(
    State(state): State<Arc<ExceptionManagementState>>,
    Path(request_id): Path<String>,
    Json(dto): Json<RejectExceptionDto>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<ErrorResponse>)> {
    let reason = dto.reason.clone();
    match state
        .approval_workflow
        .reject_exception(&request_id, &dto.approver_id, dto.reason)
    {
        Ok(_) => {
            Ok((
                StatusCode::OK,
                Json(serde_json::json!({
                    "status": "rejected",
                    "request_id": request_id,
                    "reason": reason
                })),
            ))
        }
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "RejectionError".to_string(),
                message: format!("{:?}", e),
            }),
        )),
    }
}

/// Request modifications endpoint
pub async fn request_modifications(
    State(state): State<Arc<ExceptionManagementState>>,
    Path(request_id): Path<String>,
    Json(dto): Json<RequestModificationsDto>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<ErrorResponse>)> {
    let feedback = dto.feedback.clone();
    match state
        .approval_workflow
        .request_modifications(&request_id, &dto.approver_id, dto.feedback)
    {
        Ok(_) => {
            Ok((
                StatusCode::OK,
                Json(serde_json::json!({
                    "status": "modification_requested",
                    "request_id": request_id,
                    "feedback": feedback
                })),
            ))
        }
        Err(e) => Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "ModificationRequestError".to_string(),
                message: format!("{:?}", e),
            }),
        )),
    }
}

/// Get pending requests endpoint
pub async fn get_pending_requests(
    State(state): State<Arc<ExceptionManagementState>>,
    Path(admin_id): Path<String>,
) -> Result<Json<Vec<PendingRequestDto>>, (StatusCode, Json<ErrorResponse>)> {
    match state.approval_workflow.get_pending_requests(&admin_id) {
        Ok(requests) => {
            let pending_dtos: Vec<PendingRequestDto> = requests
                .iter()
                .map(|req| PendingRequestDto {
                    id: req.id.clone(),
                    developer_id: req.developer_id.clone(),
                    standard_id: req.standard_id.clone(),
                    standard_name: req.standard_name.clone(),
                    rationale: req.rationale.clone(),
                    scope: format!("{:?}", req.scope),
                    created_at: req.created_at.to_rfc3339(),
                })
                .collect();

            Ok(Json(pending_dtos))
        }
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "QueryError".to_string(),
                message: format!("{:?}", e),
            }),
        )),
    }
}

/// Create the admin API router
pub fn create_admin_router() -> Router<Arc<ExceptionManagementState>> {
    Router::new()
        .route("/pending/:admin_id", get(get_pending_requests))
        .route("/approve/:request_id", post(approve_exception))
        .route("/reject/:request_id", post(reject_exception))
        .route("/modify/:request_id", post(request_modifications))
}
