use crate::application::dto::CreateTaskRequest;
use crate::application::use_cases::{
    CompleteTaskUseCase, CreateTaskUseCase, DeleteTaskUseCase, GetTaskUseCase, ListTasksUseCase,
};
use crate::domain::value_objects::TaskId;
use crate::infrastructure::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use uuid::Uuid;

/// Build task routes.
pub fn task_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_tasks).post(create_task))
        .route("/:id", get(get_task).delete(delete_task))
        .route("/:id/complete", patch(complete_task))
}

/// List all tasks.
async fn list_tasks(State(state): State<AppState>) -> Result<Json<serde_json::Value>, AppError> {
    let use_case = ListTasksUseCase::new(state.task_repository);
    let tasks = use_case.execute().await?;
    Ok(Json(serde_json::json!(tasks)))
}

/// Get a single task by ID.
async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let task_id = TaskId::from_uuid(id);
    let use_case = GetTaskUseCase::new(state.task_repository);
    
    match use_case.execute(task_id).await? {
        Some(task) => Ok(Json(serde_json::json!(task))),
        None => Err(AppError::NotFound("Task not found".to_string())),
    }
}

/// Create a new task.
async fn create_task(
    State(state): State<AppState>,
    Json(request): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let use_case = CreateTaskUseCase::new(state.task_repository);
    let task = use_case.execute(request).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!(task))))
}

/// Mark a task as completed.
async fn complete_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let task_id = TaskId::from_uuid(id);
    let use_case = CompleteTaskUseCase::new(state.task_repository);
    
    match use_case.execute(task_id).await? {
        Some(task) => Ok(Json(serde_json::json!(task))),
        None => Err(AppError::NotFound("Task not found".to_string())),
    }
}

/// Delete a task.
async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let task_id = TaskId::from_uuid(id);
    let use_case = DeleteTaskUseCase::new(state.task_repository);
    
    if use_case.execute(task_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound("Task not found".to_string()))
    }
}

/// Application error type with HTTP status code mapping.
#[derive(Debug)]
enum AppError {
    NotFound(String),
    BadRequest(String),
    Internal(anyhow::Error),
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        // Check if it's a domain error
        if let Some(task_error) = err.downcast_ref::<crate::domain::entities::TaskError>() {
            return AppError::BadRequest(task_error.to_string());
        }
        AppError::Internal(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Internal(err) => {
                tracing::error!("Internal error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                )
            }
        };

        let body = Json(serde_json::json!({
            "error": message
        }));

        (status, body).into_response()
    }
}
