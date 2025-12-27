use std::time::Duration;
use tokio::time::timeout;

pub async fn with_timeout<T, F, Fut>(
    future: F,
    duration: Duration,
) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<T, Box<dyn std::error::Error + Send + Sync>>>,
{
    let result = timeout(duration, future()).await?;
    result
}
