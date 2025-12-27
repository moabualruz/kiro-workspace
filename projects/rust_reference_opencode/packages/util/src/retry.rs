use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;

#[derive(Clone)]
pub struct RetryOptions<F> {
    pub attempts: usize,
    pub delay: Duration,
    pub factor: f64,
    pub max_delay: Duration,
    pub retry_if: F,
}

impl<F> Default for RetryOptions<F>
where
    F: Fn(&Box<dyn std::error::Error + Send + Sync>) -> bool + Clone,
{
    fn default() -> Self {
        Self {
            attempts: 3,
            delay: Duration::from_millis(500),
            factor: 2.0,
            max_delay: Duration::from_millis(10000),
            retry_if: is_transient_error,
        }
    }
}

const TRANSIENT_MESSAGES: &[&str] = &[
    "load failed",
    "network connection was lost",
    "network request failed",
    "failed to fetch",
    "econnreset",
    "econnrefused",
    "etimedout",
    "socket hang up",
];

pub fn is_transient_error(error: &Box<dyn std::error::Error + Send + Sync>) -> bool {
    let message = error.to_string().to_lowercase();
    TRANSIENT_MESSAGES.iter().any(|m| message.contains(m))
}

pub async fn retry<F, Fut, T>(
    f: F,
    options: Option<RetryOptions<impl Fn(&Box<dyn std::error::Error + Send + Sync>) -> bool + Clone>>,
) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<T, Box<dyn std::error::Error + Send + Sync>>>,
{
    let options = options.unwrap_or_default();

    let mut last_error = None;

    for attempt in 0..options.attempts {
        match f().await {
            Ok(result) => return Ok(result),
            Err(error) => {
                last_error = Some(error.clone());
                if attempt == options.attempts - 1 || !(options.retry_if)(&error) {
                    return Err(error);
                }
                let wait = Duration::from_millis(
                    ((options.delay.as_millis() as f64) * options.factor.powi(attempt as i32)) as u64
                ).min(options.max_delay);
                sleep(wait).await;
            }
        }
    }

    Err(last_error.unwrap())
}
