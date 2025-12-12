use async_trait::async_trait;
use reqwest::{Client, Response, StatusCode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time::Instant;

/// HTTP client for {{ServiceName}} API.
/// Implements resilience patterns: retry logic, circuit breaker, timeout handling.
pub struct {{ServiceName}}ApiClient {
    client: Client,
    base_url: String,
    api_key: Option<String>,
    circuit_breaker: Arc<RwLock<CircuitBreakerState>>,
}

impl {{ServiceName}}ApiClient {
    pub fn new(
        base_url: String,
        timeout: Duration,
        max_retries: u32,
        api_key: Option<String>,
    ) -> Result<Self, ApiClientError> {
        let client = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| ApiClientError::ConfigError(e.to_string()))?;

        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            circuit_breaker: Arc::new(RwLock::new(CircuitBreakerState::new(
                5,
                Duration::from_secs(30),
            ))),
        })
    }

    /// Execute GET request
    pub async fn get<T>(&self, path: &str) -> Result<T, ApiClientError>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.request("GET", path, None::<&()>).await
    }

    /// Execute POST request
    pub async fn post<T, D>(&self, path: &str, data: &D) -> Result<T, ApiClientError>
    where
        T: for<'de> Deserialize<'de>,
        D: Serialize,
    {
        self.request("POST", path, Some(data)).await
    }

    /// Execute PUT request
    pub async fn put<T, D>(&self, path: &str, data: &D) -> Result<T, ApiClientError>
    where
        T: for<'de> Deserialize<'de>,
        D: Serialize,
    {
        self.request("PUT", path, Some(data)).await
    }

    /// Execute PATCH request
    pub async fn patch<T, D>(&self, path: &str, data: &D) -> Result<T, ApiClientError>
    where
        T: for<'de> Deserialize<'de>,
        D: Serialize,
    {
        self.request("PATCH", path, Some(data)).await
    }

    /// Execute DELETE request
    pub async fn delete<T>(&self, path: &str) -> Result<T, ApiClientError>
    where
        T: for<'de> Deserialize<'de>,
    {
        self.request("DELETE", path, None::<&()>).await
    }

    /// Execute HTTP request with resilience patterns
    async fn request<T, D>(
        &self,
        method: &str,
        path: &str,
        data: Option<&D>,
    ) -> Result<T, ApiClientError>
    where
        T: for<'de> Deserialize<'de>,
        D: Serialize,
    {
        // Check circuit breaker
        self.check_circuit_breaker().await?;

        let url = format!("{}/{}", self.base_url, path.trim_start_matches('/'));
        let mut retries = 0;
        let max_retries = 3;

        loop {
            match self.execute_request(method, &url, data).await {
                Ok(response) => {
                    self.record_success().await;
                    return self.parse_response(response).await;
                }
                Err(e) if retries < max_retries && e.is_retryable() => {
                    retries += 1;
                    let delay = Duration::from_millis(100 * 2_u64.pow(retries));
                    tokio::time::sleep(delay).await;
                }
                Err(e) => {
                    self.record_failure().await;
                    return Err(e);
                }
            }
        }
    }

    /// Execute single HTTP request
    async fn execute_request<D>(
        &self,
        method: &str,
        url: &str,
        data: Option<&D>,
    ) -> Result<Response, ApiClientError>
    where
        D: Serialize,
    {
        let mut request = match method {
            "GET" => self.client.get(url),
            "POST" => self.client.post(url),
            "PUT" => self.client.put(url),
            "PATCH" => self.client.patch(url),
            "DELETE" => self.client.delete(url),
            _ => return Err(ApiClientError::InvalidMethod(method.to_string())),
        };

        // Add headers
        request = request
            .header("Content-Type", "application/json")
            .header("Accept", "application/json");

        if let Some(api_key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", api_key));
        }

        // Add body for POST/PUT/PATCH
        if let Some(body) = data {
            request = request.json(body);
        }

        request
            .send()
            .await
            .map_err(|e| ApiClientError::NetworkError(e.to_string()))
    }

    /// Parse HTTP response
    async fn parse_response<T>(&self, response: Response) -> Result<T, ApiClientError>
    where
        T: for<'de> Deserialize<'de>,
    {
        let status = response.status();

        if !status.is_success() {
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| String::from("Unable to read response"));
            return Err(ApiClientError::HttpError {
                status_code: status.as_u16(),
                body,
            });
        }

        response
            .json::<T>()
            .await
            .map_err(|e| ApiClientError::ParseError(e.to_string()))
    }

    /// Check circuit breaker state
    async fn check_circuit_breaker(&self) -> Result<(), ApiClientError> {
        let breaker = self.circuit_breaker.read().await;
        if breaker.is_open() {
            return Err(ApiClientError::CircuitBreakerOpen);
        }
        Ok(())
    }

    /// Record successful request
    async fn record_success(&self) {
        let mut breaker = self.circuit_breaker.write().await;
        breaker.record_success();
    }

    /// Record failed request
    async fn record_failure(&self) {
        let mut breaker = self.circuit_breaker.write().await;
        breaker.record_failure();
    }

    // Add domain-specific methods here
    // Example:
    // pub async fn get_{{resource}}(&self, id: &str) -> Result<{{Resource}}Response, ApiClientError> {
    //     self.get(&format!("/{{resources}}/{}", id)).await
    // }
    //
    // pub async fn create_{{resource}}(&self, data: &Create{{Resource}}Request) -> Result<{{Resource}}Response, ApiClientError> {
    //     self.post("/{{resources}}", data).await
    // }
    //
    // pub async fn update_{{resource}}(&self, id: &str, data: &Update{{Resource}}Request) -> Result<{{Resource}}Response, ApiClientError> {
    //     self.put(&format!("/{{resources}}/{}", id), data).await
    // }
    //
    // pub async fn delete_{{resource}}(&self, id: &str) -> Result<(), ApiClientError> {
    //     self.delete(&format!("/{{resources}}/{}", id)).await
    // }
}

