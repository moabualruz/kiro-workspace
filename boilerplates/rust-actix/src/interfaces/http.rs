use crate::application::dto::CreateTaskRequest;
use crate::application::use_cases::{
    CompleteTaskUseCase, CreateTaskUseCase, DeleteTaskUseCase, GetTaskUseCase, ListTasksUseCase,
};
use crate::domain::value_objects::TaskId;
use crate::infrastructure::AppState;
use actix_web::{delete, get, patch, post, web, HttpResponse, Responder};
use uuid::Uuid;

#[get("/tasks")]
async fn list_tasks(state: web::Data<AppState>) -> impl Responder {
    let use_case = ListTasksUseCase::new(state.task_repository.clone());
    
    match use_case.execute() {
        Ok(tasks) => HttpResponse::Ok().json(tasks),
        Err(e) => {
            log::error!("Failed to list tasks: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to list tasks"
            }))
        }
    }
}

#[get("/tasks/{id}")]
async fn get_task(state: web::Data<AppState>, id: web::Path<Uuid>) -> impl Responder {
    let task_id = TaskId::from_uuid(*id);
    let use_case = GetTaskUseCase::new(state.task_repository.clone());
    
    match use_case.execute(task_id) {
        Ok(Some(task)) => HttpResponse::Ok().json(task),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Task not found"
        })),
        Err(e) => {
            log::error!("Failed to get task: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to get task"
            }))
        }
    }
}

#[post("/tasks")]
async fn create_task(
    state: web::Data<AppState>,
    request: web::Json<CreateTaskRequest>,
) -> impl Responder {
    let use_case = CreateTaskUseCase::new(state.task_repository.clone());
    
    match use_case.execute(request.into_inner()) {
        Ok(task) => HttpResponse::Created().json(task),
        Err(e) => {
            if let Some(task_error) = e.downcast_ref::<crate::domain::entities::TaskError>() {
                return HttpResponse::BadRequest().json(serde_json::json!({
                    "error": task_error.to_string()
                }));
            }
            log::error!("Failed to create task: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create task"
            }))
        }
    }
}

#[patch("/tasks/{id}/complete")]
async fn complete_task(state: web::Data<AppState>, id: web::Path<Uuid>) -> impl Responder {
    let task_id = TaskId::from_uuid(*id);
    let use_case = CompleteTaskUseCase::new(state.task_repository.clone());
    
    match use_case.execute(task_id) {
        Ok(Some(task)) => HttpResponse::Ok().json(task),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Task not found"
        })),
        Err(e) => {
            if let Some(task_error) = e.downcast_ref::<crate::domain::entities::TaskError>() {
                return HttpResponse::Conflict().json(serde_json::json!({
                    "error": task_error.to_string()
                }));
            }
            log::error!("Failed to complete task: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to complete task"
            }))
        }
    }
}

#[delete("/tasks/{id}")]
async fn delete_task(state: web::Data<AppState>, id: web::Path<Uuid>) -> impl Responder {
    let task_id = TaskId::from_uuid(*id);
    let use_case = DeleteTaskUseCase::new(state.task_repository.clone());
    
    match use_case.execute(task_id) {
        Ok(true) => HttpResponse::NoContent().finish(),
        Ok(false) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Task not found"
        })),
        Err(e) => {
            log::error!("Failed to delete task: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete task"
            }))
        }
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(list_tasks)
        .service(get_task)
        .service(create_task)
        .service(complete_task)
        .service(delete_task);
}
