// Axum imports
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use utoipa::{OpenApi, ToSchema};

// Actix imports (alternative)
// use actix_web::{delete, get, post, put, web, HttpResponse, Responder};
// use actix_web::http::StatusCode;

use crate::application::commands::{
    Create{{EntityName}}Command, Delete{{EntityName}}Command, Update{{EntityName}}Command,
};
use crate::application::queries::{Get{{EntityName}}Query, List{{EntityName}}sQuery};
use crate::application::use_cases::{
    Create{{EntityName}}UseCase, Delete{{EntityName}}UseCase, Get{{EntityName}}UseCase,
    List{{EntityName}}sUseCase, Update{{EntityName}}UseCase,
};
use crate::domain::errors::{DomainError, NotFoundError, ValidationError};
use crate::interfaces::http::dto::{
    Create{{EntityName}}Request, Update{{EntityName}}Request, {{EntityName}}Response,
};

/// REST Controller for {{EntityName}} operations.
///
/// This controller is a primary adapter in hexagonal architecture.
/// It handles HTTP requests/responses and delegates business logic to use cases.
///
/// Responsibilities:
/// - Route HTTP requests to appropriate handlers
/// - Validate incoming requests
/// - Invoke application layer use cases
/// - Map domain results to HTTP responses
/// - Handle errors and return appropriate status codes

// ============================================================================
// Axum Implementation
// ============================================================================

/// Application state containing use cases
#[derive(Clone)]
pub struct AppState {
    pub create_{{entity_name}}_use_case: Arc<Create{{EntityName}}UseCase>,
    pub get_{{entity_name}}_use_case: Arc<Get{{EntityName}}UseCase>,
    pub update_{{entity_name}}_use_case: Arc<Update{{EntityName}}UseCase>,
    pub delete_{{entity_name}}_use_case: Arc<Delete{{EntityName}}UseCase>,
    pub list_{{entity_name}}s_use_case: Arc<List{{EntityName}}sUseCase>,
}

/// Configure {{entityName}} routes
pub fn configure_routes(state: AppState) -> Router {
    Router::new()
        .route("/api/v1/{{entity-name}}s", post(create_{{entity_name}}))
        .route("/api/v1/{{entity-name}}s/:id", get(get_{{entity_name}}))
        .route("/api/v1/{{entity-name}}s", get(list_{{entity_name}}s))
        .route("/api/v1/{{entity-name}}s/:id", put(update_{{entity_name}}))
        .route("/api/v1/{{entity-name}}s/:id", delete(delete_{{entity_name}}))
        .with_state(state)
}