/// Circuit breaker state
struct CircuitBreakerState {
    failure_count: u32,
    failure_threshold: u32,
    recovery_timeout: Duration,
    last_failure_time: Option<Instant>,
    is_open: bool,
}

impl CircuitBreakerState {
    fn new(failure_threshold: u32, recovery_timeout: Duration) -> Self {
        Self {
            failure_count: 0,
            failure_threshold,
            recovery_timeout,
            last_failure_time: None,
            is_open: false,
        }
    }

    fn is_open(&self) -> bool {
        if !self.is_open {
            return false;
        }

        // Check if recovery timeout has passed
        if let Some(last_failure) = self.last_failure_time {
            if last_failure.elapsed() >= self.recovery_timeout {
                return false; // Try half-open state
            }
        }

        true
    }

    fn record_success(&mut self) {
        self.failure_count = 0;
        self.is_open = false;
        self.last_failure_time = None;
    }

    fn record_failure(&mut self) {
        self.failure_count += 1;
        self.last_failure_time = Some(Instant::now());

        if self.failure_count >= self.failure_threshold {
            self.is_open = true;
            eprintln!("Circuit breaker opened");
        }
    }
}

/// API client error types
#[derive(Debug, thiserror::Error)]
pub enum ApiClientError {
    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("HTTP error {status_code}: {body}")]
    HttpError { status_code: u16, body: String },

    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Circuit breaker is open")]
    CircuitBreakerOpen,

    #[error("Invalid HTTP method: {0}")]
    InvalidMethod(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),
}

impl ApiClientError {
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            ApiClientError::NetworkError(_)
                | ApiClientError::HttpError {
                    status_code: 500..=599,
                    ..
                }
        )
    }

    pub fn is_network_error(&self) -> bool {
        matches!(self, ApiClientError::NetworkError(_))
    }

    pub fn is_client_error(&self) -> bool {
        matches!(
            self,
            ApiClientError::HttpError {
                status_code: 400..=499,
                ..
            }
        )
    }

    pub fn is_server_error(&self) -> bool {
        matches!(
            self,
            ApiClientError::HttpError {
                status_code: 500..=599,
                ..
            }
        )
    }
}
