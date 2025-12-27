// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/convert-to-openai-responses-input.ts
// Convert prompts to OpenAI Responses API input format

use super::api_types::*;
use super::settings::SystemMessageMode;

/// Warning type for input conversion
#[derive(Debug, Clone)]
pub struct ConversionWarning {
    pub warning_type: String,
    pub setting: Option<String>,
    pub details: Option<String>,
}

/// Result of input conversion
pub struct ConvertInputResult {
    pub input: OpenAIResponsesInput,
    pub warnings: Vec<ConversionWarning>,
}

/// Options for input conversion
pub struct ConvertInputOptions {
    pub prompt: Vec<PromptMessage>,
    pub system_message_mode: SystemMessageMode,
    pub file_id_prefixes: Option<Vec<String>>,
    pub store: bool,
    pub has_local_shell_tool: bool,
}

/// Prompt message types
#[derive(Debug, Clone)]
pub enum PromptMessage {
    System { content: String },
    User { content: Vec<UserContent> },
    Assistant { content: Vec<AssistantContent> },
    Tool { tool_call_id: String, result: serde_json::Value },
}

#[derive(Debug, Clone)]
pub enum UserContent {
    Text { text: String },
    Image { image: String, media_type: Option<String> },
    File { data: Vec<u8>, media_type: String, filename: Option<String> },
}

#[derive(Debug, Clone)]
pub enum AssistantContent {
    Text { text: String },
    ToolCall { tool_call_id: String, tool_name: String, args: String },
    Reasoning { text: String, id: Option<String>, encrypted_content: Option<String> },
}

/// Convert prompt messages to OpenAI Responses API input format
pub fn convert_to_openai_responses_input(
    options: ConvertInputOptions,
) -> ConvertInputResult {
    let mut input: OpenAIResponsesInput = Vec::new();
    let mut warnings: Vec<ConversionWarning> = Vec::new();

    for message in options.prompt {
        match message {
            PromptMessage::System { content } => {
                match options.system_message_mode {
                    SystemMessageMode::Remove => {
                        warnings.push(ConversionWarning {
                            warning_type: "unsupported-setting".to_string(),
                            setting: Some("systemMessage".to_string()),
                            details: Some("System messages are not supported for this model".to_string()),
                        });
                    }
                    SystemMessageMode::System => {
                        input.push(OpenAIResponsesInputItem::System(OpenAIResponsesSystemMessage {
                            role: SystemRole::System,
                            content,
                        }));
                    }
                    SystemMessageMode::Developer => {
                        input.push(OpenAIResponsesInputItem::System(OpenAIResponsesSystemMessage {
                            role: SystemRole::Developer,
                            content,
                        }));
                    }
                }
            }
            PromptMessage::User { content } => {
                let mut user_content: Vec<UserContentPart> = Vec::new();
                
                for part in content {
                    match part {
                        UserContent::Text { text } => {
                            user_content.push(UserContentPart::InputText { text });
                        }
                        UserContent::Image { image, .. } => {
                            user_content.push(UserContentPart::InputImageUrl { image_url: image });
                        }
                        UserContent::File { data, media_type, filename } => {
                            let file_data = base64::encode(&data);
                            let data_url = format!("data:{};base64,{}", media_type, file_data);
                            
                            if let Some(fname) = filename {
                                user_content.push(UserContentPart::InputFileData {
                                    filename: fname,
                                    file_data: data_url,
                                });
                            } else {
                                user_content.push(UserContentPart::InputFileUrl {
                                    file_url: data_url,
                                });
                            }
                        }
                    }
                }
                
                input.push(OpenAIResponsesInputItem::User(OpenAIResponsesUserMessage {
                    role: "user".to_string(),
                    content: user_content,
                }));
            }
            PromptMessage::Assistant { content } => {
                let mut has_text = false;
                let mut text_content: Vec<AssistantContentPart> = Vec::new();
                
                for part in content {
                    match part {
                        AssistantContent::Text { text } => {
                            has_text = true;
                            text_content.push(AssistantContentPart {
                                part_type: "output_text".to_string(),
                                text,
                            });
                        }
                        AssistantContent::ToolCall { tool_call_id, tool_name, args } => {
                            input.push(OpenAIResponsesInputItem::FunctionCall(OpenAIResponsesFunctionCall {
                                call_type: "function_call".to_string(),
                                call_id: tool_call_id,
                                name: tool_name,
                                arguments: args,
                                id: None,
                            }));
                        }
                        AssistantContent::Reasoning { text, id, encrypted_content } => {
                            input.push(OpenAIResponsesInputItem::Reasoning(OpenAIResponsesReasoning {
                                reasoning_type: "reasoning".to_string(),
                                id: id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
                                encrypted_content,
                                summary: vec![ReasoningSummaryPart {
                                    part_type: "summary_text".to_string(),
                                    text,
                                }],
                            }));
                        }
                    }
                }
                
                if has_text {
                    input.push(OpenAIResponsesInputItem::Assistant(OpenAIResponsesAssistantMessage {
                        role: "assistant".to_string(),
                        content: text_content,
                        id: None,
                    }));
                }
            }
            PromptMessage::Tool { tool_call_id, result } => {
                let output = serde_json::to_string(&result).unwrap_or_default();
                input.push(OpenAIResponsesInputItem::FunctionCallOutput(OpenAIResponsesFunctionCallOutput {
                    output_type: "function_call_output".to_string(),
                    call_id: tool_call_id,
                    output,
                }));
            }
        }
    }

    ConvertInputResult { input, warnings }
}
