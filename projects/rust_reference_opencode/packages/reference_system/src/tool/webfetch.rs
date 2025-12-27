use serde::{Deserialize, Serialize};
use reqwest::Client;
use tokio::time::{timeout, Duration};
use scraper::{Html, Selector};
use html2md;
use crate::tool::tool::*;
use crate::config::config::Config;
use crate::permission::Permission;

const MAX_RESPONSE_SIZE: usize = 5 * 1024 * 1024; // 5MB
const DEFAULT_TIMEOUT: u64 = 30; // 30 seconds
const MAX_TIMEOUT: u64 = 120; // 2 minutes

#[derive(Deserialize, Serialize)]
pub struct WebFetchParameters {
    pub url: String,
    pub format: WebFetchFormat,
    pub timeout: Option<u64>,
}

#[derive(Deserialize, Serialize)]
pub enum WebFetchFormat {
    Text,
    Markdown,
    Html,
}

pub struct WebFetchTool;

impl ToolInfo for WebFetchTool {
    type Parameters = WebFetchParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "webfetch"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("webfetch.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "url": {
                    "type": "string",
                    "description": "The URL to fetch content from"
                },
                "format": {
                    "type": "string",
                    "enum": ["text", "markdown", "html"],
                    "description": "The format to return the content in (text, markdown, or html)"
                },
                "timeout": {
                    "type": "number",
                    "description": "Optional timeout in seconds (max 120)"
                }
            },
            "required": ["url", "format"]
        });

        let execute = Box::new(|params: WebFetchParameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                // Validate URL
                if !params.url.starts_with("http://") && !params.url.starts_with("https://") {
                    return Err("URL must start with http:// or https://".into());
                }

                let cfg = Config::get().await?;
                if cfg.permission.as_ref().and_then(|p| p.webfetch.as_ref()) == Some(&"ask".to_string()) {
                    Permission::ask(serde_json::json!({
                        "type": "webfetch",
                        "sessionID": ctx.session_id,
                        "messageID": ctx.message_id,
                        "callID": ctx.call_id,
                        "title": format!("Fetch content from: {}", params.url),
                        "metadata": {
                            "url": params.url,
                            "format": serde_json::to_string(&params.format)?,
                            "timeout": params.timeout
                        }
                    })).await?;
                }

                let timeout_duration = Duration::from_secs(std::cmp::min(params.timeout.unwrap_or(DEFAULT_TIMEOUT), MAX_TIMEOUT));

                // Build Accept header based on requested format with q parameters for fallbacks
                let accept_header = match params.format {
                    WebFetchFormat::Markdown => "text/markdown;q=1.0, text/x-markdown;q=0.9, text/plain;q=0.8, text/html;q=0.7, */*;q=0.1",
                    WebFetchFormat::Text => "text/plain;q=1.0, text/markdown;q=0.9, text/html;q=0.8, */*;q=0.1",
                    WebFetchFormat::Html => "text/html;q=1.0, application/xhtml+xml;q=0.9, text/plain;q=0.8, text/markdown;q=0.7, */*;q=0.1",
                };

                let client = Client::new();
                let response = timeout(timeout_duration, client
                    .get(&params.url)
                    .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
                    .header("Accept", accept_header)
                    .header("Accept-Language", "en-US,en;q=0.9")
                    .send())
                    .await??;

                if !response.status().is_success() {
                    return Err(format!("Request failed with status code: {}", response.status()).into());
                }

                // Check content length
                if let Some(content_length) = response.content_length() {
                    if content_length > MAX_RESPONSE_SIZE as u64 {
                        return Err("Response too large (exceeds 5MB limit)".into());
                    }
                }

                let bytes = response.bytes().await?;
                if bytes.len() > MAX_RESPONSE_SIZE {
                    return Err("Response too large (exceeds 5MB limit)".into());
                }

                let content = String::from_utf8_lossy(&bytes);
                let content_type = response.headers()
                    .get("content-type")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("");

                let title = format!("{} ({})", params.url, content_type);

                // Handle content based on requested format and actual content type
                match params.format {
                    WebFetchFormat::Markdown => {
                        if content_type.contains("text/html") {
                            let markdown = convert_html_to_markdown(&content);
                            Ok(ToolResult {
                                output: markdown,
                                title,
                                metadata: serde_json::json!({}),
                                attachments: None,
                            })
                        } else {
                            Ok(ToolResult {
                                output: content.to_string(),
                                title,
                                metadata: serde_json::json!({}),
                                attachments: None,
                            })
                        }
                    }

                    WebFetchFormat::Text => {
                        if content_type.contains("text/html") {
                            let text = extract_text_from_html(&content)?;
                            Ok(ToolResult {
                                output: text,
                                title,
                                metadata: serde_json::json!({}),
                                attachments: None,
                            })
                        } else {
                            Ok(ToolResult {
                                output: content.to_string(),
                                title,
                                metadata: serde_json::json!({}),
                                attachments: None,
                            })
                        }
                    }

                    WebFetchFormat::Html => {
                        Ok(ToolResult {
                            output: content.to_string(),
                            title,
                            metadata: serde_json::json!({}),
                            attachments: None,
                        })
                    }
                }
            }) as Pin<Box<dyn Future<Output = _> + Send>>
        });

        Ok(ToolDefinition {
            description: description.to_string(),
            parameters: parameters_schema,
            execute,
            format_validation_error: None,
        })
    }
}

fn extract_text_from_html(html: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("script, style, noscript, iframe, object, embed").unwrap();

    let mut text = String::new();
    for element in document.select(&Selector::parse("*").unwrap()) {
        if !element.select(&selector).next().is_some() {
            if let Some(text_content) = element.text().next() {
                text.push_str(text_content);
                text.push(' ');
            }
        }
    }

    Ok(text.trim().to_string())
}

fn convert_html_to_markdown(html: &str) -> String {
    html2md::parse_html(html)
}
