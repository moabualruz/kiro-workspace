// Translated from TypeScript: src/provider/sdk/openai-compatible/src/responses/map-openai-responses-finish-reason.ts
// Finish reason mapping for OpenAI Responses API

/// Language model finish reason
#[derive(Debug, Clone, PartialEq)]
pub enum LanguageModelV2FinishReason {
    Stop,
    Length,
    ContentFilter,
    ToolCalls,
    Error,
    Other,
    Unknown,
}

impl Default for LanguageModelV2FinishReason {
    fn default() -> Self {
        Self::Unknown
    }
}

/// Input for mapping finish reason
pub struct MapFinishReasonInput {
    pub finish_reason: Option<String>,
    pub has_function_call: bool,
}

/// Map OpenAI response finish reason to standard finish reason
pub fn map_openai_response_finish_reason(input: MapFinishReasonInput) -> LanguageModelV2FinishReason {
    // If there were function calls, the finish reason is tool-calls
    if input.has_function_call {
        return LanguageModelV2FinishReason::ToolCalls;
    }

    match input.finish_reason.as_deref() {
        Some("stop") | Some("end_turn") => LanguageModelV2FinishReason::Stop,
        Some("length") | Some("max_output_tokens") => LanguageModelV2FinishReason::Length,
        Some("content_filter") => LanguageModelV2FinishReason::ContentFilter,
        Some("tool_calls") | Some("function_call") => LanguageModelV2FinishReason::ToolCalls,
        Some("error") => LanguageModelV2FinishReason::Error,
        Some(_) => LanguageModelV2FinishReason::Other,
        None => LanguageModelV2FinishReason::Stop, // Default to stop if no reason given
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_call_overrides_reason() {
        let result = map_openai_response_finish_reason(MapFinishReasonInput {
            finish_reason: Some("stop".to_string()),
            has_function_call: true,
        });
        assert_eq!(result, LanguageModelV2FinishReason::ToolCalls);
    }

    #[test]
    fn test_stop_reason() {
        let result = map_openai_response_finish_reason(MapFinishReasonInput {
            finish_reason: Some("stop".to_string()),
            has_function_call: false,
        });
        assert_eq!(result, LanguageModelV2FinishReason::Stop);
    }

    #[test]
    fn test_length_reason() {
        let result = map_openai_response_finish_reason(MapFinishReasonInput {
            finish_reason: Some("length".to_string()),
            has_function_call: false,
        });
        assert_eq!(result, LanguageModelV2FinishReason::Length);
    }
}
