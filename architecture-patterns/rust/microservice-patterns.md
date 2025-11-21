# Microservice Patterns and CLI Workers

## Overview

Microservices are small, focused services with single responsibilities that communicate via well-defined interfaces. CLI workers are long-running background processes that perform asynchronous work. This guide covers patterns for building microservices and CLI workers in Rust, including service communication, resilience patterns, and deployment considerations.

## Key Concepts

- **Microservice**: A small, independently deployable service with a single responsibility
- **CLI Worker**: A long-running CLI process that processes background work
- **Service Communication**: HTTP, gRPC, or message queue-based communication
- **Resilience**: Patterns for handling failures and maintaining availability
- **Health Checks**: Endpoints for monitoring service health
- **Graceful Shutdown**: Clean shutdown of services and workers

## Microservice Architecture

### Service Structure

```rust
use axum::{
    routing::{get, post},
    Router, State, Json,
};
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    db: Arc<Database>,
    config: Arc<Config>,
}

pub async fn create_app(state: AppState) -> Router {
    Router::new()
        .route("/users", post(create_user))
        .route("/users/:id", get(get_user))
        .route("/health", get(health_check))
        .with_state(state)
}

pub async fn health_check() -> Json<HealthStatus> {
    Json(HealthStatus {
        status: "healthy".to_string(),
        timestamp: chrono::Utc::now(),
    })
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(cmd): Json<CreateUserCommand>,
) -> Result<Json<User>> {
    let user = User::new(UserId::generate(), cmd.email, cmd.name);
    state.db.save_user(&user).await?;
    Ok(Json(user))
}

pub async fn get_user(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<u64>,
) -> Result<Json<User>> {
    let user = state.db.find_user(UserId(id)).await?;
    Ok(Json(user))
}

#[tokio::main]
async fn main() -> Result<()> {
    let db = Arc::new(Database::connect("postgres://localhost/mydb").await?);
    let config = Arc::new(Config::from_env()?);
    
    let state = AppState { db, config };
    let app = create_app(state).await;

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
```

## CLI Worker Pattern

### Background Job Processing

```rust
use tokio::sync::mpsc;
use std::sync::Arc;

pub enum WorkerMessage {
    ProcessOrder(OrderId),
    SendEmail(Email),
    GenerateReport(ReportId),
    Shutdown,
}

pub struct Worker {
    rx: mpsc::Receiver<WorkerMessage>,
    db: Arc<Database>,
}

impl Worker {
    pub fn new(rx: mpsc::Receiver<WorkerMessage>, db: Arc<Database>) -> Self {
        Worker { rx, db }
    }

    pub async fn run(&mut self) -> Result<()> {
        while let Some(msg) = self.rx.recv().await {
            match msg {
                WorkerMessage::ProcessOrder(order_id) => {
                    self.process_order(order_id).await?;
                }
                WorkerMessage::SendEmail(email) => {
                    self.send_email(&email).await?;
                }
                WorkerMessage::GenerateReport(report_id) => {
                    self.generate_report(report_id).await?;
                }
                WorkerMessage::Shutdown => {
                    println!("Worker shutting down");
                    break;
                }
            }
        }
        Ok(())
    }

    async fn process_order(&self, order_id: OrderId) -> Result<()> {
        let order = self.db.find_order(order_id).await?;
        println!("Processing order: {:?}", order);
        // Process order logic
        Ok(())
    }

    async fn send_email(&self, email: &Email) -> Result<()> {
        println!("Sending email to: {}", email.0);
        // Email sending logic
        Ok(())
    }

    async fn generate_report(&self, report_id: ReportId) -> Result<()> {
        println!("Generating report: {:?}", report_id);
        // Report generation logic
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let db = Arc::new(Database::connect("postgres://localhost/mydb").await?);
    let (tx, rx) = mpsc::channel(100);

    let mut worker = Worker::new(rx, db);

    // Spawn worker task
    let worker_handle = tokio::spawn(async move {
        worker.run().await
    });

    // Send work to worker
    tx.send(WorkerMessage::ProcessOrder(OrderId(1))).await?;
    tx.send(WorkerMessage::SendEmail(Email("user@example.com".to_string()))).await?;

    // Shutdown
    tx.send(WorkerMessage::Shutdown).await?;
    worker_handle.await??;

    Ok(())
}
```

## Service Communication

