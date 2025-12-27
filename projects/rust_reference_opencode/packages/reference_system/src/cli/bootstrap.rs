use crate::project::bootstrap::InstanceBootstrap;
use crate::project::instance::Instance;

pub async fn bootstrap<F, Fut, T>(directory: &str, callback: F) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<T, Box<dyn std::error::Error + Send + Sync>>>,
{
    Instance::provide(
        directory,
        InstanceBootstrap,
        || async move {
            let result = callback().await?;
            Instance::dispose().await?;
            Ok(result)
        }
    ).await
}
