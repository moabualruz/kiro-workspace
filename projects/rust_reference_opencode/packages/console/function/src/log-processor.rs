use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use reqwest::Client;
use crate::console_resource::Resource;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudflareCF {
    pub continent: Option<String>,
    pub country: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub timezone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceRequest {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub cf: Option<CloudflareCF>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceResponse {
    pub status: Option<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceEvent {
    pub request: TraceRequest,
    pub response: Option<TraceResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceLog {
    pub message: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceItem {
    pub event: Option<TraceEvent>,
    pub logs: Vec<TraceLog>,
    pub wall_time: Option<f64>,
    pub event_timestamp: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metrics {
    pub event_type: String,
    #[serde(rename = "cf.continent")]
    pub cf_continent: Option<String>,
    #[serde(rename = "cf.country")]
    pub cf_country: Option<String>,
    #[serde(rename = "cf.city")]
    pub cf_city: Option<String>,
    #[serde(rename = "cf.region")]
    pub cf_region: Option<String>,
    #[serde(rename = "cf.latitude")]
    pub cf_latitude: Option<f64>,
    #[serde(rename = "cf.longitude")]
    pub cf_longitude: Option<f64>,
    #[serde(rename = "cf.timezone")]
    pub cf_timezone: Option<String>,
    pub duration: Option<f64>,
    pub request_length: u64,
    pub status: u16,
    pub ip: Option<String>,
    #[serde(flatten)]
    pub additional_metrics: HashMap<String, serde_json::Value>,
}

pub struct LogProcessor {
    http_client: Client,
}

impl LogProcessor {
    pub fn new() -> Self {
        Self {
            http_client: Client::new(),
        }
    }

    pub async fn tail(&self, events: Vec<TraceItem>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        for event in events {
            if event.event.is_none() {
                continue;
            }

            let trace_event = event.event.as_ref().unwrap();
            if trace_event.request.method != "POST" {
                continue;
            }

            let url = url::Url::parse(&trace_event.request.url)?;
            let pathname = url.path();

            if !matches!(
                pathname,
                "/zen/v1/chat/completions"
                    | "/zen/v1/messages"
                    | "/zen/v1/responses"
            ) && !pathname.starts_with("/zen/v1/models/")
            {
                continue;
            }

            let mut metrics = Metrics {
                event_type: "completions".to_string(),
                cf_continent: trace_event.request.cf.as_ref().and_then(|cf| cf.continent.clone()),
                cf_country: trace_event.request.cf.as_ref().and_then(|cf| cf.country.clone()),
                cf_city: trace_event.request.cf.as_ref().and_then(|cf| cf.city.clone()),
                cf_region: trace_event.request.cf.as_ref().and_then(|cf| cf.region.clone()),
                cf_latitude: trace_event.request.cf.as_ref().and_then(|cf| cf.latitude),
                cf_longitude: trace_event.request.cf.as_ref().and_then(|cf| cf.longitude),
                cf_timezone: trace_event.request.cf.as_ref().and_then(|cf| cf.timezone.clone()),
                duration: event.wall_time,
                request_length: trace_event.request.headers
                    .get("content-length")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0),
                status: trace_event.response.as_ref()
                    .and_then(|r| r.status)
                    .unwrap_or(0),
                ip: trace_event.request.headers.get("x-real-ip").cloned(),
                additional_metrics: HashMap::new(),
            };

            // Process logs for additional metrics
            for log in &event.logs {
                for message in &log.message {
                    if message.starts_with("_metric:") {
                        if let Ok(parsed) = serde_json::from_str::<HashMap<String, serde_json::Value>>(
                            &message[8..]
                        ) {
                            metrics.additional_metrics.extend(parsed);
                        }
                    }
                }
            }

            println!("{}", serde_json::to_string_pretty(&metrics)?);

            // Send to Honeycomb
            let honeycomb_key = Resource::get_string("HONEYCOMB_API_KEY")?;
            let event_time = event.event_timestamp
                .unwrap_or_else(|| std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis() as u64);

            let response = self.http_client
                .post("https://api.honeycomb.io/1/events/zen")
                .header("Content-Type", "application/json")
                .header("X-Honeycomb-Event-Time", event_time.to_string())
                .header("X-Honeycomb-Team", honeycomb_key)
                .json(&metrics)
                .send()
                .await?;

            println!("Honeycomb response status: {}", response.status());
            println!("Honeycomb response: {}", response.text().await?);
        }

        Ok(())
    }
}