### HTTP Client

```rust
use reqwest::Client;

pub struct UserServiceClient {
    client: Client,
    base_url: String,
}

impl UserServiceClient {
    pub fn new(base_url: String) -> Self {
        UserServiceClient {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn create_user(&self, cmd: CreateUserCommand) -> Result<User> {
        let response = self.client
            .post(format!("{}/users", self.base_url))
            .json(&cmd)
            .send()
            .await?;

        let user = response.json().await?;
        Ok(user)
    }

    pub async fn get_user(&self, id: UserId) -> Result<User> {
        let response = self.client
            .get(format!("{}/users/{}", self.base_url, id.0))
            .send()
            .await?;

        let user = response.json().await?;
        Ok(user)
    }
}
```

### gRPC Service

```rust
use tonic::{transport::Server, Request, Response, Status};

pub mod user_service {
    tonic::include_proto!("user_service");
}

use user_service::user_service_server::{UserService, UserServiceServer};
use user_service::{CreateUserRequest, User};

pub struct UserServiceImpl {
    db: Arc<Database>,
}

#[tonic::async_trait]
impl UserService for UserServiceImpl {
    async fn create_user(
        &self,
        request: Request<CreateUserRequest>,
    ) -> Result<Response<User>, Status> {
        let req = request.into_inner();
        
        let user = User {
            id: 1,
            email: req.email,
            name: req.name,
        };

        Ok(Response::new(user))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "0.0.0.0:50051".parse()?;
    let db = Arc::new(Database::connect("postgres://localhost/mydb").await?);
    
    let user_service = UserServiceImpl { db };

    Server::builder()
        .add_service(UserServiceServer::new(user_service))
        .serve(addr)
        .await?;

    Ok(())
}
```

### Message Queue Integration

```rust
use lapin::{Connection, ConnectionProperties};
use tokio_amqp::LapinTokioExt;

pub async fn publish_event(event: DomainEvent) -> Result<()> {
    let conn = Connection::connect(
        "amqp://guest:guest@localhost:5672",
        ConnectionProperties::default().with_tokio(),
    )
    .await?;

    let channel = conn.create_channel().await?;
    
    let payload = serde_json::to_vec(&event)?;
    channel
        .basic_publish(
            "events",
            "order.created",
            Default::default(),
            &payload,
        )
        .await?;

    Ok(())
}

pub async fn consume_events() -> Result<()> {
    let conn = Connection::connect(
        "amqp://guest:guest@localhost:5672",
        ConnectionProperties::default().with_tokio(),
    )
    .await?;

    let channel = conn.create_channel().await?;
    
    let queue = channel
        .queue_declare("order_events", Default::default())
        .await?;

    let mut consumer = channel
        .basic_consume(
            queue.name().as_str(),
            "consumer",
            Default::default(),
        )
        .await?;

    while let Some(delivery) = consumer.next().await {
        let delivery = delivery?;
        let event: DomainEvent = serde_json::from_slice(&delivery.data)?;
        println!("Received event: {:?}", event);
        delivery.ack(Default::default()).await?;
    }

    Ok(())
}
```

## Resilience Patterns

### Retry with Exponential Backoff

```rust
use std::time::Duration;

pub async fn retry_with_backoff<F, T, E>(
    mut f: F,
    max_retries: u32,
) -> Result<T, E>
where
    F: FnMut() -> futures::future::BoxFuture<'static, Result<T, E>>,
{
    let mut retries = 0;
    
    loop {
        match f().await {
            Ok(result) => return Ok(result),
            Err(e) if retries < max_retries => {
                let backoff = Duration::from_millis(2_u64.pow(retries) * 100);
                println!("Retry {} after {:?}", retries + 1, backoff);
                tokio::time::sleep(backoff).await;
                retries += 1;
            }
            Err(e) => return Err(e),
        }
    }
}

// Usage
let result = retry_with_backoff(
    || Box::pin(async { call_external_service().await }),
    3,
).await?;
```

### Circuit Breaker

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

pub enum CircuitState {
    Closed,
    Open,
    HalfOpen,
}

pub struct CircuitBreaker {
    failure_count: Arc<AtomicU32>,
    failure_threshold: u32,
    state: CircuitState,
}

impl CircuitBreaker {
    pub fn new(failure_threshold: u32) -> Self {
        CircuitBreaker {
            failure_count: Arc::new(AtomicU32::new(0)),
            failure_threshold,
            state: CircuitState::Closed,
        }
    }

