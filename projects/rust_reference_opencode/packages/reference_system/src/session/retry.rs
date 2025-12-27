use crate::session::message_v2::MessageV2;
use tokio::time::{sleep, Duration};
use std::collections::HashMap;

pub mod session_retry {
    use super::*;

    pub const RETRY_INITIAL_DELAY: u64 = 2000;
    pub const RETRY_BACKOFF_FACTOR: f64 = 2.0;
    pub const RETRY_MAX_DELAY_NO_HEADERS: u64 = 30_000;

    pub async fn sleep_ms(ms: u64, abort_rx: tokio::sync::watch::Receiver<bool>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(ms)) => Ok(()),
            _ = abort_rx.changed() => Err("Aborted".into()),
        }
    }

    pub fn delay(attempt: u32, error: Option<&MessageV2::APIError>) -> u64 {
        if let Some(error) = error {
            if let Some(headers) = &error.data.response_headers {
                // Check for retry-after-ms header
                if let Some(retry_after_ms) = headers.get("retry-after-ms") {
                    if let Ok(parsed_ms) = retry_after_ms.parse::<f64>() {
                        if parsed_ms.is_finite() {
                            return parsed_ms as u64;
                        }
                    }
                }

                // Check for retry-after header
                if let Some(retry_after) = headers.get("retry-after") {
                    // Try parsing as seconds
                    if let Ok(parsed_seconds) = retry_after.parse::<f64>() {
                        if parsed_seconds.is_finite() {
                            return (parsed_seconds * 1000.0).ceil() as u64;
                        }
                    }

                    // Try parsing as HTTP date
                    // Note: This is a simplified implementation
                    // In a real implementation, you'd parse HTTP date format
                    if let Ok(parsed_ms) = retry_after.parse::<i64>() {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as i64;
                        let delay = parsed_ms - now;
                        if delay > 0 {
                            return delay as u64;
                        }
                    }
                }
            }
        }

        (RETRY_INITIAL_DELAY as f64 * RETRY_BACKOFF_FACTOR.powi(attempt.saturating_sub(1) as i32)) as u64
            .min(RETRY_MAX_DELAY_NO_HEADERS)
    }

    pub fn retryable(error: &serde_json::Value) -> Option<String> {
        // Check if it's an API error
        if let Some(api_error) = error.get("data") {
            if let Some(is_retryable) = api_error.get("isRetryable") {
                if !is_retryable.as_bool().unwrap_or(false) {
                    return None;
                }

                if let Some(message) = api_error.get("message").and_then(|m| m.as_str()) {
                    if message.contains("Overloaded") {
                        return Some("Provider is overloaded".to_string());
                    }
                    return Some(message.to_string());
                }
            }
        }

        // Check for message field that might be JSON
        if let Some(message) = error.get("data")
            .and_then(|d| d.get("message"))
            .and_then(|m| m.as_str())
        {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(message) {
                if let Some(error_type) = json.get("type").and_then(|t| t.as_str()) {
                    if error_type == "error" {
                        if let Some(error_obj) = json.get("error") {
                            if let Some(error_type) = error_obj.get("type").and_then(|t| t.as_str()) {
                                if error_type == "too_many_requests" {
                                    return Some("Too Many Requests".to_string());
                                }
                            }
                            if let Some(code) = error_obj.get("code").and_then(|c| c.as_str()) {
                                if code.contains("exhausted") || code.contains("unavailable") {
                                    return Some("Provider is overloaded".to_string());
                                }
                            }
                            if let Some(error_code) = error_obj.get("code").and_then(|c| c.as_str()) {
                                if error_code.contains("rate_limit") {
                                    return Some("Rate Limited".to_string());
                                }
                            }
                            if let Some(message) = error_obj.get("message").and_then(|m| m.as_str()) {
                                if message.contains("no_kv_space") {
                                    return Some("Provider Server Error".to_string());
                                }
                            }
                        }
                        if error_type == "server_error" {
                            return Some("Provider Server Error".to_string());
                        }
                    }
                }
            }
        }

        None
    }
}
