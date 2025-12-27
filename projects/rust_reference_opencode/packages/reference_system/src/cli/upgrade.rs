use crate::bus::Bus;
use crate::config::config::Config;
use crate::flag::flag::Flag;
use crate::installation::Installation;

pub async fn upgrade() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = Config::global().await?;
    let method = Installation::method().await?;
    let latest = Installation::latest(&method).await.ok();
    if latest.is_none() {
        return Ok(());
    }
    let latest_version = latest.unwrap();
    if Installation::VERSION == latest_version {
        return Ok(());
    }

    if config.autoupdate == Some(false) || Flag::OPENCODE_DISABLE_AUTOUPDATE {
        return Ok(());
    }

    if config.autoupdate.as_ref().map(|s| s == "notify").unwrap_or(false) {
        Bus::publish(Installation::Event::UpdateAvailable, serde_json::json!({
            "version": latest_version
        })).await?;
        return Ok(());
    }

    if method == "unknown" {
        return Ok(());
    }

    match Installation::upgrade(&method, &latest_version).await {
        Ok(_) => {
            Bus::publish(Installation::Event::Updated, serde_json::json!({
                "version": latest_version
            })).await?;
        }
        Err(_) => {
            // Ignore upgrade errors
        }
    }

    Ok(())
}