    pub async fn call<F, T>(&mut self, f: F) -> Result<T>
    where
        F: FnOnce() -> futures::future::BoxFuture<'static, Result<T>>,
    {
        match self.state {
            CircuitState::Open => {
                Err("Circuit breaker is open".into())
            }
            CircuitState::Closed | CircuitState::HalfOpen => {
                match f().await {
                    Ok(result) => {
                        self.failure_count.store(0, Ordering::SeqCst);
                        self.state = CircuitState::Closed;
                        Ok(result)
                    }
                    Err(e) => {
                        let count = self.failure_count.fetch_add(1, Ordering::SeqCst) + 1;
                        if count >= self.failure_threshold {
                            self.state = CircuitState::Open;
                        }
                        Err(e)
                    }
                }
            }
        }
    }
}
```

## Graceful Shutdown

### Signal Handling

```rust
use tokio::signal;

pub async fn run_with_graceful_shutdown() -> Result<()> {
    let shutdown = signal::ctrl_c();
    
    tokio::select! {
        _ = shutdown => {
            println!("Received shutdown signal");
            cleanup().await?;
        }
        result = main_service() => {
            result?;
        }
    }

    Ok(())
}

pub async fn main_service() -> Result<()> {
    loop {
        // Service logic
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}

async fn cleanup() -> Result<()> {
    println!("Cleaning up resources...");
    // Close database connections, flush logs, etc.
    Ok(())
}
```

### Shutdown Broadcast

```rust
use tokio::sync::broadcast;

pub struct ServiceManager {
    shutdown_tx: broadcast::Sender<()>,
}

impl ServiceManager {
    pub fn new() -> Self {
        let (shutdown_tx, _) = broadcast::channel(1);
        ServiceManager { shutdown_tx }
    }

    pub async fn run_service(&self, name: &str) -> Result<()> {
        let mut shutdown_rx = self.shutdown_tx.subscribe();
        
        loop {
            tokio::select! {
                _ = shutdown_rx.recv() => {
                    println!("Service {} shutting down", name);
                    break;
                }
                _ = tokio::time::sleep(tokio::time::Duration::from_secs(1)) => {
                    println!("Service {} running", name);
                }
            }
        }

        Ok(())
    }

    pub async fn shutdown(&self) {
        let _ = self.shutdown_tx.send(());
    }
}
```

## Health Checks

### Liveness and Readiness Probes

```rust
use axum::{
    routing::get,
    Router, Json,
};

#[derive(serde::Serialize)]
pub struct HealthStatus {
    pub status: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub async fn liveness_check() -> Json<HealthStatus> {
    Json(HealthStatus {
        status: "alive".to_string(),
        timestamp: chrono::Utc::now(),
    })
}

pub async fn readiness_check(State(state): State<AppState>) -> Result<Json<HealthStatus>> {
    // Check if service is ready to handle requests
    state.db.ping().await?;
    
    Ok(Json(HealthStatus {
        status: "ready".to_string(),
        timestamp: chrono::Utc::now(),
    }))
}

pub fn health_routes() -> Router {
    Router::new()
        .route("/live", get(liveness_check))
        .route("/ready", get(readiness_check))
}
```

## Best Practices

1. **Single Responsibility**: Each service should have one reason to change
2. **Clear Contracts**: Define clear interfaces between services
3. **Resilience**: Implement retry logic and circuit breakers
4. **Monitoring**: Provide health checks and observability
5. **Graceful Shutdown**: Handle signals for clean shutdown
6. **Configuration**: Support environment-based configuration
7. **Logging**: Implement structured logging for debugging
8. **Testing**: Test service communication with integration tests

## Common Pitfalls

- **Tight Coupling**: Avoid direct dependencies between services
- **No Resilience**: Always implement retry and circuit breaker patterns
- **Poor Monitoring**: Provide health checks and observability
- **Hard Shutdown**: Always implement graceful shutdown
- **Configuration Hardcoding**: Use environment variables for configuration

## Related Topics

- [CLI Architecture Patterns](./cli-architecture-patterns.md) - CLI-specific patterns
- [Dependency Inversion](./dependency-inversion.md) - Service abstraction
- [Async Concurrency](../best-practices/async-concurrency.md) - Async patterns