/// Create a new {{entityName}}.
///
/// # Errors
/// Returns HTTP 400 for validation errors, 500 for internal errors
#[utoipa::path(
    post,
    path = "/api/v1/{{entity-name}}s",
    tag = "{{EntityName}}",
    request_body = Create{{EntityName}}Request,
    responses(
        (status = 201, description = "{{EntityName}} created successfully", body = {{EntityName}}Response),
        (status = 400, description = "Invalid request data"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn create_{{entity_name}}(
    State(state): State<AppState>,
    Json(request): Json<Create{{EntityName}}Request>,
) -> Result<(StatusCode, Json<{{EntityName}}Response>), AppError> {
    let command = Create{{EntityName}}Command {
        title: request.title,
        description: request.description,
        // Add other fields as needed
    };

    let {{entity_name}} = state
        .create_{{entity_name}}_use_case
        .execute(command)
        .await
        .map_err(AppError::from)?;

    let response = {{EntityName}}Response::from_domain(&{{entity_name}});
    Ok((StatusCode::CREATED, Json(response)))
}

/// Get a {{entityName}} by ID.
///
/// # Errors
/// Returns HTTP 404 if not found, 500 for internal errors
#[utoipa::path(
    get,
    path = "/api/v1/{{entity-name}}s/{id}",
    tag = "{{EntityName}}",
    params(
        ("id" = String, Path, description = "{{EntityName}} ID")
    ),
    responses(
        (status = 200, description = "{{EntityName}} found", body = {{EntityName}}Response),
        (status = 404, description = "{{EntityName}} not found"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn get_{{entity_name}}(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<{{EntityName}}Response>, AppError> {
    let query = Get{{EntityName}}Query { id };

    let {{entity_name}} = state
        .get_{{entity_name}}_use_case
        .execute(query)
        .await
        .map_err(AppError::from)?;

    let response = {{EntityName}}Response::from_domain(&{{entity_name}});
    Ok(Json(response))
}

/// Pagination query parameters
#[derive(Debug, Deserialize, ToSchema)]
pub struct PaginationParams {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_page() -> u32 {
    1
}

fn default_limit() -> u32 {
    10
}

/// List all {{entityName}}s with optional pagination.
///
/// # Errors
/// Returns HTTP 500 for internal errors
#[utoipa::path(
    get,
    path = "/api/v1/{{entity-name}}s",
    tag = "{{EntityName}}",
    params(
        ("page" = Option<u32>, Query, description = "Page number"),
        ("limit" = Option<u32>, Query, description = "Items per page")
    ),
    responses(
        (status = 200, description = "{{EntityName}}s retrieved successfully", body = Vec<{{EntityName}}Response>),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn list_{{entity_name}}s(
    State(state): State<AppState>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<Vec<{{EntityName}}Response>>, AppError> {
    let query = List{{EntityName}}sQuery {
        page: params.page,
        limit: params.limit,
    };

    let {{entity_name}}s = state
        .list_{{entity_name}}s_use_case
        .execute(query)
        .await
        .map_err(AppError::from)?;

    let responses: Vec<{{EntityName}}Response> = {{entity_name}}s
        .iter()
        .map({{EntityName}}Response::from_domain)
        .collect();

    Ok(Json(responses))
}

/// Update an existing {{entityName}}.
///
/// # Errors
/// Returns HTTP 404 if not found, 400 for validation errors, 500 for internal errors
#[utoipa::path(
    put,
    path = "/api/v1/{{entity-name}}s/{id}",
    tag = "{{EntityName}}",
    params(
        ("id" = String, Path, description = "{{EntityName}} ID")
    ),
    request_body = Update{{EntityName}}Request,
    responses(
        (status = 200, description = "{{EntityName}} updated successfully", body = {{EntityName}}Response),
        (status = 400, description = "Invalid request data"),
        (status = 404, description = "{{EntityName}} not found"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn update_{{entity_name}}(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<Update{{EntityName}}Request>,
) -> Result<Json<{{EntityName}}Response>, AppError> {
    let command = Update{{EntityName}}Command {
        id,
        title: request.title,
        description: request.description,
        // Add other fields as needed
    };

    let {{entity_name}} = state
        .update_{{entity_name}}_use_case
        .execute(command)
        .await
        .map_err(AppError::from)?;

    let response = {{EntityName}}Response::from_domain(&{{entity_name}});
    Ok(Json(response))
}

/// Delete a {{entityName}}.
///
/// # Errors
/// Returns HTTP 404 if not found, 500 for internal errors
#[utoipa::path(
    delete,
    path = "/api/v1/{{entity-name}}s/{id}",
    tag = "{{EntityName}}",
    params(
        ("id" = String, Path, description = "{{EntityName}} ID")
    ),
    responses(
        (status = 204, description = "{{EntityName}} deleted successfully"),
        (status = 404, description = "{{EntityName}} not found"),
        (status = 500, description = "Internal server error"),
    )
)]
pub async fn delete_{{entity_name}}(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    let command = Delete{{EntityName}}Command { id };

    state
        .delete_{{entity_name}}_use_case
        .execute(command)
        .await
        .map_err(AppError::from)?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Error Handling
// ============================================================================

/// Application error wrapper for HTTP responses
#[derive(Debug)]
pub struct AppError {
    pub status: StatusCode,
    pub message: String,
}

impl From<DomainError> for AppError {
    fn from(error: DomainError) -> Self {
        match error {
            DomainError::NotFound(msg) => AppError {
                status: StatusCode::NOT_FOUND,
                message: msg,
            },
            DomainError::Validation(msg) => AppError {
                status: StatusCode::BAD_REQUEST,
                message: msg,
            },
            DomainError::Internal(msg) => AppError {
                status: StatusCode::INTERNAL_SERVER_ERROR,
                message: msg,
            },
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = Json(serde_json::json!({
            "error": self.message
        }));

        (self.status, body).into_response()
    }
}

// ============================================================================
// Actix Alternative Implementation
// ============================================================================

/*
use actix_web::{web, HttpResponse, Responder};

/// Configure {{entityName}} routes for Actix
pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1/{{entity-name}}s")
            .route("", web::post().to(create_{{entity_name}}))
            .route("/{id}", web::get().to(get_{{entity_name}}))
            .route("", web::get().to(list_{{entity_name}}s))
            .route("/{id}", web::put().to(update_{{entity_name}}))
            .route("/{id}", web::delete().to(delete_{{entity_name}})),
    );
}

#[post("")]
async fn create_{{entity_name}}(
    request: web::Json<Create{{EntityName}}Request>,
    use_case: web::Data<Create{{EntityName}}UseCase>,
) -> impl Responder {
    let command = Create{{EntityName}}Command {
        title: request.title.clone(),
        description: request.description.clone(),
    };

    match use_case.execute(command).await {
        Ok({{entity_name}}) => {
            let response = {{EntityName}}Response::from_domain(&{{entity_name}});
            HttpResponse::Created().json(response)
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

#[get("/{id}")]
async fn get_{{entity_name}}(
    id: web::Path<String>,
    use_case: web::Data<Get{{EntityName}}UseCase>,
) -> impl Responder {
    let query = Get{{EntityName}}Query { id: id.into_inner() };

    match use_case.execute(query).await {
        Ok({{entity_name}}) => {
            let response = {{EntityName}}Response::from_domain(&{{entity_name}});
            HttpResponse::Ok().json(response)
        }
        Err(DomainError::NotFound(msg)) => HttpResponse::NotFound().json(serde_json::json!({
            "error": msg
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": e.to_string()
        })),
    }
}

// Similar implementations for list, update, and delete...
*/

// ============================================================================
// OpenAPI Documentation
// ============================================================================

#[derive(OpenApi)]
#[openapi(
    paths(
        create_{{entity_name}},
        get_{{entity_name}},
        list_{{entity_name}}s,
        update_{{entity_name}},
        delete_{{entity_name}},
    ),
    components(
        schemas(Create{{EntityName}}Request, Update{{EntityName}}Request, {{EntityName}}Response, PaginationParams)
    ),
    tags(
        (name = "{{EntityName}}", description = "{{EntityName}} management endpoints")
    )
)]
pub struct ApiDoc;
