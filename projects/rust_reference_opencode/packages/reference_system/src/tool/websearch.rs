use serde::{Deserialize, Serialize};
use reqwest::Client;
use tokio::time::{timeout, Duration};
use crate::tool::tool::*;
use crate::config::config::Config;
use crate::permission::Permission;

const API_CONFIG: ApiConfig = ApiConfig {
    base_url: "https://mcp.exa.ai",
    endpoints: Endpoints {
        search: "/mcp",
    },
    default_num_results: 8,
};

struct ApiConfig {
    base_url: &'static str,
    endpoints: Endpoints,
    default_num_results: u32,
}

struct Endpoints {
    search: &'static str,
}

#[derive(Deserialize, Serialize)]
pub struct WebSearchParameters {
    pub query: String,
    pub num_results: Option<u32>,
    pub livecrawl: Option<WebSearchLiveCrawl>,
    pub search_type: Option<WebSearchType>,
    pub context_max_characters: Option<u32>,
}

#[derive(Deserialize, Serialize)]
pub enum WebSearchLiveCrawl {
    #[serde(rename = "fallback")]
    Fallback,
    #[serde(rename = "preferred")]
    Preferred,
}

#[derive(Deserialize, Serialize)]
pub enum WebSearchType {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "deep")]
    Deep,
}

#[derive(Serialize)]
struct McpSearchRequest {
    jsonrpc: String,
    id: u32,
    method: String,
    params: McpSearchParams,
}

#[derive(Serialize)]
struct McpSearchParams {
    name: String,
    arguments: McpSearchArguments,
}

#[derive(Serialize)]
struct McpSearchArguments {
    query: String,
    #[serde(rename = "type")]
    search_type: String,
    num_results: u32,
    livecrawl: String,
    context_max_characters: Option<u32>,
}

#[derive(Deserialize)]
struct McpSearchResponse {
    jsonrpc: String,
    result: McpSearchResult,
}

#[derive(Deserialize)]
struct McpSearchResult {
    content: Vec<McpContent>,
}

#[derive(Deserialize)]
struct McpContent {
    content_type: String,
    text: String,
}

pub struct WebSearchTool;

impl ToolInfo for WebSearchTool {
    type Parameters = WebSearchParameters;
    type MetadataType = serde_json::Value;

    fn id(&self) -> &str {
        "websearch"
    }

    async fn init(&self, ctx: Option<&InitContext>) -> Result<ToolDefinition<Self::Parameters, Self::MetadataType>, Box<dyn std::error::Error + Send + Sync>> {
        let description = include_str!("websearch.txt");

        let parameters_schema = serde_json::json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "Websearch query"
                },
                "numResults": {
                    "type": "number",
                    "description": "Number of search results to return (default: 8)"
                },
                "livecrawl": {
                    "type": "string",
                    "enum": ["fallback", "preferred"],
                    "description": "Live crawl mode - 'fallback': use live crawling as backup if cached content unavailable, 'preferred': prioritize live crawling (default: 'fallback')"
                },
                "type": {
                    "type": "string",
                    "enum": ["auto", "fast", "deep"],
                    "description": "Search type - 'auto': balanced search (default), 'fast': quick results, 'deep': comprehensive search"
                },
                "contextMaxCharacters": {
                    "type": "number",
                    "description": "Maximum characters for context string optimized for LLMs (default: 10000)"
                }
            },
            "required": ["query"]
        });

        let execute = Box::new(|params: WebSearchParameters, ctx: Context<Self::MetadataType>| {
            Box::pin(async move {
                let cfg = Config::get().await?;
                if cfg.permission.as_ref().and_then(|p| p.webfetch.as_ref()) == Some(&"ask".to_string()) {
                    Permission::ask(serde_json::json!({
                        "type": "websearch",
                        "sessionID": ctx.session_id,
                        "messageID": ctx.message_id,
                        "callID": ctx.call_id,
                        "title": format!("Search web for: {}", params.query),
                        "metadata": {
                            "query": params.query,
                            "numResults": params.num_results,
                            "livecrawl": serde_json::to_string(&params.livecrawl)?,
                            "type": serde_json::to_string(&params.search_type)?,
                            "contextMaxCharacters": params.context_max_characters
                        }
                    })).await?;
                }

                let search_request = McpSearchRequest {
                    jsonrpc: "2.0".to_string(),
                    id: 1,
                    method: "tools/call".to_string(),
                    params: McpSearchParams {
                        name: "web_search_exa".to_string(),
                        arguments: McpSearchArguments {
                            query: params.query.clone(),
                            search_type: match params.search_type.unwrap_or(WebSearchType::Auto) {
                                WebSearchType::Auto => "auto".to_string(),
                                WebSearchType::Fast => "fast".to_string(),
                                WebSearchType::Deep => "deep".to_string(),
                            },
                            num_results: params.num_results.unwrap_or(API_CONFIG.default_num_results),
                            livecrawl: match params.livecrawl.unwrap_or(WebSearchLiveCrawl::Fallback) {
                                WebSearchLiveCrawl::Fallback => "fallback".to_string(),
                                WebSearchLiveCrawl::Preferred => "preferred".to_string(),
                            },
                            context_max_characters: params.context_max_characters,
                        },
                    },
                };

                let timeout_duration = Duration::from_secs(25);
                let client = Client::new();

                let response = timeout(timeout_duration, client
                    .post(&format!("{}{}", API_CONFIG.base_url, API_CONFIG.endpoints.search))
                    .header("accept", "application/json, text/event-stream")
                    .header("content-type", "application/json")
                    .json(&search_request)
                    .send())
                    .await??;

                if !response.status().is_success() {
                    let error_text = response.text().await?;
                    return Err(format!("Search error ({}): {}", response.status(), error_text).into());
                }

                let response_text = response.text().await?;

                // Parse SSE response
                for line in response_text.lines() {
                    if line.starts_with("data: ") {
                        let data: McpSearchResponse = serde_json::from_str(&line[6..])?;
                        if let Some(content) = data.result.content.first() {
                            return Ok(ToolResult {
                                output: content.text.clone(),
                                title: format!("Web search: {}", params.query),
                                metadata: serde_json::json!({}),
                                attachments: None,
                            });
                        }
                    }
                }

                Ok(ToolResult {
                    output: "No search results found. Please try a different query.".to_string(),
                    title: format!("Web search: {}", params.query),
                    metadata: serde_json::json!({}),
                    attachments: None,
                })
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
